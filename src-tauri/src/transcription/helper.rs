//! A listener on the graphics card, in a process of its own. Whatever the card
//! or its driver does, a hang, a crash, a C++ exception that Rust cannot catch, ends that process and
//! not voxxa. Sound goes in through its input, words come out through its output, and nothing of
//! either goes anywhere else. Both ends of the two pipes are here.
//!
//! A question is its number, the length of its settings and the number of its samples, each in four
//! bytes with the lowest first, then the settings as JSON and the samples. An answer is a line with
//! [`NAME`], the number of the question and its words; the number 0 says that the model is loaded, and
//! its one word is the name of the card.

use super::{gpu::Said, DecoderSettings, WhisperModel, Word};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::io::{sink, stdin, BufRead, BufReader, ErrorKind, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError::Timeout, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};

/// Begins each line that is ours: a driver writes lines too.
const NAME: &str = "voxxa-listener ";
/// For one pass, from its start. Slow is not lost: beside other programs a pass of Small
/// has taken 8.9 s, with the right words (GTX 960).
const PASS: Duration = Duration::from_secs(10);
/// Between two looks at whether somebody still waits.
const LOOK: Duration = Duration::from_millis(50);
/// The most a question may hold: bytes of settings, and samples (30 s). Also the longest line kept.
const SETTINGS: u32 = 65_536;
const SAMPLES: u32 = 480_000;

/// What a pass runs with. Each question has all of it, so a new helper needs no set-up.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Ask {
    pub language: Option<String>,
    pub prompt: Option<String>,
    pub decoder: DecoderSettings,
}

/// The command that starts a helper for a model.
pub type Program = Box<dyn Fn(&WhisperModel) -> Command + Send + Sync>;

pub(super) fn lock<T>(it: &Mutex<T>) -> MutexGuard<'_, T> {
    it.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The graphics card. It has room for one helper: the next one starts when the process of the last
/// one is gone, and that can take seconds after a fault.
pub struct Card {
    program: Program,
    last: Mutex<Option<Arc<Mutex<Child>>>>,
    turn: AtomicUsize,
}

impl Card {
    pub fn new(program: Program) -> Card {
        Card {
            program,
            last: Mutex::default(),
            turn: AtomicUsize::default(),
        }
    }

    /// The right to start helpers. Whoever takes it later wins: a start under an earlier turn gives up.
    pub fn turn(&self) -> usize {
        self.turn.fetch_add(1, SeqCst) + 1
    }

    /// Ends the last helper, waits until it is gone and starts the next, each for `limit` at most.
    pub fn start(
        &self,
        turn: usize,
        model: &WhisperModel,
        limit: Duration,
    ) -> Result<Helper, ErrorKind> {
        let wanted = || self.turn.load(SeqCst) == turn;
        let mut last = lock(&self.last);
        if !wanted() {
            return Err(ErrorKind::Interrupted);
        }
        if let Some(old) = &*last {
            let began = Instant::now();
            let _ = lock(old).kill();
            while !matches!(lock(old).try_wait(), Ok(Some(_))) {
                if !wanted() {
                    return Err(ErrorKind::Interrupted);
                }
                if began.elapsed() > limit {
                    return Err(ErrorKind::TimedOut);
                }
                sleep(LOOK);
            }
        }
        let mut helper = Helper::new((self.program)(model)).map_err(|e| e.kind())?;
        *last = Some(helper.child.clone());
        let ready = helper.wait(limit, &wanted)?;
        let name = ready.ok_or(ErrorKind::Interrupted)?.into_iter().next();
        helper.card = name.unwrap_or_default().0;
        Ok(helper)
    }
}

/// A listener on the card, ended when this is dropped. A kind of error is a fault: the helper is of
/// no use any more. `TimedOut` is no answer in time, `InvalidData` an answer that is none, any other
/// a process that ended or said that it would.
pub struct Helper {
    /// The name of the card it runs on, as the driver calls it; empty if it did not say.
    pub card: String,
    child: Arc<Mutex<Child>>,
    questions: Sender<Vec<u8>>,
    answers: Receiver<Result<(u32, Vec<Word>), ErrorKind>>,
    asked: u32,
    /// The number of the last answer.
    answered: u32,
    /// When the oldest question without an answer was asked.
    since: Option<Instant>,
}

impl Helper {
    fn new(mut program: Command) -> std::io::Result<Helper> {
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut program, 0x0800_0000); // CREATE_NO_WINDOW
        program.stdin(Stdio::piped()).stdout(Stdio::piped());
        let mut child = program.stderr(Stdio::piped()).spawn()?;
        let pipes = (child.stdin.take(), child.stdout.take(), child.stderr.take());
        let (Some(mut input), Some(output), Some(errors)) = pipes else {
            return Err(ErrorKind::BrokenPipe.into());
        };
        let (questions, asked) = channel::<Vec<u8>>();
        let (said, answers) = channel();
        let sign = said.clone();
        // A helper that hangs does not read: only this thread waits for it. When the questions end,
        // however voxxa ends, the input closes, and that ends the helper.
        spawn(move || asked.iter().try_for_each(|q| input.write_all(&q)));
        spawn(move || {
            let mut output = BufReader::new(output);
            while let Some(line) = line(&mut output) {
                if let Some(ours) = line.strip_prefix(NAME.as_bytes()) {
                    let answer = serde_json::from_slice(ours);
                    let _ = said.send(answer.map_err(|_| ErrorKind::InvalidData));
                }
            }
            let _ = said.send(Err(ErrorKind::UnexpectedEof));
        });
        // Rust writes a line before it aborts, and the process may stay for seconds after it. What is
        // written while the model loads is no sign; what is written after NAME is.
        spawn(move || {
            let mut errors = BufReader::new(errors);
            while line(&mut errors).is_some_and(|l| !l.starts_with(NAME.as_bytes())) {}
            let _ = errors.read(&mut [0]);
            let _ = sign.send(Err(ErrorKind::UnexpectedEof));
            std::io::copy(&mut errors, &mut sink())
        });
        Ok(Helper {
            card: String::new(),
            child: Arc::new(Mutex::new(child)),
            questions,
            answers,
            asked: 0,
            answered: 0,
            since: None,
        })
    }

    /// The words in `samples`; none as soon as `run` says that nobody waits for them any more. That
    /// question stays open, and its answer is passed over later.
    pub fn words(
        &mut self,
        ask: &Ask,
        samples: &[f32],
        run: &dyn Fn() -> bool,
    ) -> Result<Vec<Word>, ErrorKind> {
        self.ask(ask, samples)?;
        Ok(self.wait(PASS, run)?.unwrap_or_default())
    }

    fn ask(&mut self, ask: &Ask, samples: &[f32]) -> Result<(), ErrorKind> {
        self.asked += 1;
        let settings = serde_json::to_vec(ask).map_err(|_| ErrorKind::InvalidInput)?;
        let head = [self.asked, settings.len() as u32, samples.len() as u32];
        let mut question = head.map(u32::to_le_bytes).concat();
        question.extend(settings);
        question.extend(samples.iter().flat_map(|s| s.to_le_bytes()));
        // One that is gone says so in `wait`.
        let _ = self.questions.send(question);
        Ok(())
    }

    /// How many ms a pass over five seconds of silence takes, through the pipes. In the trial `limit` is
    /// the time that is left: a card that takes longer than `PASS` is slow there, and does not hang.
    pub fn pass_of_silence(&mut self, decoder: DecoderSettings, limit: Duration) -> Said {
        let ask = Ask {
            decoder,
            ..Ask::default()
        };
        let began = Instant::now();
        self.ask(&ask, &[0.0; 80_000])?;
        self.wait(limit, &|| true)?;
        Ok(began.elapsed().as_millis())
    }

    /// How fast this one listens, in ms, as the loop will run it. Other programs only slow a pass
    /// down, so the faster of two counts.
    pub fn faster_of_two(&mut self, decoder: &DecoderSettings) -> Said {
        let first = self.pass_of_silence(decoder.clone(), PASS)?;
        Ok(first.min(self.pass_of_silence(decoder.clone(), PASS)?))
    }

    /// The answer to the last question, or `None` when nobody waits any more. `limit` counts from the
    /// start of the pass that is under way: after Off that may be an older one. Each number is
    /// answered once, so the wait has an end whatever a helper says.
    fn wait(
        &mut self,
        limit: Duration,
        run: &dyn Fn() -> bool,
    ) -> Result<Option<Vec<Word>>, ErrorKind> {
        loop {
            let since = *self.since.get_or_insert_with(Instant::now);
            let left = limit.saturating_sub(since.elapsed());
            match self.answers.recv_timeout(left.min(LOOK)) {
                Ok(Ok((n, words))) if n == self.asked => {
                    (self.since, self.answered) = (None, n);
                    return Ok(Some(words));
                }
                Ok(Ok((n, _))) if (self.answered + 1..self.asked).contains(&n) => {
                    (self.since, self.answered) = (None, n);
                }
                Ok(Ok(_)) => return Err(ErrorKind::InvalidData),
                Ok(Err(kind)) => return Err(kind),
                Err(Timeout) if left.is_zero() => return Err(ErrorKind::TimedOut),
                Err(Timeout) if !run() => return Ok(None),
                Err(Timeout) => {}
                Err(_) => return Err(ErrorKind::UnexpectedEof),
            }
        }
    }
}

impl Drop for Helper {
    fn drop(&mut self) {
        // Not waited for: a process that is stuck in a driver ends when that call does.
        let _ = lock(&self.child).kill();
    }
}

/// The next line, or a part of one that is too long: a driver may write without an end.
fn line(from: &mut impl BufRead) -> Option<Vec<u8>> {
    let mut line = Vec::new();
    let mut part = from.take(SETTINGS.into());
    let n = part.read_until(b'\n', &mut line).ok()?;
    (n > 0).then_some(line)
}

/// The helper's end: loads the model, says on which card, then answers until its input closes. A pass
/// that fails ends the process, for nothing good comes from a card after it.
pub fn serve<H: FnMut(&Ask, &[f32]) -> Result<Vec<Word>>>(
    load: impl FnOnce() -> Result<(String, H)>,
) -> ! {
    let (ask, questions) = channel();
    spawn(move || {
        let mut input = stdin().lock();
        while let Some(question) = question(&mut input) {
            let _ = ask.send(question);
        }
        std::process::abort() // voxxa is gone, and a driver that hangs could hold up a clean end
    });
    let say = |number: u32, words: Vec<Word>| {
        let answer = serde_json::to_string(&(number, words)).unwrap_or_default();
        println!("\n{NAME}{answer}");
    };
    let Ok((card, mut hear)) = load() else {
        std::process::exit(3)
    };
    eprintln!("\n{NAME}");
    say(0, vec![(card, 0.0, 0.0)]);
    for (number, ask, samples) in questions {
        match hear(&ask, &samples) {
            Ok(words) => say(number, words),
            Err(_) => break,
        }
    }
    eprintln!("the pass failed"); // the sign, before an end that a driver may hold up
    std::process::abort()
}

fn question(input: &mut impl Read) -> Option<(u32, Ask, Vec<f32>)> {
    let mut head = [[0; 4]; 3];
    for number in &mut head {
        input.read_exact(number).ok()?;
    }
    let [number, settings, samples] = head.map(u32::from_le_bytes);
    if settings > SETTINGS || samples > SAMPLES {
        return None;
    }
    let mut bytes = vec![0; settings as usize + 4 * samples as usize];
    input.read_exact(&mut bytes).ok()?;
    let (ask, samples) = bytes.split_at(settings as usize);
    let samples = samples.as_chunks().0.iter().map(|&s| f32::from_le_bytes(s));
    Some((number, serde_json::from_slice(ask).ok()?, samples.collect()))
}

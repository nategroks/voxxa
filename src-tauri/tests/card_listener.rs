//! The listener on the graphics card is a process of its own, and voxxa lives through every way it can fail.
//! No card and no model is needed here. The made-up helper is this test program, started again for
//! `made_up_helper`: it runs the helper's own end of the two pipes with made-up words. What the test frame writes beside
//! them stands for the lines of a driver.

use std::io::ErrorKind::{InvalidData, NotFound, TimedOut, UnexpectedEof};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};
use voxxa_lib::listen;
use voxxa_lib::transcription::fallback::{next_wait, Faults};
use voxxa_lib::transcription::helper::{serve, Ask, Card, Helper};
use voxxa_lib::transcription::{cards, gpu};
use voxxa_lib::transcription::{Decode, DecoderSettings, Hypothesis, Recognizer, Rolling};
use voxxa_lib::{Conductor, SmartConfig, TranscriptionEngine, VadEngine, WhisperModel};
use WhisperModel::{Base, Small, Tiny};

/// How the made-up helper behaves, and the folder it writes its process id to.
const HOW: &str = "VOXXA_TEST_HELPER";
const DIR: &str = "VOXXA_TEST_HELPER_DIR";
const LIMIT: Duration = Duration::from_secs(20);
/// The name of its card.
const CARD: &str = "Made-Up \"9000\" é";
/// The card of a Linux PC without a driver for its own: a program on the processor.
const SOFTWARE: &str = "llvmpipe (LLVM 19.1.7, 256 bits)";

fn millis(ms: u64) -> Duration {
    Duration::from_millis(ms)
}

/// Not a test of its own: what a process started by `made_up` does.
#[test]
fn made_up_helper() {
    let (Ok(how), Ok(dir)) = (std::env::var(HOW), std::env::var(DIR)) else {
        return;
    };
    let dir = PathBuf::from(dir);
    let (how, at) = how.split_once('@').unwrap_or((&how, "1"));
    if how == "voxxa" {
        // The program that starts a helper, and is killed while it waits for the answer.
        let mut helper = start(&made_up("hangs", &dir)).unwrap();
        let _ = helper.words(&Ask::default(), &[0.0; 9], &|| true);
        return;
    }
    // Who else is alive when this one starts?
    let old = std::fs::read_to_string(dir.join("id")).unwrap_or_default();
    let beside = old.parse().is_ok_and(runs);
    std::fs::write(dir.join("beside"), beside.to_string()).unwrap();
    std::fs::write(dir.join("id"), std::process::id().to_string()).unwrap();
    let by_hand = |lines: &str| {
        eprintln!("\nvoxxa-listener ");
        print!("\nvoxxa-listener [0,[]]\n{lines}");
        std::io::stdout().flush().unwrap();
    };
    match how {
        "deaf" => by_hand(""),
        "says" => by_hand(&at.replace('|', "\n")),
        "says and ends" => {
            by_hand(&at.replace('|', "\n"));
            std::process::exit(0);
        }
        "foreign" => {
            by_hand("");
            while std::io::stdout().write_all(&[b'x'; 70_000]).is_ok() {}
        }
        "keeps the question" => {
            by_hand("");
            let mut bytes = vec![0; at.parse().unwrap()];
            std::io::stdin().read_exact(&mut bytes).unwrap();
            std::fs::write(dir.join("question"), bytes).unwrap();
            print!("\nvoxxa-listener [1,[]]\n");
        }
        _ => {
            let at: usize = at.parse().unwrap();
            let mut asked = 0;
            serve(|| {
                eprintln!("a driver writes while it loads");
                match how {
                    "has no model" => anyhow::bail!("no such file"),
                    "loads for ever" => std::thread::sleep(LIMIT * 9),
                    _ => {}
                }
                let hear = move |ask: &Ask, sound: &[f32]| {
                    asked += 1;
                    std::fs::write(dir.join("asked"), asked.to_string()).unwrap();
                    match how {
                        "ends" if asked == at => std::process::exit(3),
                        "fails" if asked == at => anyhow::bail!("the pass failed"),
                        "hangs" if asked == at => std::thread::sleep(LIMIT * 9),
                        "warns" if asked == at => {
                            eprintln!("fatal runtime error");
                            std::thread::sleep(millis(5000));
                        }
                        "babbles" if asked == at => println!("\nvoxxa-listener [17,"),
                        "is too slow" => std::thread::sleep(millis(900)),
                        "takes 3 s" => std::thread::sleep(millis(3000)),
                        "takes 2 s" if asked == at => std::thread::sleep(millis(2000)),
                        "takes 11 s" if asked == at => std::thread::sleep(millis(11_000)),
                        _ => {}
                    }
                    let prompt = ask.prompt.clone().unwrap_or_default();
                    let language = ask.language.clone().unwrap_or_default();
                    let settings = format!("{:?}", ask.decoder);
                    let (first, last) = (sound[0], sound[sound.len() - 1]);
                    let n = sound.len() as f32;
                    Ok(vec![
                        (prompt, n, first),
                        (language, 0.1, last),
                        (settings, 4.99, 1.0),
                    ])
                };
                let name = if how == "is software" { SOFTWARE } else { CARD };
                Ok((name.to_string(), hear))
            })
        }
    }
    std::thread::sleep(LIMIT * 9);
}

/// A card whose helpers behave like that.
fn made_up(how: &str, dir: &Path) -> Card {
    let (how, dir) = (how.to_string(), dir.to_path_buf());
    Card::new(Box::new(move |_| made_up_program(&how, &dir)))
}

fn made_up_program(how: &str, dir: &Path) -> Command {
    let mut c = Command::new(std::env::current_exe().unwrap());
    c.args(["--exact", "made_up_helper", "--nocapture"]);
    c.env(HOW, how).env(DIR, dir);
    c
}

fn start(card: &Card) -> Result<Helper, std::io::ErrorKind> {
    card.start(card.turn(), &Base, LIMIT)
}

/// One question to a helper that behaves like that: what came back, and how long it took.
fn ask(how: &str, dir: &Path) -> (Result<usize, std::io::ErrorKind>, Duration) {
    let mut helper = start(&made_up(how, dir)).unwrap();
    let began = Instant::now();
    let words = helper.words(&Ask::default(), &[0.0; 80_000], &|| true);
    (words.map(|w| w.len()), began.elapsed())
}

/// The process id that the last helper of this folder has.
fn id(dir: &Path) -> u32 {
    let id = std::fs::read_to_string(dir.join("id")).unwrap();
    id.parse().unwrap()
}

/// Is there a process with this id, and not only its remains?
fn runs(id: u32) -> bool {
    let mut c = Command::new(if cfg!(windows) { "tasklist" } else { "ps" });
    if cfg!(windows) {
        c.args(["/NH", "/FO", "CSV", "/FI", &format!("PID eq {id}")]);
    } else {
        c.args(["-o", "stat=", "-p", &id.to_string()]);
    }
    let said = String::from_utf8_lossy(&c.output().unwrap().stdout).to_string();
    match cfg!(windows) {
        true => said.contains(&format!("\"{id}\"")),
        false => !said.trim().is_empty() && !said.contains('Z'),
    }
}

/// Waits for a file of the made-up helper.
fn until_written(file: &Path) {
    let began = Instant::now();
    while std::fs::read(file).map_or(true, |bytes| bytes.is_empty()) {
        assert!(began.elapsed() < LIMIT, "no {file:?}");
        std::thread::sleep(millis(20));
    }
}

/// Within so long the process is gone.
fn gone(id: u32, within: Duration) -> bool {
    let began = Instant::now();
    while runs(id) {
        if began.elapsed() > within {
            return false;
        }
        std::thread::sleep(millis(50));
    }
    true
}

#[test]
fn a_question_and_its_answer_go_through_the_pipes() {
    let dir = tempfile::tempdir().unwrap();
    let mut helper = start(&made_up("answers", dir.path())).unwrap();
    let all = Ask {
        language: Some("en".into()),
        prompt: Some("a \"made-up\" line\nand é".into()),
        decoder: DecoderSettings::app(&Base),
    };
    let mut sound = vec![0.25; 80_000];
    sound[79_999] = -1.0;
    let words = helper.words(&all, &sound, &|| true).unwrap();
    assert_eq!(
        words[0],
        ("a \"made-up\" line\nand é".into(), 80_000.0, 0.25)
    );
    assert_eq!(words[1], ("en".into(), 0.1, -1.0));
    assert_eq!(words[2].0, format!("{:?}", DecoderSettings::app(&Base)));
    // The next question brings its own settings: a helper keeps none.
    let words = helper.words(&Ask::default(), &[0.5; 2], &|| true).unwrap();
    assert_eq!(words[0], (String::new(), 2.0, 0.5));
}

/// The answer "the model is loaded" brings the name of the card along. One without a name is one too.
#[test]
fn a_helper_says_which_card_it_runs_on() {
    let dir = tempfile::tempdir().unwrap();
    let on = |how| start(&made_up(how, dir.path())).unwrap().card.clone();
    assert_eq!(on("answers"), CARD);
    assert_eq!(on("deaf"), "");
    // The trial has the name of a card that a pass ran on, and of no other.
    let tried = |how| {
        let (mut said, mut ran) = (Vec::new(), String::new());
        gpu::try_card(&made_up(how, dir.path()), &[Base], &mut said, &mut ran);
        (said[0].map(|_| ()), ran)
    };
    assert_eq!(tried("answers"), (Ok(()), CARD.into()));
    assert_eq!(tried("has no model"), (Err(UnexpectedEof), String::new()));
    assert_eq!(tried("fails"), (Err(UnexpectedEof), String::new()));
    // A card made of software is none, however fast it answers.
    assert_eq!(tried("is software"), (Err(NotFound), String::new()));
}

#[test]
fn the_bytes_of_a_question_are_the_written_ones() {
    let dir = tempfile::tempdir().unwrap();
    let settings = br#"{"language":"en","prompt":null,"decoder":{"reuse_state":true,"temperature_inc":0.0,"max_tokens":48,"n_threads":null,"audio_ctx":null}}"#;
    let mut bytes = vec![1, 0, 0, 0, settings.len() as u8, 0, 0, 0, 2, 0, 0, 0];
    bytes.extend(settings);
    bytes.extend([0, 0, 0x80, 0x3f, 0, 0, 0, 0xbf]); // 1.0 and -0.5
    let how = format!("keeps the question@{}", bytes.len());
    let mut helper = start(&made_up(&how, dir.path())).unwrap();
    let ask = Ask {
        language: Some("en".into()),
        prompt: None,
        decoder: DecoderSettings::app(&WhisperModel::Tiny),
    };
    assert_eq!(helper.words(&ask, &[1.0, -0.5], &|| true), Ok(vec![]));
    let kept = std::fs::read(dir.path().join("question")).unwrap();
    assert_eq!(kept, bytes);
}

#[test]
fn a_helper_that_ends_is_a_fault_at_once() {
    for how in ["ends", "fails", "says and ends@"] {
        let dir = tempfile::tempdir().unwrap();
        let (said, took) = ask(how, dir.path());
        assert_eq!(said, Err(UnexpectedEof), "{how}");
        assert!(took < millis(3000), "{how}: {took:?}");
    }
}

/// The driver hangs, or the process does not even read its input any more.
#[test]
fn a_helper_that_does_not_answer_is_a_fault_after_10_s_and_is_ended() {
    let ask_one = |how: &'static str| {
        std::thread::spawn(move || {
            let dir = tempfile::tempdir().unwrap();
            let (said, took) = ask(how, dir.path());
            assert_eq!(said, Err(TimedOut), "{how}");
            assert!((millis(10_000)..millis(12_000)).contains(&took), "{took:?}");
            assert!(gone(id(dir.path()), millis(2000)), "{how}");
        })
    };
    let both = ["hangs", "deaf"].map(ask_one);
    both.into_iter().for_each(|t| t.join().unwrap());
}

/// In the trial a slow pass is no hang: it has the time that is left. A card that takes over 10 s is too slow,
/// and the page would say of it that the check could not be finished, each time anew.
#[test]
fn a_pass_of_11_s_in_the_trial_is_a_number() {
    let dir = tempfile::tempdir().unwrap();
    let (mut said, began) = (Vec::new(), Instant::now());
    let card = made_up("takes 11 s", dir.path());
    let picked = gpu::try_card(&card, &[Base], &mut said, &mut String::new());
    assert!(began.elapsed() > millis(11_000));
    // Here only the first pass was slow, and the fastest one counts.
    assert!(said[0].is_ok_and(|ms| ms < 800), "{said:?}");
    assert!(picked.is_some());
}

/// Rust writes its last line before it aborts, and the process may stay for seconds after it.
#[test]
fn the_first_byte_on_the_error_output_is_the_sign() {
    let dir = tempfile::tempdir().unwrap();
    let (said, took) = ask("warns", dir.path());
    assert_eq!(said, Err(UnexpectedEof));
    assert!(took < millis(1000), "{took:?}");
}

#[test]
fn an_answer_that_is_none_is_a_fault() {
    let nonsense = [
        "voxxa-listener what",
        "voxxa-listener [1,[[\"a\",null,0.5]]]",
        "voxxa-listener [1,[[\"a\",0.1",
        "voxxa-listener [7,[]]",
        "voxxa-listener [0,[]]", // said already
        "voxxa-listener",
    ];
    for line in nonsense {
        let dir = tempfile::tempdir().unwrap();
        let (said, took) = ask(&format!("says@{line}|"), dir.path());
        let none = if line.ends_with('r') {
            Err(TimedOut)
        } else {
            Err(InvalidData)
        };
        assert_eq!(said, none, "{line}");
        assert!(took < millis(12_000), "{line}: {took:?}");
    }
    // Half a line, and the process is gone.
    let dir = tempfile::tempdir().unwrap();
    let (said, _) = ask("says and ends@voxxa-listener [1,[[\"a\",", dir.path());
    assert!(said.is_err());
}

#[test]
fn foreign_lines_are_passed_over_and_not_kept() {
    let dir = tempfile::tempdir().unwrap();
    let lines =
        "ggml: a line|not ours: voxxa-listener [1,[]]|voxxa-listener [1,[[\"a\",0.5,0.5]]]|";
    let (said, _) = ask(&format!("says@{lines}"), dir.path());
    assert_eq!(said, Ok(1));
    // Without a line end, for ever.
    let (said, _) = ask("foreign", dir.path());
    assert_eq!(said, Err(TimedOut));
}

/// Off leaves a question open. Its answer comes later, and is not the answer to the next one.
#[test]
fn an_answer_that_nobody_waits_for_any_more_is_passed_over() {
    let dir = tempfile::tempdir().unwrap();
    let mut helper = start(&made_up("takes 3 s", dir.path())).unwrap();
    let began = Instant::now();
    let off = || began.elapsed() < millis(300);
    let words = helper.words(&Ask::default(), &[0.0; 7], &off);
    assert_eq!(words, Ok(vec![]));
    assert!(began.elapsed() < millis(1000), "{:?}", began.elapsed());
    let words = helper.words(&Ask::default(), &[0.0; 8], &|| true).unwrap();
    assert_eq!(words[0].1, 8.0, "the samples of the second question");
}

/// The next session waits only for what is left of the 10 s.
#[test]
fn the_10_s_go_on_after_off() {
    let dir = tempfile::tempdir().unwrap();
    let mut helper = start(&made_up("hangs", dir.path())).unwrap();
    let began = Instant::now();
    let off = || began.elapsed() < millis(300);
    let _ = helper.words(&Ask::default(), &[0.0; 7], &off);
    std::thread::sleep(millis(5000));
    let words = helper.words(&Ask::default(), &[0.0; 8], &|| true);
    assert_eq!(words, Err(TimedOut));
    let took = began.elapsed();
    assert!((millis(10_000)..millis(12_000)).contains(&took), "{took:?}");
}

#[test]
fn a_start_that_fails_is_a_fault_with_its_kind() {
    let dir = tempfile::tempdir().unwrap();
    let none = Card::new(Box::new(|_| Command::new("no-such-program-here")));
    assert!(start(&none).is_err());
    let said = start(&made_up("has no model", dir.path())).err();
    assert_eq!(said, Some(UnexpectedEof));
    let card = made_up("loads for ever", dir.path());
    let began = Instant::now();
    let said = card.start(card.turn(), &Base, millis(2000)).err();
    assert_eq!(said, Some(TimedOut));
    assert!(began.elapsed() < millis(5000));
    assert!(gone(id(dir.path()), millis(2000)));
}

/// Two would not fit on the card: the next one starts when the last one's process is gone.
#[test]
fn never_two_helpers_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let card = made_up("warns", dir.path());
    let mut first = start(&card).unwrap();
    let last = id(dir.path());
    assert!(first.words(&Ask::default(), &[0.0], &|| true).is_err());
    let _second = start(&card).unwrap();
    assert_ne!(id(dir.path()), last);
    let beside = || std::fs::read_to_string(dir.path().join("beside")).unwrap();
    assert_eq!(beside(), "false");
    // Nor when nobody has let the last one go: whoever comes later wins.
    let _third = start(&card).unwrap();
    assert_eq!(beside(), "false");
}

/// A model that a person picks does not wait for a way back that is under way.
#[test]
fn a_later_start_ends_an_earlier_one() {
    let dir = tempfile::tempdir().unwrap();
    let card = Arc::new(made_up("loads for ever", dir.path()));
    let early = card.clone();
    let early = std::thread::spawn(move || start(&early).err());
    until_written(&dir.path().join("id"));
    let began = Instant::now();
    let _ = card.start(card.turn(), &Base, millis(1000));
    assert!(began.elapsed() < millis(5000), "{:?}", began.elapsed());
    let said = early.join().unwrap();
    assert_eq!(said, Some(std::io::ErrorKind::Interrupted));
}

#[test]
fn no_helper_is_left_when_voxxa_is_killed() {
    let dir = tempfile::tempdir().unwrap();
    let mut voxxa = made_up_program("voxxa", dir.path());
    let mut voxxa = voxxa.stdout(Stdio::null()).spawn().unwrap();
    until_written(&dir.path().join("asked"));
    let helper = id(dir.path());
    assert!(runs(helper));
    voxxa.kill().unwrap();
    voxxa.wait().unwrap();
    assert!(gone(helper, millis(2000)));
}

/// What voxxa never sends: the helper ends, and hears nothing. A good question beside them is heard.
#[test]
fn a_question_that_is_too_long_or_cut_ends_the_helper() {
    let settings = serde_json::to_vec(&Ask::default()).unwrap();
    let a = settings.len() as u32;
    let bytes = |a: u32, n: u32, sound: usize| {
        let head = [1, a, n].map(u32::to_le_bytes).concat();
        [head, settings.clone(), vec![0; sound]].concat()
    };
    let bad = [bytes(65_537, 4, 16), bytes(a, 480_001, 16), bytes(a, 4, 9)];
    for (bytes, good) in bad
        .map(|b| (b, false))
        .into_iter()
        .chain([(bytes(a, 4, 16), true)])
    {
        let dir = tempfile::tempdir().unwrap();
        let mut c = made_up_program("answers", dir.path());
        c.stdin(Stdio::piped()).stdout(Stdio::null());
        let mut child = c.stderr(Stdio::null()).spawn().unwrap();
        let mut input = child.stdin.take().unwrap();
        let _ = input.write_all(&bytes);
        let asked = dir.path().join("asked");
        if good {
            until_written(&asked);
        }
        // Too long: it ends though its input stays open. Cut: the rest never comes.
        let open = (!good && bytes.len() as u32 == 12 + a + 16).then_some(input);
        let began = Instant::now();
        while child.try_wait().unwrap().is_none() {
            assert!(began.elapsed() < LIMIT, "it waits for more");
            std::thread::sleep(millis(20));
        }
        drop(open);
        assert_eq!(asked.exists(), good);
    }
}

/// An engine with Small and Base in its folder. The files make no sense, so the processor cannot listen
/// with them.
fn engine(dir: &Path, card: Card) -> TranscriptionEngine {
    for (model, size) in [(Base, 100 << 20), (Small, 200 << 20)] {
        let file = std::fs::File::create(dir.join(model.filename())).unwrap();
        file.set_len(size).unwrap();
    }
    let mut engine = TranscriptionEngine::with_model_dir(dir.into());
    engine.set_card(card);
    engine
}

/// As the app loads: the card is tried, and the first model that keeps up listens there.
fn load(engine: &mut TranscriptionEngine, model: &WhisperModel) {
    engine.load_model(model, cards::try_card).unwrap();
}

/// The helper that kept up is the one that listens: no second one starts for it.
#[test]
fn the_helper_that_passed_the_trial_listens() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().to_path_buf();
    let card = Card::new(Box::new(move |model| match model {
        Small => made_up_program("has no model", &home),
        _ => made_up_program("answers", &home),
    }));
    let mut engine = engine(dir.path(), card);
    engine.set_language(Some("en".into()));
    load(&mut engine, &Small);
    assert_eq!(engine.current_model(), Some(&Base));
    let passed = id(dir.path());
    let words = engine.words(&[0.5; 9], Some("a line")).unwrap();
    assert_eq!(words[0], ("a line".into(), 9.0, 0.5));
    assert_eq!(words[1].0, "en");
    assert_eq!(words[2].0, format!("{:?}", DecoderSettings::app(&Base)));
    load(&mut engine, &Base);
    assert_eq!(id(dir.path()), passed, "it runs there already");
}

/// The trial takes one pass and the hop two: the loop's second pass is the fifth.
const SECOND: &str = "ends@5";
/// Nothing comes back to the card.
const ONE_FAULT: &[&str] = &[SECOND, "loads for ever"];

/// A card whose first helper behaves like the first of these, and so on; all after the last like that.
/// And the models of the helpers that were started.
fn one_by_one(how: &'static [&str], dir: &Path) -> (Card, Arc<Mutex<Vec<WhisperModel>>>) {
    let started = Arc::<Mutex<Vec<_>>>::default();
    let (dir, models) = (dir.to_path_buf(), started.clone());
    let program = move |m: &WhisperModel| {
        let mut models = models.lock().unwrap();
        models.push(m.clone());
        made_up_program(how[models.len().min(how.len()) - 1], &dir)
    };
    (Card::new(Box::new(program)), started)
}

/// Passes until one has the words of a helper. The processor has no model, and says so.
fn until_the_card_listens(engine: &mut TranscriptionEngine) {
    let began = Instant::now();
    while engine.words(&[0.0; 80_000], None).map_or(0, |w| w.len()) < 3 {
        assert!(began.elapsed() < LIMIT, "no new helper");
        std::thread::sleep(millis(20));
    }
}

fn until(mut what: impl FnMut() -> bool) {
    let began = Instant::now();
    while !what() {
        assert!(began.elapsed() < LIMIT, "it never came");
        std::thread::sleep(millis(20));
    }
}

#[test]
fn after_a_fault_a_new_helper_takes_over_from_the_processor() {
    let dir = tempfile::tempdir().unwrap();
    let (card, started) = one_by_one(&[SECOND, "answers"], dir.path());
    let mut engine = engine(dir.path(), card);
    load(&mut engine, &Base);
    assert_eq!(engine.words(&[0.0; 80_000], None).unwrap().len(), 3);
    assert_eq!(engine.words(&[0.0; 80_000], None).unwrap(), []);
    until_the_card_listens(&mut engine);
    assert_eq!(engine.current_model(), Some(&Base));
    assert_eq!(*started.lock().unwrap(), [Base, Base]);
}

/// Base needs half the room of Small on the card and never lost it.
#[test]
fn after_a_fault_with_small_base_goes_on_the_card_where_the_pc_has_it() {
    for (base, next) in [(true, Base), (false, Small)] {
        let dir = tempfile::tempdir().unwrap();
        let (card, started) = one_by_one(&[SECOND, "answers"], dir.path());
        let mut engine = engine(dir.path(), card);
        if !base {
            std::fs::remove_file(dir.path().join(Base.filename())).unwrap();
        }
        load(&mut engine, &Small);
        assert!(engine.words(&[0.0; 80_000], None).is_ok());
        assert_eq!(engine.words(&[0.0; 80_000], None).unwrap(), []);
        until_the_card_listens(&mut engine);
        assert_eq!(engine.current_model(), Some(&next));
        assert_eq!(*started.lock().unwrap(), [Small, next]);
    }
}

/// At a load a model that does not keep up stays off the card. The same after a fault: nothing would hand the
/// work back to the processor. But a card that answers is not broken, the PC is busy, and that passes. So it
/// costs no try, and the next one comes 5 s later. A helper that does not start is a fault as before.
#[test]
fn a_new_helper_that_is_too_slow_costs_no_try_and_the_next_one_waits() {
    for (last, back) in [("answers", true), ("has no model", false)] {
        let dir = tempfile::tempdir().unwrap();
        let how: &[_] = Box::leak(Box::new([SECOND, "is too slow", "has no model", last]));
        let (card, started) = one_by_one(how, dir.path());
        let count = || started.lock().unwrap().len();
        let mut engine = engine(dir.path(), card);
        load(&mut engine, &Base);
        assert!(engine.words(&[0.0; 80_000], None).is_ok());
        assert_eq!(engine.words(&[0.0; 80_000], None).unwrap(), []);
        until(|| count() == 2);
        until(|| std::fs::read_to_string(dir.path().join("asked")).is_ok_and(|n| n == "2"));
        // Its last pass is under way. Then it goes, and the card has nothing to do in the wait.
        assert!(gone(id(dir.path()), millis(4000)));
        let slow = Instant::now();
        while count() == 2 {
            assert!(engine.words(&[0.0; 80_000], None).is_err(), "it listens");
            assert_eq!(engine.decoder().n_threads, Some(2), "in the wait");
            assert!(slow.elapsed() < LIMIT, "no other try");
            std::thread::sleep(millis(20));
        }
        assert!(slow.elapsed() > millis(4000), "{:?}", slow.elapsed());
        if back {
            until_the_card_listens(&mut engine);
        } else {
            until(|| count() == 4);
            std::thread::sleep(millis(7000));
            assert!(engine.words(&[0.0; 80_000], None).is_err());
        }
        assert_eq!(count(), 4);
    }
}

/// Nothing starts on the card from a wait whose turn is over.
#[test]
fn a_load_ends_the_wait_after_a_helper_that_was_too_slow() {
    let dir = tempfile::tempdir().unwrap();
    let (card, started) = one_by_one(&[SECOND, "is too slow", "answers"], dir.path());
    let count = || started.lock().unwrap().len();
    let mut engine = engine(dir.path(), card);
    load(&mut engine, &Base);
    assert!(engine.words(&[0.0; 80_000], None).is_ok());
    assert_eq!(engine.words(&[0.0; 80_000], None).unwrap(), []);
    until(|| count() == 2);
    until(|| std::fs::read_to_string(dir.path().join("asked")).is_ok_and(|n| n == "2"));
    assert!(gone(id(dir.path()), millis(4000)));
    load(&mut engine, &Small);
    let listens = id(dir.path());
    std::thread::sleep(millis(7000));
    assert_eq!((count(), id(dir.path())), (3, listens));
    assert_eq!(engine.words(&[0.0; 80_000], None).unwrap().len(), 3);
}

#[test]
fn each_wait_is_twice_the_one_before_until_ten_minutes_after_the_fault() {
    // How long a start takes, in seconds, and the waits between them.
    let waits = |start: u64| {
        let (mut waits, mut since) = (Vec::new(), start);
        while let Some(wait) = next_wait(waits.len() as u32, Duration::from_secs(since)) {
            waits.push(wait.as_secs());
            since += wait.as_secs() + start;
        }
        waits
    };
    assert_eq!(waits(6), [5, 10, 20, 40, 80, 160]);
    assert_eq!(waits(100), [5, 10, 20, 40]);
    assert_eq!(waits(595), [5]);
    assert_eq!(waits(596), [0; 0]);
}

#[test]
fn the_third_fault_within_ten_minutes_leaves_the_card_alone() {
    let zero = Instant::now();
    let tries = |minutes: &[f32]| -> Vec<bool> {
        let mut faults = Faults::default();
        let at = minutes
            .iter()
            .map(|&m| zero + Duration::from_secs_f32(m * 60.0));
        at.map(|at| faults.another_try(at)).collect()
    };
    assert_eq!(tries(&[0.0, 1.0, 2.0]), [true, true, false]);
    assert_eq!(tries(&[0.0, 5.0, 10.0]), [true, true, false]);
    assert_eq!(tries(&[0.0, 5.0, 10.1]), [true; 3]);
    assert_eq!(tries(&[0.0, 5.0, 10.1, 14.9]), [true, true, true, false]);
    assert_eq!(tries(&[0.0, 1.0, 2.0, 12.1]), [true, true, false, true]);
}

/// The first helper fails in a pass, the next two do not even start. No more: each costs the slides
/// app time on the card. "Songs" tries again when ten minutes have gone by.
#[test]
fn starts_that_fail_are_faults_and_songs_tries_again_after_ten_minutes() {
    let dir = tempfile::tempdir().unwrap();
    let (card, started) = one_by_one(&[SECOND, "has no model"], dir.path());
    let mut engine = engine(dir.path(), card);
    load(&mut engine, &Base);
    assert!(engine.words(&[0.0; 80_000], None).is_ok());
    assert_eq!(engine.words(&[0.0; 80_000], None).unwrap(), []);
    let count = || started.lock().unwrap().len();
    until(|| count() == 3);
    engine.songs(Instant::now() + Duration::from_secs(590));
    std::thread::sleep(millis(1500));
    assert_eq!(count(), 3);
    // Pressed until it does something: while the third start is still failing, a way back is under way.
    until(|| {
        let began = Instant::now();
        engine.songs(began + Duration::from_secs(610));
        assert!(began.elapsed() < millis(100), "the session does not wait");
        count() > 3
    });
}

/// Pressed once more while the helper of the first press is timed: a second one would end it, and that would
/// be written down as a fault of the card.
#[test]
fn songs_starts_no_helper_while_a_way_back_is_under_way() {
    let dir = tempfile::tempdir().unwrap();
    let none = "has no model";
    let how = Box::leak(Box::new([SECOND, none, none, "takes 2 s", "answers"]));
    let (card, started) = one_by_one(how, dir.path());
    let count = || started.lock().unwrap().len();
    let mut engine = engine(dir.path(), card);
    load(&mut engine, &Base);
    assert!(engine.words(&[0.0; 80_000], None).is_ok());
    assert_eq!(engine.words(&[0.0; 80_000], None).unwrap(), []);
    // The third fault leaves the card alone, and long after it "Songs" tries it again.
    until(|| {
        engine.songs(Instant::now() + Duration::from_secs(610));
        count() == 4
    });
    until(|| std::fs::read_to_string(dir.path().join("asked")).is_ok_and(|n| n == "1"));
    engine.songs(Instant::now() + Duration::from_secs(611));
    until_the_card_listens(&mut engine);
    assert_eq!(count(), 4);
}

/// A helper that is ready takes the session that begins, so its hop is the right one from the start.
#[test]
fn songs_begins_on_the_card_when_the_new_helper_is_ready() {
    let dir = tempfile::tempdir().unwrap();
    let (card, _) = one_by_one(&[SECOND, "answers"], dir.path());
    let mut engine = engine(dir.path(), card);
    load(&mut engine, &Small);
    assert!(engine.words(&[0.0; 80_000], None).is_ok());
    assert_eq!(engine.words(&[0.0; 80_000], None).unwrap(), []);
    let began = Instant::now();
    while engine.current_model() != Some(&Base) {
        assert!(began.elapsed() < LIMIT);
        std::thread::sleep(millis(20));
        engine.songs(Instant::now());
    }
    assert_eq!(engine.words(&[0.0; 80_000], None).unwrap().len(), 3);
}

/// voxxad's flag for the encoder is meant for the model it loads. A model that takes over after a fault has the
/// app's own, or voxxad would hear another way than the app, and in another time.
#[test]
fn the_flag_for_the_encoder_stays_with_the_model_that_was_loaded() {
    for (flag, base, after) in [
        (Some(768), true, Some(512)),
        (Some(768), false, Some(768)),
        (None, true, None),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let (card, _) = one_by_one(&[SECOND, "answers"], dir.path());
        let mut engine = engine(dir.path(), card);
        if !base {
            std::fs::remove_file(dir.path().join(Base.filename())).unwrap();
        }
        let set = |audio_ctx| DecoderSettings {
            audio_ctx,
            ..DecoderSettings::app(&Small)
        };
        engine.set_decoder(set(flag));
        load(&mut engine, &Small);
        let words = engine.words(&[0.0; 80_000], None).unwrap();
        assert_eq!(words[2].0, format!("{:?}", set(flag)));
        assert_eq!(engine.words(&[0.0; 80_000], None).unwrap(), []);
        until_the_card_listens(&mut engine);
        let words = engine.words(&[0.0; 80_000], None).unwrap();
        assert_eq!(words[2].0, format!("{:?}", set(after)), "{flag:?}, {base}");
    }
}

/// Beside other busy programs a pass with four threads on the processor can take a minute, for they wait
/// for each other, and one with two takes seconds. So it has two until the card listens again. The helper
/// has what it had, and a number that a person gave voxxad wins.
#[test]
fn the_processor_has_two_threads_until_the_card_is_back() {
    for (flag, bridge) in [(None, Some(2)), (Some(3), Some(3))] {
        let dir = tempfile::tempdir().unwrap();
        let (card, _) = one_by_one(&[SECOND, "answers"], dir.path());
        let mut engine = engine(dir.path(), card);
        engine.set_decoder(DecoderSettings {
            n_threads: flag,
            ..DecoderSettings::app(&Base)
        });
        load(&mut engine, &Base);
        assert!(engine.words(&[0.0; 80_000], None).is_ok());
        assert_eq!(engine.decoder().n_threads, flag, "before the fault");
        assert_eq!(engine.words(&[0.0; 80_000], None).unwrap(), []);
        assert_eq!(engine.decoder().n_threads, bridge, "after it");
        // The new helper is ready, and the pass that takes it has not begun.
        until(|| std::fs::read_to_string(dir.path().join("asked")).is_ok_and(|n| n == "2"));
        std::thread::sleep(millis(500));
        assert_eq!(engine.decoder().n_threads, bridge, "ready");
        until_the_card_listens(&mut engine);
        assert_eq!(engine.decoder().n_threads, flag, "on the card");
    }
}

/// With no helper on its way there is nothing to make room for, and the processor listens to the end of the
/// service: it has the threads that it has on a PC without a card. The same model goes on, no load is needed.
#[test]
fn without_a_way_back_the_processor_has_all_its_threads() {
    let dir = tempfile::tempdir().unwrap();
    let none = "has no model";
    let how = Box::leak(Box::new([SECOND, none, none, "loads for ever"]));
    let (card, started) = one_by_one(how, dir.path());
    let count = || started.lock().unwrap().len();
    let mut engine = engine(dir.path(), card);
    load(&mut engine, &Base);
    assert!(engine.words(&[0.0; 80_000], None).is_ok());
    assert_eq!(engine.words(&[0.0; 80_000], None).unwrap(), []);
    // The third fault leaves the card alone.
    until(|| count() == 3);
    until(|| engine.decoder().n_threads.is_none());
    // Long after it "Songs" tries it again, and then a load begins anew, whatever is still on its way.
    engine.songs(Instant::now() + Duration::from_secs(610));
    until(|| count() == 4);
    assert_eq!(engine.decoder().n_threads, Some(2));
    assert!(engine.load_model(&Base, |_, _| None).is_err());
    assert_eq!(engine.decoder().n_threads, None);
}

/// Another model picked meanwhile goes first, and nothing of the fault is left.
#[test]
fn a_load_ends_the_way_back() {
    let dir = tempfile::tempdir().unwrap();
    let how = &[SECOND, "loads for ever", "answers"];
    let (card, started) = one_by_one(how, dir.path());
    let mut engine = engine(dir.path(), card);
    load(&mut engine, &Small);
    assert!(engine.words(&[0.0; 80_000], None).is_ok());
    assert_eq!(engine.words(&[0.0; 80_000], None).unwrap(), []);
    until(|| started.lock().unwrap().len() == 2);
    let began = Instant::now();
    load(&mut engine, &Small);
    assert!(began.elapsed() < millis(5000), "{:?}", began.elapsed());
    assert_eq!(engine.words(&[0.0; 80_000], None).unwrap().len(), 3);
    engine.songs(Instant::now() + Duration::from_secs(610));
    std::thread::sleep(millis(1000));
    assert_eq!(engine.current_model(), Some(&Small));
    assert_eq!(*started.lock().unwrap(), [Small, Base, Small]);
}

/// A driver can throw what Rust cannot catch, and that ends the whole program that has the model.
#[test]
fn after_a_fault_the_processor_hears_the_next_pass() {
    let dir = tempfile::tempdir().unwrap();
    let mut engine = engine(dir.path(), one_by_one(ONE_FAULT, dir.path()).0);
    let tiny = (TranscriptionEngine::new().model_dir()).join(Tiny.filename());
    if std::fs::copy(tiny, dir.path().join(Tiny.filename())).is_err() {
        eprintln!("skipped: no ggml-tiny.bin for the processor");
        return;
    }
    engine.set_decoder(DecoderSettings::app(&Base)); // voxxad's flags
    load(&mut engine, &Base);
    assert_eq!(engine.words(&[0.0; 80_000], None).unwrap().len(), 3);
    let began = Instant::now();
    assert_eq!(engine.words(&[0.0; 80_000], None).unwrap(), []);
    let took = began.elapsed();
    assert_eq!(engine.current_model(), Some(&Tiny));
    let bridge = DecoderSettings {
        n_threads: Some(2),
        ..DecoderSettings::app(&Tiny)
    };
    assert_eq!(engine.decoder(), bridge);
    assert!(took < millis(5000), "{took:?}");
    let silence = engine.words(&[0.0; 80_000], None).unwrap();
    assert!(silence.len() < 3, "the processor hears it");
}

/// Nothing new is built for a PC without a model that the processor can load: no words come, and the
/// watchdog says so.
#[test]
fn a_fault_without_a_model_for_the_processor_leaves_an_error_and_no_end() {
    let dir = tempfile::tempdir().unwrap();
    let mut engine = engine(dir.path(), one_by_one(ONE_FAULT, dir.path()).0);
    load(&mut engine, &Base);
    assert!(engine.words(&[0.0; 80_000], None).is_ok());
    assert_eq!(engine.words(&[0.0; 80_000], None).unwrap(), []);
    assert!(engine.words(&[0.0; 80_000], None).is_err());
    // The next helper needs the files that the processor had no room for.
    assert!(engine.is_model_downloaded(&Base) && engine.is_model_downloaded(&Small));
}

/// The session log says it in numbers: why, how long it took, and which model listens now. Said once.
#[test]
fn each_change_of_listener_is_told_with_its_reason() {
    for (how, reason, at_least) in [
        (&[SECOND, "answers"], 1, 0),
        (&["hangs@5", "answers"], 2, 10_000),
        (&["babbles@5", "answers"], 3, 0),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let mut engine = engine(dir.path(), one_by_one(how, dir.path()).0);
        load(&mut engine, &Small);
        assert_eq!(engine.words(&[0.0; 80_000], None).unwrap().len(), 3);
        assert_eq!(engine.changed(), None, "{how:?}");
        let began = Instant::now();
        assert_eq!(engine.words(&[0.0; 80_000], None).unwrap(), []);
        let took = began.elapsed().as_millis() as u64;
        let gone = engine.changed().unwrap();
        // No file here is a model for the processor.
        let numbers = (gone.action, gone.reason_code, gone.model, gone.pass_ms);
        assert_eq!(numbers, (1, reason, -1, None), "{how:?}");
        let value = gone.value;
        assert!(value >= at_least && value <= took, "{how:?}: {value}");
        assert_eq!(engine.changed(), None);
        until_the_card_listens(&mut engine);
        let back = engine.changed().unwrap();
        assert_eq!(
            (back.action, back.reason_code, back.model),
            (0, 0, 1),
            "Base"
        );
        assert!(back.pass_ms.is_some() && back.value <= began.elapsed().as_millis() as u64);
        assert_eq!(engine.changed(), None);
    }
}

type Shared = Arc<tokio::sync::Mutex<TranscriptionEngine>>;

/// The app's recogniser, which here listens without a voice in the sound, and says when it heard something.
struct Open(Rolling<Shared>, mpsc::Sender<()>);

impl Recognizer for Open {
    fn feed(&mut self, pcm16k: &[f32]) -> Vec<Hypothesis> {
        let heard = self.0.feed(pcm16k);
        heard.iter().for_each(|_| self.1.send(()).unwrap());
        heard
    }
    fn bias(&mut self, text: &str) {
        self.0.bias(text)
    }
    fn hop(&self) -> Duration {
        self.0.hop()
    }
}

/// A session over endless silence, until `run` clears.
fn session(engine: &Shared, run: &Arc<AtomicBool>, heard: mpsc::Sender<()>) {
    let on = run.clone();
    (engine.blocking_lock()).while_running(move || on.load(SeqCst));
    let (sound, rx) = mpsc::channel();
    let live = run.clone();
    let mic = std::thread::spawn(move || {
        while live.load(SeqCst) && sound.send(vec![0.0; 1600]).is_ok() {
            std::thread::sleep(millis(100));
        }
    });
    let conductor = Conductor::new(Vec::new(), SmartConfig::default());
    let conductor = tokio::sync::Mutex::new(Some(conductor));
    let vad = tokio::sync::Mutex::new(VadEngine::new());
    let mut ears = Open(Rolling::new(engine.clone()), heard);
    let clock = |_| Instant::now();
    listen::run(rx, run, &vad, None, &conductor, &mut ears, clock, |_, _| {});
    mic.join().unwrap();
}

/// Off and STOP wait for no card. The question stays open in the helper, and the 10 s of a helper that
/// hangs go on: the next session loses only what is left of them.
#[test]
fn off_ends_the_loop_while_a_pass_hangs_and_the_next_session_is_heard() {
    let dir = tempfile::tempdir().unwrap();
    let (card, _) = one_by_one(&["hangs@5", "answers"], dir.path());
    let mut engine = engine(dir.path(), card);
    load(&mut engine, &Base);
    let engine = Arc::new(tokio::sync::Mutex::new(engine));
    let (heard, words) = mpsc::channel();
    let run = Arc::new(AtomicBool::new(true));
    let first = std::thread::spawn({
        let (engine, run, heard) = (engine.clone(), run.clone(), heard.clone());
        move || session(&engine, &run, heard)
    });
    let asked = dir.path().join("asked");
    until(|| std::fs::read_to_string(&asked).is_ok_and(|n| n == "5"));
    std::thread::sleep(millis(500));
    let off = Instant::now();
    run.store(false, SeqCst);
    first.join().unwrap();
    assert!(off.elapsed() < millis(1000), "{:?}", off.elapsed());
    assert_eq!(words.try_iter().count(), 1);

    let run = Arc::new(AtomicBool::new(true));
    let next = std::thread::spawn({
        let run = run.clone();
        move || session(&engine, &run, heard)
    });
    words.recv_timeout(LIMIT).expect("the next session hears");
    let took = off.elapsed();
    assert!(took > millis(8000) && took < millis(16_000), "{took:?}");
    run.store(false, SeqCst);
    next.join().unwrap();
}

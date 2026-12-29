//! The files of the memory: one line of JSON for each time a song was sung, one file for each session,
//! and the folder they stand in. A line holds what happened, not what follows from it, so a better rule
//! can read old lines again.
//!
//! A line holds the words of a song. No message from here quotes one: a file and a line number, no
//! more. The files are private and never enter the repository.

use crate::session::Session;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::{fs, io, io::Write, path::Path, path::PathBuf};
use time::OffsetDateTime;

/// The form of a line. Raise it only when an older voxxa would read the line wrongly; a new field
/// alone does not need it.
pub const VERSION: u32 = 1;

/// One time a song was sung.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Run {
    /// [`VERSION`].
    pub v: u32,
    /// The day, and a mark of the song's words and of when it began in the session. A run that goes
    /// on is written again, whole, with the same `id`.
    pub id: String,
    /// `YYYY-MM-DD`.
    pub day: String,
    pub kind: Kind,
    /// For people, as `by`: no rule reads them, so another title or voice model changes nothing.
    pub title: String,
    /// voxxa's version and the voice model.
    pub by: String,
    /// The words of every slide of the song, as the set had them that day.
    pub slides: Vec<String>,
    pub sung: Vec<Sung>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Rehearsal,
    Service,
}

/// One time a slide came up.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Sung {
    /// Its place in `slides`.
    pub slide: usize,
    /// When it was heard first and last, in ms of the session.
    pub first: u64,
    pub last: u64,
    /// Which of its words were heard: their places in the slide, from 0.
    pub words: BTreeSet<usize>,
}

/// The one folder of the app, `voxxad` and `voxxa-eval` on this PC.
pub fn this_pc() -> Result<PathBuf, String> {
    let roots = (dirs::data_local_dir().zip(dirs::data_dir())).ok_or("no data directory")?;
    folder(&roots.0, &roots.1)
}

/// [`this_pc`]'s rule: `practice` in the church folder, which is `voxxa-church` in `local`, unless
/// `voxxa/church.json` in `roaming` names another: `{"church_root": "<the whole path>"}`. A name
/// that is no folder of this PC is an error. The default folder in its place would be a second
/// memory, in which every song is new.
pub fn folder(local: &Path, roaming: &Path) -> Result<PathBuf, String> {
    let root = match fs::read_to_string(roaming.join("voxxa").join("church.json")) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Some(local.join("voxxa-church")),
        // Windows may save the file with a mark before its first letter.
        text => (text.ok())
            .and_then(|text| serde_json::from_str(text.trim_start_matches('\u{feff}')).ok())
            .and_then(|church: Value| Some(PathBuf::from(church["church_root"].as_str()?)))
            .filter(|root| root.is_absolute() && root.is_dir()),
    };
    let none = "church.json: church_root is not a folder of this PC";
    Ok(root.ok_or(none)?.join("practice"))
}

/// Every run in `folder`, each once, in the order of the `id`s; for a replay only those in files
/// made before its log, in ms since 1970. Beside them the lines that could not be read, by file and
/// number: they are skipped and stay where they are. Every slide that `sung` names is there.
pub fn read(folder: &Path, before: Option<u64>) -> (Vec<Run>, Vec<String>) {
    let (mut files, (entries, all)) = (Vec::new(), listed(fs::read_dir(folder)));
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Some(made) = made(&name).filter(|&ms| before.is_none_or(|log| ms < log)) {
            // A file that cannot be read is one line that cannot be read.
            let text = fs::read(entry.path()).unwrap_or(vec![0]);
            files.push((made, name, text));
        }
    }
    // The oldest first.
    files.sort();
    let mut skipped = Vec::from_iter((!all).then(|| folder.display().to_string()));
    let mut runs = Vec::new();
    for (_, name, text) in &files {
        for (line, n) in text.split_inclusive(|&byte| byte == b'\n').zip(1..) {
            let run = serde_json::from_slice(line).ok();
            let slides = |run: &Run| run.sung.iter().all(|sung| sung.slide < run.slides.len());
            match run.filter(|run: &Run| run.v <= VERSION && slides(run)) {
                Some(run) => runs.push(run),
                None => skipped.push(format!("{name}, line {n}")),
            }
        }
    }
    (once(runs), skipped)
}

/// What stands in a folder, and whether that is all: the disk may drop out in the middle. Before the
/// first song there is no folder. One that cannot be listed is not an empty memory.
pub fn listed<T>(folder: io::Result<impl Iterator<Item = io::Result<T>>>) -> (Vec<T>, bool) {
    let mut all = !matches!(&folder, Err(e) if e.kind() != io::ErrorKind::NotFound);
    let entry = |entry: io::Result<T>| entry.map_err(|_| all = false).ok();
    (folder.into_iter().flatten().map_while(entry).collect(), all)
}

/// Each run once, in the order of the `id`s. Of those with one `id` the last one counts that was heard
/// longest: a session that is still going on, a log that lacks its end and a copy that was cut hold the
/// beginning of a run only.
pub fn once(mut runs: Vec<Run>) -> Vec<Run> {
    runs.sort_by_key(|run| run.sung.last().map(|sung| sung.last));
    let runs = BTreeMap::from_iter(runs.into_iter().map(|run| (run.id.clone(), run)));
    runs.into_values().collect()
}

/// The time in the name `sung-2027-01-03-<ms>.jsonl`, or a copy's `sung-2027-01-03-<ms> (2).jsonl`.
fn made(name: &str) -> Option<u64> {
    let time = name.strip_suffix(".jsonl")?.strip_prefix("sung-")?;
    let mut parts = time.get(11..)?.split(|c: char| !c.is_ascii_digit());
    parts.next()?.parse().ok()
}

/// What one session adds to the memory. Its file is made with its first run.
#[derive(Default)]
pub struct Store {
    folder: PathBuf,
    file: Option<PathBuf>,
    /// The runs that are in no file yet.
    unsaved: Vec<Run>,
}

impl Store {
    pub fn new(folder: PathBuf) -> Store {
        Store {
            folder,
            ..Store::default()
        }
    }

    /// Keep this run, after those that could not be written before it. On an error it waits here
    /// for the next song. The disk may take its time: never call this where a slide move waits.
    pub fn append(&mut self, run: Run) -> io::Result<()> {
        self.unsaved.push(run);
        self.save()
    }

    /// Try again to write what is in no file yet; for the end of the session.
    pub fn save(&mut self) -> io::Result<()> {
        while let Some(run) = self.unsaved.first() {
            // Taken: a write that fails may leave half a line, so the next one goes to a new file.
            let (path, mut file) = match self.file.take() {
                Some(path) => (path.clone(), fs::File::options().append(true).open(path)?),
                None => create(&self.folder)?,
            };
            file.write_all((serde_json::to_string(run)? + "\n").as_bytes())?;
            // A run that was saved outlives a power cut.
            file.sync_all()?;
            self.file = Some(path);
            self.unsaved.remove(0);
        }
        Ok(())
    }

    /// Whether every run that it was given is in a file.
    pub fn saved(&self) -> bool {
        self.unsaved.is_empty()
    }
}

/// A new file, never one that is there: another session may make one in the same millisecond.
fn create(folder: &Path) -> io::Result<(PathBuf, fs::File)> {
    fs::create_dir_all(folder)?;
    loop {
        let now = OffsetDateTime::now_utc().to_offset(Session::local_offset());
        let ms = now.unix_timestamp_nanos() / 1_000_000;
        let path = folder.join(format!("sung-{}-{ms}.jsonl", now.date()));
        match fs::File::create_new(&path) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            file => return Ok((path, file?)),
        }
    }
}

//! The set source (ADR-038; its own row, ADR-028 amendment 5): FreeShow holds the
//! slides and voxxa's set is derived from them. `parse` turns a `get_show` reply
//! into ids, indices, groups and text; [`rebuild`] re-slices the loaded order from
//! it and writes the set file (FA-122's JSON and metadata per set); [`check`] is
//! what the health check's Songs row reads (ADR-034 § 4 as amended). Words stay on
//! this PC as every setlist's do: the log gets counts and a file name, never text.

pub mod parse;

pub use parse::{ShowSlide, ShowSlides};

use crate::aligner::evidence::{Section, SectionKind};
use crate::aligner::{check_setlist, Conductor, MachineState};
use crate::presenters::{PresentationController, PresenterKind};
use crate::session::{fingerprint, Session};
use crate::{Slide, Song};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

/// The founder's standard (FA-119): a slide voxxa keeps up with has at most this
/// many lines; a longer one is the health check's row 8.
pub const MAX_LINES: usize = 3;

/// What FreeShow holds for one song of the set: ids and counts, never words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SongApp {
    pub show_id: String,
    pub layout_id: String,
    pub slide_count: usize,
    /// voxxa's SHA-256 over the slides it follows (`parse::fingerprint`).
    pub fingerprint: String,
    /// The formatter's stamp hash when the show carries one (W7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub formatted: Option<String>,
}

impl SongApp {
    fn of(s: &ShowSlides) -> SongApp {
        SongApp {
            show_id: s.show_id.clone(),
            layout_id: s.layout_id.clone(),
            slide_count: s.slides.len(),
            fingerprint: s.fingerprint.clone(),
            formatted: s.formatted.clone(),
        }
    }
}

/// The set as built: the songs the conductor and the GUI get, one `app` per song
/// (`None` for a song whose show was missing or ambiguous, or when no FreeShow was
/// asked), the `fnv1a` the session log's `start` line carries, and the file written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltSet {
    pub songs: Vec<Song>,
    pub apps: Vec<Option<SongApp>>,
    pub fnv1a: String,
    /// RFC 3339, local time.
    pub built_at: String,
    /// The set file's basename when one was written.
    pub file: Option<String>,
}

/// The app's slot for the built set: a std mutex, never held across an await.
pub type Slot = std::sync::Mutex<Option<BuiltSet>>;

impl BuiltSet {
    /// A set no FreeShow was asked about: the songs as loaded, every `app` None.
    pub fn plain(songs: Vec<Song>) -> BuiltSet {
        BuiltSet {
            apps: vec![None; songs.len()],
            fnv1a: fnv(&songs),
            built_at: now_local(),
            songs,
            file: None,
        }
    }
}

/// `session::fingerprint`'s `fnv1a`: the one value for the file name, the start line and replay.
fn fnv(songs: &[Song]) -> String {
    fingerprint(songs)["fnv1a"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

fn now_local() -> String {
    let now = OffsetDateTime::now_utc().to_offset(Session::local_offset());
    now.format(&Rfc3339).unwrap_or_default()
}

/// The app's own folder for set files.
pub fn sets_dir() -> Option<PathBuf> {
    dirs::data_dir().map(|d| d.join("voxxa").join("sets"))
}

/// Re-slice `songs` from FreeShow when `p` is a connected FreeShow (ADR-038 § 1): one
/// voxxa slide per entry of each show's flattened active layout, the sections from the
/// groups, `app` filled; a song whose show is missing, ambiguous, empty or unreadable
/// keeps its slides with `app: None`. Then the set file is written into [`sets_dir`].
/// With any other presenter, or a FreeShow that does not answer, the set is returned as
/// loaded and no file is written (the same songs on the same day are the same file name,
/// so a closed FreeShow must not write `app: null` over the set it built: the V17a review).
pub async fn rebuild(p: &dyn PresentationController, songs: Vec<Song>) -> BuiltSet {
    rebuild_into(p, songs, sets_dir().as_deref()).await
}

/// [`rebuild`] with the set file written into `dir` (`None` writes none).
pub async fn rebuild_into(
    p: &dyn PresentationController,
    songs: Vec<Song>,
    dir: Option<&Path>,
) -> BuiltSet {
    if p.kind() != PresenterKind::FreeShow || !p.is_connected() || !p.answers().await {
        return BuiltSet::plain(songs);
    }
    let (mut out, mut apps, mut next_id) = (Vec::new(), Vec::new(), 0);
    for song in songs {
        let read = p.show_slides(&song.title).await;
        if let Err(e) = &read {
            log::warn!("[SETSOURCE] a song's show could not be read: {e}");
        }
        let shows = read.ok().flatten().filter(|s| !s.slides.is_empty());
        let song = match &shows {
            Some(shows) => resliced(&song.title, shows, next_id),
            None => renumbered(song, next_id),
        };
        next_id += song.slides.len();
        apps.push(shows.as_ref().map(SongApp::of));
        out.push(song);
    }
    let found = apps.iter().flatten().count();
    let mut set = BuiltSet {
        fnv1a: fnv(&out),
        built_at: now_local(),
        songs: out,
        apps,
        file: None,
    };
    file_into(&mut set, dir);
    log::info!(
        "[SETSOURCE] set rebuilt from FreeShow: {found} of {} songs, {} slides, file {:?}",
        set.songs.len(),
        set.songs.iter().map(|s| s.slides.len()).sum::<usize>(),
        set.file
    );
    set
}

/// One voxxa slide per FreeShow entry, ids running on from `start`, the sections from the groups.
fn resliced(title: &str, shows: &ShowSlides, start: usize) -> Song {
    let slides = (shows.slides.iter())
        .map(|s| Slide::new(start + s.app_index as usize, s.text.clone()))
        .collect();
    Song {
        title: title.to_string(),
        slides,
        sections: sections_of(&shows.slides),
    }
}

/// A kept song with its slide ids running on from `start`, like every other song's.
fn renumbered(mut song: Song, start: usize) -> Song {
    for (i, s) in song.slides.iter_mut().enumerate() {
        s.id = start + i;
    }
    song
}

/// Runs of equal group, one section each; the kind by the group's first word,
/// case-insensitive: `verse`, `chorus` or `refrain`, `bridge`, `tag`, else `other`
/// ("Pre Chorus" is `other`). A slide without a group is in no section.
pub fn sections_of(slides: &[ShowSlide]) -> Vec<Section> {
    let mut out: Vec<Section> = Vec::new();
    let mut last: Option<&str> = None;
    for s in slides {
        let Some(group) = s.group.as_deref() else {
            last = None;
            continue;
        };
        match out.last_mut().filter(|_| last == Some(group)) {
            Some(run) => run.slides.push(s.app_index as usize),
            None => out.push(Section {
                kind: kind_of(group),
                slides: vec![s.app_index as usize],
            }),
        }
        last = Some(group);
    }
    out
}

fn kind_of(group: &str) -> SectionKind {
    let first = group.split_whitespace().next().unwrap_or_default();
    match first.to_lowercase().as_str() {
        "verse" => SectionKind::Verse,
        "chorus" | "refrain" => SectionKind::Chorus,
        "bridge" => SectionKind::Bridge,
        "tag" => SectionKind::Tag,
        _ => SectionKind::Other,
    }
}

/// The set file's body (ADR-038 § 4, FA-122): `{v, built_at, presenter, songs: [{title,
/// app, slides: [{app_index, text}], sections}]}`. The words are in it, as in every
/// setlist file; it stays in the app's own folder on this PC.
pub fn to_json(set: &BuiltSet) -> Value {
    let songs: Vec<Value> = (set.songs.iter().zip(&set.apps))
        .map(|(song, app)| {
            let slides: Vec<Value> = (song.slides.iter().enumerate())
                .map(|(i, s)| json!({ "app_index": i, "text": s.text }))
                .collect();
            json!({ "title": song.title, "app": app, "slides": slides, "sections": song.sections })
        })
        .collect();
    json!({ "v": 1, "built_at": set.built_at, "presenter": "freeshow", "songs": songs })
}

/// Writes `<dir>/<YYYY-MM-DD>-<fnv1a>.json` and returns its path (a path may be logged,
/// the words never).
pub fn write_set(set: &BuiltSet, dir: &Path) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let day = set.built_at.get(..10).unwrap_or("undated");
    let path = dir.join(format!("{day}-{}.json", set.fnv1a));
    let text = serde_json::to_string_pretty(&to_json(set)).map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

/// A set file read back (ADR-038 D7): the songs as the conductor takes them, with
/// their `app`s; the `fnv1a` is recomputed, so a file edited by hand reads as another set.
pub fn read_set(path: &Path) -> Result<BuiltSet, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    if v["v"] != 1 {
        return Err("not a v1 set file".into());
    }
    let (mut songs, mut apps, mut next) = (Vec::new(), Vec::new(), 0);
    for s in v["songs"].as_array().into_iter().flatten() {
        let text = |x: &Value| x["text"].as_str().unwrap_or_default().to_string();
        let slides: Vec<Slide> = (s["slides"].as_array().into_iter().flatten().enumerate())
            .map(|(i, x)| Slide::new(next + i, text(x)))
            .collect();
        next += slides.len();
        songs.push(Song {
            title: s["title"].as_str().unwrap_or_default().to_string(),
            slides,
            sections: serde_json::from_value(s["sections"].clone()).unwrap_or_default(),
        });
        apps.push(serde_json::from_value(s["app"].clone()).unwrap_or(None));
    }
    Ok(BuiltSet {
        fnv1a: fnv(&songs),
        built_at: v["built_at"].as_str().unwrap_or_default().to_string(),
        songs,
        apps,
        file: path.file_name().map(|f| f.to_string_lossy().into_owned()),
    })
}

/// What the health check's Songs row reads (ADR-034 § 4 as amended): per song of the
/// built set, FreeShow asked again now.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetCheck {
    /// Songs whose show is missing, ambiguous or unreadable now.
    pub missing: usize,
    /// Songs whose fingerprint differs from the set's (a song the set never matched
    /// counts once its show is found).
    pub changed: usize,
    /// Slides over [`MAX_LINES`] in the shows as they are now.
    pub long: usize,
}

impl SetCheck {
    /// The Songs row's code and count (ADR-034 § 4 as amended): 6 missing before 7 changed
    /// before 8 long; `None` when the set agrees with FreeShow.
    pub fn worst(self) -> Option<(u8, usize)> {
        [(6, self.missing), (7, self.changed), (8, self.long)]
            .into_iter()
            .find(|&(_, n)| n > 0)
    }
}

/// The health page's set check in the app (ADR-034 § 4 as amended): the app's presenter,
/// its built set, and whether a session runs.
pub async fn check_app(state: &crate::AppState) -> Option<SetCheck> {
    let running = state.sessions.is_running();
    check_slot(
        state.presenter.lock().await.as_ref(),
        &state.sessions.set,
        running,
    )
    .await
}

/// The health page's "Refresh from FreeShow" in the app: [`may_refresh`] on its presenter.
pub async fn may_refresh_app(state: &crate::AppState) -> Result<(), String> {
    let running = state.sessions.is_running();
    may_refresh(state.presenter.lock().await.as_ref(), running).await
}

/// Whether a refresh may rebuild the set now (the V17a review): never while a session runs
/// (it rebuilds the conductor and clears what was sent), and only from a FreeShow that
/// answers, so a closed one leaves the set, its `app`s and its file as they were.
pub async fn may_refresh(p: &dyn PresentationController, running: bool) -> Result<(), String> {
    if running {
        return Err("Songs is running, so I kept the set as it was.".into());
    }
    match p.answers().await {
        true => Ok(()),
        false => Err("FreeShow isn't answering, so I kept the set as it was.".into()),
    }
}

/// [`check`] of the set in `slot`, if any, against `p`; the slot is read and released
/// before FreeShow is asked. `None` while a session runs (the Run card's Check opens the
/// page then, V14): no `get_show` may hold the presenter a slide change waits on.
pub async fn check_slot(
    p: &dyn PresentationController,
    slot: &Slot,
    running: bool,
) -> Option<SetCheck> {
    if running {
        return None;
    }
    let built = slot
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone();
    match &built {
        Some(set) => check(p, set).await,
        None => None,
    }
}

/// [`SetCheck`] for `set` against `p`; `None` unless `p` is a connected FreeShow that
/// answers (a closed one is the Slides-app row's red, never "I can't find" every song).
pub async fn check(p: &dyn PresentationController, set: &BuiltSet) -> Option<SetCheck> {
    if p.kind() != PresenterKind::FreeShow || !p.is_connected() || !p.answers().await {
        return None;
    }
    let mut c = SetCheck::default();
    for (song, app) in set.songs.iter().zip(&set.apps) {
        match p.show_slides(&song.title).await {
            Ok(Some(now)) => {
                let same = app
                    .as_ref()
                    .is_some_and(|a| a.fingerprint == now.fingerprint);
                c.changed += usize::from(!same);
                c.long += (now.slides.iter())
                    .filter(|s| parse::line_count(&s.text) > MAX_LINES)
                    .count();
            }
            _ => c.missing += 1,
        }
    }
    log::info!(
        "[SETSOURCE] check: {} missing, {} changed, {} long",
        c.missing,
        c.changed,
        c.long
    );
    Some(c)
}

/// The session log's `start` line fields (ADR-038 § 4): the set's `setlist` fingerprint
/// as voxxad writes it, and `set_file` when one was written; both `Null` with no set.
pub fn start_info(slot: &Slot) -> (Value, Value) {
    let set = slot
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    match set.as_ref() {
        Some(s) => (fingerprint(&s.songs), json!(s.file)),
        None => (Value::Null, Value::Null),
    }
}

/// One Songs start, Refresh or launch load at a time (V22): each holds this from its checks to its
/// install or the microphone's start, so no set is installed under a session that has begun.
pub static ARMING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// `built` becomes the app's set (ADR-038): kept in the set slot, the conductor built from its songs
/// so its offsets are FreeShow's indices, and what was sent cleared (a new set numbers slides afresh;
/// the blank state is the presenter's). The songs go back for the window.
pub async fn install_app(state: &crate::AppState, built: BuiltSet) -> Vec<Song> {
    let songs = built.songs.clone();
    *lock(&state.sessions.set) = Some(built);
    let cfg = state.smart_config.lock().await.clone();
    *state.conductor.lock().await = Some(Conductor::new(songs.clone(), cfg));
    let mut sent = state.sent.lock().await;
    (sent.global, sent.song) = (None, None);
    log::info!("Loaded setlist with {} songs", songs.len());
    songs
}

fn lock(slot: &Slot) -> std::sync::MutexGuard<'_, Option<BuiltSet>> {
    slot.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Songs armed (V22, ADR-038 amendment 1): the set in `slot` re-sliced from `p` as Refresh does.
/// `None` keeps the set as loaded: no set, `p` not a connected FreeShow that answers, or a rebuild
/// that found no show at all (never `plain` over a built set: D8). The set file is written only
/// for a set that is kept, so a rebuild that found nothing never writes `app: null` over the file
/// the loaded set was built into (same songs, same day, same name: the V22 review).
pub async fn at_songs(
    p: &dyn PresentationController,
    slot: &Slot,
    dir: Option<&Path>,
) -> Option<BuiltSet> {
    let songs = lock(slot).as_ref()?.songs.clone();
    let mut built = rebuild_into(p, songs, None).await;
    if !built.apps.iter().any(Option::is_some) {
        return None;
    }
    file_into(&mut built, dir);
    Some(built)
}

/// Writes `set`'s file into `dir` (`None` writes none) and names it in `set.file`.
fn file_into(set: &mut BuiltSet, dir: Option<&Path>) {
    match dir.map(|d| write_set(set, d)) {
        Some(Ok(path)) => set.file = path.file_name().map(|f| f.to_string_lossy().into_owned()),
        Some(Err(e)) => log::warn!("[SETSOURCE] the set file was not written: {e}"),
        None => {}
    }
}

/// [`at_songs`] in the app, before the microphone opens: never while a session runs, nor inside a
/// song (Off then Songs keeps its slide). The songs go back for the window when the set changed.
pub async fn at_songs_app(state: &crate::AppState) -> Option<Vec<Song>> {
    let in_song = (state.conductor.lock().await.as_ref()).is_some_and(|c| {
        matches!(
            c.state(),
            MachineState::Singing | MachineState::InterVerseSilence
        )
    });
    if state.sessions.is_running() || in_song {
        return None;
    }
    let p = state.presenter.lock().await;
    let built = at_songs(p.as_ref(), &state.sessions.set, sets_dir().as_deref()).await;
    drop(p);
    let how = ["kept as loaded", "re-sliced from FreeShow"][usize::from(built.is_some())];
    log::info!("[SETSOURCE] Songs armed: the set {how}");
    Some(install_app(state, built?).await)
}

/// The newest set file built on `day` (`YYYY-MM-DD`) in `dir`, read back and checked (V22): files of
/// another day are not looked at; `None` when there is none or it does not read as a set.
pub fn today_set(dir: &Path, day: &str) -> Option<BuiltSet> {
    let ours = |n: &str| n.starts_with(&format!("{day}-")) && n.ends_with(".json");
    let newest = (std::fs::read_dir(dir).ok()?.flatten())
        .filter(|e| e.file_name().to_str().is_some_and(ours))
        .max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok())?;
    match read_set(&newest.path()) {
        Ok(set) if check_setlist(&set.songs).is_ok() => Some(set),
        _ => {
            log::warn!("[SETSOURCE] today's set file does not read as a set");
            None
        }
    }
}

/// Today's set at launch (V22, ADR-038 amendment 1): the newest set file built today becomes the set
/// without asking FreeShow (a closed one must keep the `app`s); nothing is sent. No songs when a set
/// is already loaded, a session runs, or no file was built today.
pub async fn today_app(state: &crate::AppState) -> Vec<Song> {
    let _one = ARMING.lock().await;
    if lock(&state.sessions.set).is_some() || state.sessions.is_running() {
        return Vec::new();
    }
    let day = now_local();
    match sets_dir().and_then(|d| today_set(&d, day.get(..10)?)) {
        Some(set) => install_app(state, set).await,
        None => Vec::new(),
    }
}

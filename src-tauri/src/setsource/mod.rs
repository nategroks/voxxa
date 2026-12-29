//! The set source: FreeShow holds the
//! slides and voxxa's set is derived from them. `parse` turns a `get_show` reply
//! into ids, indices, groups and text; [`rebuild`] re-slices the loaded order from
//! it and writes the set file (the JSON and metadata per set); [`check`] is
//! what the health check's Songs row reads. Words stay on
//! this PC as every setlist's do: the log gets counts and a file name, never text.

pub mod parse;

pub use parse::{ShowSlide, ShowSlides};

use crate::aligner::evidence::{reader::Order, Section, SectionKind};
use crate::aligner::{check_setlist, Conductor, MachineState};
use crate::gate::Following;
use crate::practice::{carry, store};
use crate::presenters::{PresentationController, PresenterKind};
use crate::session::{fingerprint, Session};
use crate::{Slide, Song};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

/// A slide voxxa keeps up with has at most this many lines; a longer one is the health check's row 8.
pub const MAX_LINES: usize = 3;

/// How long [`check`] goes on asking a FreeShow that does not send every song. One that is late with all
/// of them, 3 s each, is left after about 9 s, so that the 10 s of sound still fit into
/// `gate::CHECK_TIMEOUT`: past that nobody hears what is wrong.
const PATIENCE: Duration = Duration::from_secs(7);

/// What FreeShow holds for one song of the set: ids and counts, never words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SongApp {
    pub show_id: String,
    pub layout_id: String,
    pub slide_count: usize,
    /// voxxa's SHA-256 over the slides it follows (`parse::fingerprint`).
    pub fingerprint: String,
    /// The formatter's stamp hash when the show carries one.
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
    /// These are FreeShow's shows, as far as they were last compared ([`check_slot`]). A set that
    /// goes in has yet to be.
    pub agrees: bool,
    /// How many times another app took the place of the one before while this set was in: a check
    /// that began before the last of them says nothing about the app that is connected now.
    pub changes: u32,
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
            agrees: false,
            changes: 0,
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

/// Re-slice `songs` from FreeShow when `p` is a connected FreeShow: one
/// voxxa slide per entry of each show's flattened active layout, the sections from the
/// groups, `app` filled; a song whose show is missing, ambiguous, empty or unreadable
/// keeps its slides with `app: None`. Then the set file is written into [`sets_dir`].
/// With any other presenter, or a FreeShow that does not answer, the set is returned as
/// loaded and no file is written here: [`keep`] files it when it goes in, and never writes
/// `app: null` over the set FreeShow built (the same songs on the same day are the same file
/// name).
pub async fn rebuild(p: &dyn PresentationController, songs: Vec<Song>) -> BuiltSet {
    rebuild_into(p, songs, sets_dir().as_deref()).await
}

/// [`rebuild`] with the set file written into `dir` (`None` writes none).
pub async fn rebuild_into(
    p: &dyn PresentationController,
    songs: Vec<Song>,
    dir: Option<&Path>,
) -> BuiltSet {
    rebuild_from(p, songs, &[], dir, false).await
}

/// `song` as a set of `known` holds it, from this very show: FreeShow's words, or the ones put right
/// over them. `None` when no set does, or when the show has changed since (its words are newer).
fn kept(known: &[BuiltSet], song: &Song, app: &SongApp) -> Option<Song> {
    let same = |s: &Song| {
        let (ours, theirs) = (song.slides.iter(), s.slides.iter());
        s.title == song.title && ours.map(|x| &x.text).eq(theirs.map(|x| &x.text))
    };
    let mut held = known.iter().flat_map(|k| k.songs.iter().zip(&k.apps));
    held.find_map(|(s, a)| (a.as_ref() == Some(app) && same(s)).then(|| s.clone()))
}

/// [`rebuild_into`], but a song that is in a set of `known` as it stands keeps its words ([`kept`]).
/// With `names` FreeShow's list of shows is read first: one may be new, or have another name.
async fn rebuild_from(
    p: &dyn PresentationController,
    songs: Vec<Song>,
    known: &[BuiltSet],
    dir: Option<&Path>,
    names: bool,
) -> BuiltSet {
    if p.kind() != PresenterKind::FreeShow || !p.is_connected() || !p.answers().await {
        return BuiltSet::plain(songs);
    }
    if names {
        p.read_shows().await;
    }
    let (mut out, mut apps, mut next_id) = (Vec::new(), Vec::new(), 0);
    for song in songs {
        let read = p.show_slides(&song.title).await;
        if let Err(e) = &read {
            log::warn!("[SETSOURCE] a song's show could not be read: {e}");
        }
        let shows = read.ok().flatten().filter(ShowSlides::has_words);
        let ours = (shows.as_ref()).and_then(|s| kept(known, &song, &SongApp::of(s)));
        let song = match (&shows, ours) {
            (Some(shows), None) => resliced(&song.title, shows, next_id),
            (_, ours) => renumbered(ours.unwrap_or(song), next_id),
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
        agrees: false,
        changes: 0,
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

/// One voxxa slide per FreeShow entry, one that is off with its mark, ids running on from `start`, the
/// sections from the groups.
fn resliced(title: &str, shows: &ShowSlides, start: usize) -> Song {
    let slides = (shows.slides.iter())
        .map(|s| Slide {
            kind: s.disabled.then(|| "off".into()),
            ..Slide::new(start + s.app_index as usize, s.text.clone())
        })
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

/// The set file's body: `{v, built_at, presenter, songs: [{title,
/// app, slides: [{app_index, text}], sections}]}`; `presenter` is null when no song has a show,
/// and a credit slide, or one that is off, keeps its `kind`. The words are in it, as in every
/// setlist file; it stays in the app's own folder on this PC.
pub fn to_json(set: &BuiltSet) -> Value {
    let songs: Vec<Value> = (set.songs.iter().zip(&set.apps))
        .map(|(song, app)| {
            let slides: Vec<Value> = (song.slides.iter().enumerate())
                .map(|(i, s)| match &s.kind {
                    Some(kind) => json!({ "app_index": i, "text": s.text, "kind": kind }),
                    None => json!({ "app_index": i, "text": s.text }),
                })
                .collect();
            json!({ "title": song.title, "app": app, "slides": slides, "sections": song.sections })
        })
        .collect();
    let presenter = found(set).then_some("freeshow");
    json!({ "v": 1, "built_at": set.built_at, "presenter": presenter, "songs": songs })
}

/// Did FreeShow hold a show for any song of the set?
fn found(set: &BuiltSet) -> bool {
    set.apps.iter().any(Option::is_some)
}

/// Writes `<dir>/<YYYY-MM-DD>-<fnv1a>.json` and returns its path (a path may be logged,
/// the words never). The file is then the folder's newest, the one [`today_set`] reads. The same
/// name is the same songs: a set without a show never takes the place of a file that has them,
/// and a write that stops half way leaves the old file whole (no song words are ever lost here).
pub fn write_set(set: &BuiltSet, dir: &Path) -> Result<PathBuf, String> {
    let day = set.built_at.get(..10).unwrap_or("undated");
    let path = dir.join(format!("{day}-{}.json", set.fnv1a));
    let write = || -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        if found(set) || !read_set(&path).is_ok_and(|old| found(&old)) {
            let part = path.with_extension("part");
            std::fs::write(&part, serde_json::to_string_pretty(&to_json(set))?)?;
            std::fs::rename(&part, &path)?;
        }
        let file = std::fs::File::options().write(true).open(&path)?;
        file.set_modified(SystemTime::now())
    };
    write().map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

/// A set file read back: the songs as the conductor takes them, with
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
            .map(|(i, x)| Slide {
                kind: x["kind"].as_str().map(str::to_string),
                ..Slide::new(next + i, text(x))
            })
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
        agrees: false,
        changes: 0,
    })
}

/// What the health check's Songs row reads: per song of the
/// built set, FreeShow asked again now.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SetCheck {
    /// Songs with no show of their name now, or with one that has no words, by their place in the set.
    pub missing: Vec<usize>,
    /// Songs FreeShow sent no answer for: nobody knows yet whether they are as they were.
    pub late: usize,
    /// Songs whose fingerprint differs from the set's (a song the set never matched
    /// counts once its show is found).
    pub changed: usize,
    /// Slides over [`MAX_LINES`] in the shows as they are now: a note, never a reason to refuse.
    pub long: usize,
}

impl SetCheck {
    /// The Songs row's code and count: 6 missing before 9 not answered
    /// before 7 changed before 8 long; `None` when the set agrees with FreeShow.
    pub fn worst(&self) -> Option<(u8, usize)> {
        let (missing, late) = ((6, self.missing.len()), (9, self.late));
        [missing, late, (7, self.changed), (8, self.long)]
            .into_iter()
            .find(|&(_, n)| n > 0)
    }
}

/// The health page's set check in the app: the app's presenter,
/// its built set, and where voxxa stands.
pub async fn check_app(state: &crate::AppState) -> Option<SetCheck> {
    let now = crate::gate::following(state).await;
    check_slot(&state.presenter, &state.sessions.set, now).await
}

/// The health page's "Refresh from FreeShow" in the app: [`may_refresh`] on its presenter.
pub async fn may_refresh_app(state: &crate::AppState) -> Result<(), String> {
    let now = crate::gate::following(state).await;
    may_refresh(state.presenter.lock().await.as_ref(), now).await
}

/// Whether a refresh may rebuild the set now: never while voxxa follows
/// (it rebuilds the conductor and clears what was sent; in Manual the place is kept, as with a
/// load), and only from a FreeShow that answers, so a closed one leaves the set, its `app`s and its
/// file as they were.
pub async fn may_refresh(p: &dyn PresentationController, now: Following) -> Result<(), String> {
    if now == Following::On {
        return Err("Songs is running, so I kept the set as it was.".into());
    }
    match p.kind() == PresenterKind::FreeShow && p.answers().await {
        true => Ok(()),
        false => Err("FreeShow isn't answering, so I kept the set as it was.".into()),
    }
}

/// [`check`] of the set in `slot`, if any, against `p`; the slot is read and released
/// before FreeShow is asked. `None` while voxxa follows (the Run card's Check opens the
/// page then): no `get_show` may hold the presenter a slide change waits on. In Manual the
/// hand-back waits for this check, so it asks only about a set that went in since the last one, or
/// in which the last one found something to mend; long slides are no such thing.
pub async fn check_slot(
    pres: &tokio::sync::Mutex<Box<dyn PresentationController>>,
    slot: &Slot,
    now: Following,
) -> Option<SetCheck> {
    let built = lock(slot).clone()?;
    if now == Following::On || (now == Following::Manual && built.agrees) {
        return None;
    }
    let found = check(pres, &built).await?;
    if let Some(set) = lock(slot).as_mut().filter(|set| **set == built) {
        set.agrees = found.missing.is_empty() && found.late + found.changed == 0;
    }
    Some(found)
}

/// `new` is the app that voxxa moves from here on, in place of the one before. The set was compared
/// with that one, so it is compared again, also when both are the same FreeShow.
pub async fn change_app<'a>(
    pres: &'a tokio::sync::Mutex<Box<dyn PresentationController>>,
    slot: &Slot,
    new: Box<dyn PresentationController>,
) -> tokio::sync::MutexGuard<'a, Box<dyn PresentationController>> {
    let mut active = pres.lock().await;
    let _ = active.disconnect().await;
    *active = new;
    if let Some(set) = lock(slot).as_mut() {
        (set.agrees, set.changes) = (false, set.changes + 1);
    }
    active
}

/// [`SetCheck`] for `set` against `p`; `None` unless `p` is a connected FreeShow. One that does not
/// answer is asked for no song: all of them are late (closed, it is the Slides-app row's red alone,
/// `readiness::check`). When a song has no show, or no answer came for it, the list of shows is read
/// again, once, and every song looked up by it: its show may have been added or renamed just now, and
/// so may another's. A song without an answer after [`PATIENCE`] is the last one asked for: the rest are
/// late too. The app's presenter is let go between two songs, so Next and Back one wait for one of them,
/// never for the set.
pub async fn check(
    pres: &tokio::sync::Mutex<Box<dyn PresentationController>>,
    set: &BuiltSet,
) -> Option<SetCheck> {
    let p = pres.lock().await;
    if p.kind() != PresenterKind::FreeShow || !p.is_connected() {
        return None;
    }
    if !p.answers().await {
        let late = set.songs.len();
        return Some(SetCheck {
            late,
            ..SetCheck::default()
        });
    }
    drop(p);
    let (mut names_read, began) = (false, Instant::now());
    let c = 'songs: loop {
        let mut c = SetCheck::default();
        for (place, (song, app)) in set.songs.iter().zip(&set.apps).enumerate() {
            // On a line of its own: in the `match` the lock would last through its arms, and one of
            // them takes it again.
            let read = pres.lock().await.show_slides(&song.title).await;
            match read {
                Ok(Some(now)) if now.has_words() => {
                    // The id too: a show that was put into FreeShow again has a new one, and the
                    // hand-back knows the slide that is up by it.
                    let same = app.as_ref().is_some_and(|a| {
                        (&a.show_id, &a.fingerprint) == (&now.show_id, &now.fingerprint)
                    });
                    c.changed += usize::from(!same);
                    c.long += (now.slides.iter())
                        .filter(|s| parse::line_count(&s.text) > MAX_LINES)
                        .count();
                }
                Err(_) if began.elapsed() > PATIENCE => {
                    c.late += set.songs.len() - place;
                    break;
                }
                _ if !names_read => {
                    names_read = true;
                    pres.lock().await.read_shows().await;
                    continue 'songs;
                }
                Ok(_) => c.missing.push(place),
                Err(_) => c.late += 1,
            }
        }
        break c;
    };
    log::info!(
        "[SETSOURCE] check: {} missing, {} not answered, {} changed, {} long",
        c.missing.len(),
        c.late,
        c.changed,
        c.long
    );
    Some(c)
}

/// The session log's `start` line fields: the set's `setlist` fingerprint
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

/// One Songs start, Refresh or launch load at a time: each holds this from its checks to its
/// install or the microphone's start, so no set is installed under a session that has begun.
pub static ARMING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// The operator's inline slide edit: the words go into the running conductor without a
/// reload (place and blank state stay), into the set, and into a set file of their own, so a restart
/// brings them back. The file with the old words stays.
pub async fn edit_on(
    (slot, conductor): (&Slot, &tokio::sync::Mutex<Option<Conductor>>),
    global: usize,
    text: String,
    dir: Option<&Path>,
) -> Result<(), String> {
    let mut c = conductor.lock().await;
    let c = c.as_mut().ok_or("No setlist loaded")?;
    if !c.update_slide_text(global, text.clone()) {
        return Err(format!("No slide {global} in the setlist"));
    }
    if let Some(set) = lock(slot).as_mut() {
        let mut slides = set.songs.iter_mut().flat_map(|s| &mut s.slides);
        if let Some(slide) = slides.nth(global) {
            slide.text = text;
        }
        (set.fnv1a, set.built_at, set.file) = (fnv(&set.songs), now_local(), None);
        keep(set, dir);
    }
    Ok(())
}

/// [`rebuild_into`] for a set that goes into the app: a song keeps the words put right in it by hand
/// while its show is as it was then. The words are known from the set in `slot`, or after a restart
/// from the file in `dir` that these songs were kept in.
pub async fn rebuild_for(
    p: &dyn PresentationController,
    slot: &Slot,
    songs: Vec<Song>,
    dir: Option<&Path>,
) -> BuiltSet {
    let name = format!("-{}.json", fnv(&songs));
    let mut known = Vec::from_iter(lock(slot).clone());
    known.extend(dir.and_then(|d| read_set(&newest(d, |n| n.ends_with(&name))?).ok()));
    rebuild_from(p, songs, &known, dir, true).await
}

/// `songs` becomes the app's set, for a load or a Refresh: re-sliced from FreeShow when it is the
/// connected presenter ([`rebuild_for`]), then [`install_app`].
pub async fn load_app(state: &crate::AppState, songs: Vec<Song>) -> Vec<Song> {
    let p = state.presenter.lock().await;
    let set = &state.sessions.set;
    let built = rebuild_for(p.as_ref(), set, songs, sets_dir().as_deref()).await;
    drop(p);
    install_app(state, built).await
}

/// Where `global`, a slide of `old`, stands in `new`: the same words at the same place of a song
/// with the same title, looked for at the song's own turn first (a set may hold a song twice).
fn place(old: &[Song], global: i64, new: &[Song]) -> Option<(usize, usize)> {
    let mut slides = (old.iter().enumerate())
        .flat_map(|(i, s)| s.slides.iter().enumerate().map(move |(j, x)| (i, j, s, x)));
    let (turn, slide, song, up) = slides.nth(usize::try_from(global).ok()?)?;
    let same = |i: &usize| {
        let there = new.get(*i).filter(|s| s.title == song.title);
        there.is_some_and(|s| s.slides.get(slide).is_some_and(|x| x.text == up.text))
    };
    let at = std::iter::once(turn).chain(0..new.len()).find(same)?;
    Some((at, slide))
}

/// `built` into the parts: the slot, a conductor of its songs, and what was sent cleared (a new set
/// numbers its slides afresh; the blank state is the presenter's). While a session runs (`running`:
/// voxxa is in Manual then) the slide on screen keeps its place when it is in the new set
/// too, as a re-anchor puts it. What is `known` of each song goes in with it. Nothing is sent.
pub async fn install_on(
    slot: &Slot,
    (conductor, sent): (
        &tokio::sync::Mutex<Option<Conductor>>,
        &tokio::sync::Mutex<crate::Sent>,
    ),
    built: BuiltSet,
    known: Vec<Order>,
    cfg: crate::SmartConfig,
    running: bool,
) -> Vec<Song> {
    let songs = built.songs.clone();
    let mut next = Conductor::new(songs.clone(), cfg);
    next.remember(known);
    let mut c = conductor.lock().await;
    let mut sent = sent.lock().await;
    let old = lock(slot).replace(built).filter(|_| running);
    let at = (old.zip(sent.global)).and_then(|(old, g)| place(&old.songs, g, &songs));
    if let Some((song, slide)) = at {
        next.anchor(song, slide, Instant::now(), sent.blank);
    }
    sent.global = at.map(|_| next.current_index() as i64);
    (sent.song, sent.late_key) = (at.map(|(song, _)| song), sent.late_key && at.is_some());
    *c = Some(next);
    songs
}

/// What the folder of this PC knows of these songs, each with its code ([`carry::known`]).
pub async fn known_app(state: &crate::AppState, songs: &[Song]) -> Vec<(Order, u8)> {
    let (last, idle) = (&state.sessions.learned, !state.sessions.is_running());
    carry::known(songs, store::this_pc, last, idle).await
}

/// A start that keeps the set: the folder is read anew, so that a rehearsal of this morning counts, and
/// after an Off inside a song what was sung before it.
pub async fn learned_since(
    sessions: &crate::Sessions,
    conductor: &tokio::sync::Mutex<Option<Conductor>>,
    folder: impl FnOnce() -> Result<PathBuf, String> + Send + 'static,
) {
    let songs = lock(&sessions.set).as_ref().map(|set| set.songs.clone());
    let known = carry::known(&songs.unwrap_or_default(), folder, &sessions.learned, true).await;
    if let Some(c) = conductor.lock().await.as_mut() {
        c.remember(known.into_iter().map(|song| song.0).collect());
    }
}

/// `built` becomes the app's set, by [`install_on`]. It has a set file from here on
/// ([`keep`]). The songs go back for the window.
pub async fn install_app(state: &crate::AppState, mut built: BuiltSet) -> Vec<Song> {
    keep(&mut built, sets_dir().as_deref());
    let known = known_app(state, &built.songs).await;
    let known = known.into_iter().map(|song| song.0).collect();
    let cfg = state.smart_config.lock().await.clone();
    let (parts, running) = (
        (&*state.conductor, &*state.sent),
        state.sessions.is_running(),
    );
    let songs = install_on(&state.sessions.set, parts, built, known, cfg, running).await;
    log::info!("Loaded setlist with {} songs", songs.len());
    songs
}

/// The set. A crash of the listening loop leaves it whole.
pub(crate) fn lock(slot: &Slot) -> std::sync::MutexGuard<'_, Option<BuiltSet>> {
    slot.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Songs armed: the set in `slot` re-sliced from `p` as Refresh does.
/// `None` keeps the set as loaded: no set, `p` not a connected FreeShow that answers, or a rebuild
/// that found no show at all (never `plain` over a built set). The set file is written only
/// for a set that is kept, so a rebuild that found nothing never writes `app: null` over the file
/// the loaded set was built into (same songs, same day, same name). The check that
/// let voxxa start was of these songs, so with a show for each they are not compared again; and each
/// is looked up by the names that check knew, or a show renamed since would be lost as voxxa starts.
pub async fn at_songs(
    p: &dyn PresentationController,
    slot: &Slot,
    dir: Option<&Path>,
) -> Option<BuiltSet> {
    let set = lock(slot).clone()?;
    let mut built = rebuild_from(p, set.songs.clone(), &[set], None, false).await;
    if !found(&built) {
        return None;
    }
    file_into(&mut built, dir);
    built.agrees = built.apps.iter().all(Option::is_some);
    Some(built)
}

/// A set that goes in has a file, with FreeShow or without: a restart then brings the
/// songs put in last, never the set before them. One that [`rebuild_into`] has filed is left.
pub fn keep(set: &mut BuiltSet, dir: Option<&Path>) {
    if set.file.is_none() {
        file_into(set, dir);
    }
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

/// The file of `dir` written last, of those whose name is `ours`.
fn newest(dir: &Path, ours: impl Fn(&str) -> bool) -> Option<PathBuf> {
    let files = (std::fs::read_dir(dir).ok()?.flatten())
        .filter(|e| e.file_name().to_str().is_some_and(&ours));
    let last = files.max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok());
    last.map(|e| e.path())
}

/// The newest set file built on `day` (`YYYY-MM-DD`) in `dir`, read back and checked: files of
/// another day are not looked at; `None` when there is none or it does not read as a set.
pub fn today_set(dir: &Path, day: &str) -> Option<BuiltSet> {
    let today = format!("{day}-");
    let file = newest(dir, |n| n.starts_with(&today) && n.ends_with(".json"))?;
    match read_set(&file) {
        Ok(set) if check_setlist(&set.songs).is_ok() => Some(set),
        _ => {
            log::warn!("[SETSOURCE] today's set file does not read as a set");
            None
        }
    }
}

/// Today's set at launch: the newest set file built today becomes the set
/// without asking FreeShow (a closed one must keep the `app`s); nothing is sent. No songs when a set
/// is already loaded, a session runs, or no file was built today.
pub async fn today_app(state: &crate::AppState) -> Vec<Song> {
    let _one = state.readiness.gate.changing().await;
    if lock(&state.sessions.set).is_some() || state.sessions.is_running() {
        return Vec::new();
    }
    let day = now_local();
    match sets_dir().and_then(|d| today_set(&d, day.get(..10)?)) {
        Some(set) => install_app(state, set).await,
        None => Vec::new(),
    }
}

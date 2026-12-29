//! What the window says of this PC's graphics card (the set-up guide's step about it). The trial
//! decides (`gpu::try_card`), and names the card it ran on. Windows' own list names the card and its
//! maker after a trial that ran on none, and knows of a better card that the trial did not find.

use super::helper::{self, lock, Helper};
use super::{fallback, gpu, in_use, TranscriptionEngine, WhisperModel};
use crate::AppState;
use gpu::{Backend, Said};
use serde::Serialize;
use std::io::ErrorKind::TimedOut;
use std::sync::Mutex;
use tauri::State;

/// The makers whose cards voxxa can use: the PCI number, the name, and the page with the drivers. In a
/// PC with two cards the first of this order is the one with its own memory: a laptop's second card is
/// Intel's or AMD's. whisper.cpp takes that one too, if its driver is there; else it takes the other.
const MAKERS: [(&str, &str, &str); 3] = [
    (
        "VEN_10DE",
        "NVIDIA",
        "https://www.nvidia.com/en-us/drivers/",
    ),
    (
        "VEN_1002",
        "AMD",
        "https://www.amd.com/en/support/download/drivers.html",
    ),
    (
        "VEN_8086",
        "Intel",
        "https://www.intel.com/content/www/us/en/support/articles/000090440/graphics.html",
    ),
];

#[derive(Debug)]
pub struct Card {
    pub name: String,
    /// Its maker's page with the drivers.
    pub page: &'static str,
    rank: usize,
}

/// The card behind one line of Windows' list; None for one of no known maker. Without its driver a card
/// has a name of Windows' own ("Microsoft Basic Display Adapter"), in the language of the PC, that says
/// nothing of it: then the maker's name is the better one.
pub fn card(name: &str, id: &str) -> Option<Card> {
    let rank = MAKERS.iter().position(|(pci, ..)| id.contains(pci))?;
    let (_, maker, page) = MAKERS[rank];
    let own = rank_of(name) < MAKERS.len();
    let name = if own { name } else { maker }.into();
    Some(Card { name, page, rank })
}

/// The place of a card's maker in `MAKERS`, from the card's own name; past the last one if it has none.
fn rank_of(name: &str) -> usize {
    let made = |(_, maker, _): &(&str, &str, &str)| {
        name.contains(maker) || *maker == "AMD" && name.contains("Radeon")
    };
    MAKERS.iter().position(made).unwrap_or(MAKERS.len())
}

/// The card to name, of a list of (name, id).
pub fn best(list: Vec<(String, String)>) -> Option<Card> {
    let cards = list.iter().filter_map(|(name, id)| card(name, id));
    cards.min_by_key(|c| c.rank)
}

/// What there is to say; the window has the sentences.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Found {
    /// The card is being tried.
    Looking,
    /// No model is loaded, so nothing was tried.
    NoFile,
    Works,
    /// Nothing ran on a card that should, or it ran too slowly on a lesser one: the card probably needs
    /// a new driver.
    Driver,
    None,
    Slow,
    /// The check did not end: no verdict on the card.
    Busy,
}

/// The answers of the last trial, as `heard` leaves them, and the name of the card that it ran on, if it
/// ran on one, or that a helper has listened on since.
static SAID: Mutex<(Vec<Said>, String)> = Mutex::new((Vec::new(), String::new()));

/// The helper that listens from here on is on the card of this `name`. After a fault that can be the other
/// one of two.
pub(super) fn listens_on(name: &str) {
    lock(&SAID).1 = name.into();
}

/// `gpu::try_card`, its answers kept for the window.
pub fn try_card(card: &helper::Card, models: &[WhisperModel]) -> Option<(usize, Helper)> {
    let (mut said, mut ran) = (Vec::new(), String::new());
    let picked = gpu::try_card(card, models, &mut said, &mut ran);
    let said = heard(models.len(), picked.as_ref().map(|p| p.0), said);
    *lock(&SAID) = (said, ran);
    picked
}

/// A trial that ended before the last model, for want of time or with one `picked`, gets a `TimedOut`
/// more. Read only when the picked one is not on the card after all: another program took its room, or
/// the card failed since then.
pub fn heard(models: usize, picked: Option<usize>, mut said: Vec<Said>) -> Vec<Said> {
    if picked.is_some() || said.len() < models {
        said.push(Err(TimedOut));
    }
    said
}

/// The table of the step: whether the model in use runs `on_card`, else what the helpers `said` of the
/// card they `ran` on. `card` is the best one of Windows' list.
pub fn found(on_card: bool, said: &[Said], ran: &str, card: Option<&Card>) -> Found {
    // Was the trial kept from a better card? One whose name goes on around `ran` is that card itself:
    // an older driver leaves the maker out.
    let kept_from = |c: &Card| c.rank < rank_of(ran) && !c.name.contains(ran);
    match card {
        _ if on_card => Found::Works,
        _ if said.contains(&Err(TimedOut)) => Found::Busy,
        _ if said.iter().any(Result::is_ok) && !card.is_some_and(kept_from) => Found::Slow,
        Some(_) => Found::Driver,
        None => Found::None,
    }
}

/// The card that the sentence is about: the one that a driver is missing for, else the one the trial
/// `ran` on, if that is known.
pub fn named(found: Found, ran: &str, card: Option<Card>) -> Option<String> {
    if found == Found::Driver || ran.is_empty() {
        return card.map(|c| c.name);
    }
    Some(ran.into())
}

#[derive(Debug, Serialize)]
pub struct Status {
    pub found: Found,
    pub name: Option<String>,
    /// How long the card has been tried by now.
    ms: Option<u64>,
}

/// For the guide's step. None in a build without the card, whose guide has no such step.
#[tauri::command(async)]
pub fn card_status(state: State<'_, AppState>) -> Option<Status> {
    let listens = state.sessions.idle.try_lock().is_err();
    cfg!(feature = "gpu-vulkan").then(|| status(&state.transcription, listens))
}

/// After a fault a new helper that is ready listens from here on, as after a check: else the page would
/// say that the card does not. While somebody `listens` that is for their loop.
pub fn status(engine: &tokio::sync::Mutex<TranscriptionEngine>, listens: bool) -> Status {
    fallback::before_songs(engine, listens);
    let ms = gpu::getting_ready().map(|d| d.as_millis() as u64);
    let card = best(displays());
    let last = lock(&SAID);
    let (said, ran) = &*last;
    let found = match in_use() {
        _ if ms.is_some() => Found::Looking,
        Some(m) => found(m.backend == Backend::Vulkan, said, ran, card.as_ref()),
        None => Found::NoFile,
    };
    let name = named(found, ran, card);
    Status { found, name, ms }
}

/// The driver page of this card's maker, in the person's browser. The window names no address.
#[tauri::command]
pub fn open_driver_page(app: tauri::AppHandle) -> Result<(), String> {
    let card = best(displays()).ok_or("no card of a maker we know")?;
    crate::help::open(&app, card.page)
}

/// The display cards on this PC's PCI bus, each with its name and its id, from Windows' list of
/// devices. Not from its list of displays (`EnumDisplayDevices`): in a remote session that has the remote
/// display alone. Asked by the PCI class, which a card without any driver has too.
#[cfg(windows)]
pub fn displays() -> Vec<(String, String)> {
    #[link(name = "cfgmgr32")]
    extern "system" {
        fn CM_Get_Device_ID_List_SizeW(len: *mut u32, of: *const u16, flags: u32) -> u32;
        fn CM_Get_Device_ID_ListW(of: *const u16, out: *mut u16, len: u32, flags: u32) -> u32;
        fn CM_Locate_DevNodeW(node: *mut u32, id: *const u16, flags: u32) -> u32;
        fn CM_Get_DevNode_Registry_PropertyW(
            node: u32,
            property: u32,
            kind: *mut u32,
            out: *mut u16,
            bytes: *mut u32,
            flags: u32,
        ) -> u32;
    }
    const PLUGGED_IN: u32 = 0x100 | 0x1; // CM_GETIDLIST_FILTER_PRESENT | CM_GETIDLIST_FILTER_ENUMERATOR
    const NAME: u32 = 0x1; // CM_DRP_DEVICEDESC
    const KINDS: u32 = 0x3; // CM_DRP_COMPATIBLEIDS
    let pci: Vec<u16> = "PCI\0".encode_utf16().collect();
    let mut len = 0;
    // SAFETY: here and below: texts that end in a zero, and room whose size Windows is told.
    unsafe { CM_Get_Device_ID_List_SizeW(&mut len, pci.as_ptr(), PLUGGED_IN) };
    let mut ids = vec![0; len as usize];
    if unsafe { CM_Get_Device_ID_ListW(pci.as_ptr(), ids.as_mut_ptr(), len, PLUGGED_IN) } != 0 {
        return Vec::new();
    }
    let about = |node, property| {
        let (mut text, mut kind) = ([0; 2048], 0);
        let mut bytes = std::mem::size_of_val(&text) as u32;
        let to = text.as_mut_ptr();
        let no = unsafe {
            CM_Get_DevNode_Registry_PropertyW(node, property, &mut kind, to, &mut bytes, 0)
        };
        let end = if no == 0 { bytes as usize / 2 } else { 0 };
        String::from_utf16_lossy(&text[..end])
    };
    (ids.split(|&c| c == 0).filter(|id| !id.is_empty()))
        .filter_map(|id| {
            let mut node = 0;
            let no = unsafe { CM_Locate_DevNodeW(&mut node, id.as_ptr(), 0) };
            (no == 0 && about(node, KINDS).contains("CC_03")).then(|| {
                let name = about(node, NAME).trim_end_matches('\0').to_string();
                (name, String::from_utf16_lossy(id))
            })
        })
        .collect()
}

#[cfg(not(windows))]
pub fn displays() -> Vec<(String, String)> {
    Vec::new()
}

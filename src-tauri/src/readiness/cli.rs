//! `voxxad --check-ready`: the health check from the command line, every item one
//! line of `name code number colour`, then `framework runs skipped` (what was read of the songs
//! sung before, and how many lines or files could not be), then `top health can_start colour`;
//! `--json` prints the page's shape. The canary runs voxxad on itself; the manifest is diffed, or
//! written with `--write-manifest`. Probes only: no key is pressed, no loop starts, nothing is
//! dispatched.

use super::canary;
use super::check::{self, App, CanaryResult};
use super::gui::{data_dir, Probe};
use super::manifest::{sha256_file, Manifest};
use crate::listen::check_setlist;
use crate::practice::{carry, store};
use crate::{make_controller, PresenterConfig, PresenterKind, Setlist, Song};
use crate::{TranscriptionEngine, WhisperModel};
use serde_json::json;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::time::Duration;
use time::{macros::format_description, Date, OffsetDateTime, UtcOffset};

const USAGE: &str = "\
usage: voxxad --check-ready --setlist <json> [options]
  --manifest <json>         the frozen manifest to diff
  --write-manifest <json>   write what runs now (with the canary's result when it ran)
  --framework <folder>      what was sung before (default: this PC's folder)
  --device <name>           the input by name (Default is a note); level and floor are sampled
  --seconds <n>             the sample's length (default 10; 0 skips the sample)
  --presenter freeshow|keystroke|none   the slides app (default none)
  --host <host> --port <port>           FreeShow's address (password: VOXXA_FS_KEY)
  --freeshow-version <s>    the version pinned in the church profile
  --model <name>            the model file to hash, and the canary's model
  --canary <wav>            run voxxad on this recording in shadow, compare with the manifest
  --budget <s>              the canary's time budget (default 30)
  --report-dir <dir> --log-dir <dir>   the folders that must be writable
  --rdp 0|1 --vram-mib <n>  inject the system checks (the tests, the tech lead)
  --json                    print the page's JSON instead of the lines";

const FREESHOW_PORT: u16 = 5505;

#[derive(Default)]
struct Args {
    setlist: Option<String>,
    manifest: Option<String>,
    write: Option<String>,
    framework: Option<String>,
    device: Option<String>,
    seconds: Option<u64>,
    presenter: Option<String>,
    host: Option<String>,
    port: Option<u16>,
    freeshow_version: Option<String>,
    model: Option<String>,
    canary: Option<String>,
    budget: Option<u64>,
    report_dir: Option<String>,
    log_dir: Option<String>,
    rdp: Option<bool>,
    vram: Option<u32>,
    json: bool,
    help: bool,
}

/// `text` as a `T`, or an error naming the flag.
fn num<T: std::str::FromStr>(flag: &str, text: String) -> Result<T, String>
where
    T::Err: std::fmt::Display,
{
    text.parse().map_err(|e| format!("{flag}: {e}"))
}

fn parse(mut it: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut a = Args::default();
    while let Some(flag) = it.next() {
        let mut value = || it.next().ok_or(format!("{flag} needs a value"));
        match flag.as_str() {
            "--setlist" => a.setlist = Some(value()?),
            "--manifest" => a.manifest = Some(value()?),
            "--write-manifest" => a.write = Some(value()?),
            "--framework" => a.framework = Some(value()?),
            "--device" => a.device = Some(value()?),
            "--seconds" => a.seconds = Some(num(&flag, value()?)?),
            "--presenter" => a.presenter = Some(value()?),
            "--host" => a.host = Some(value()?),
            "--port" => a.port = Some(num(&flag, value()?)?),
            "--freeshow-version" => a.freeshow_version = Some(value()?),
            "--model" => a.model = Some(value()?),
            "--canary" => a.canary = Some(value()?),
            "--budget" => a.budget = Some(num(&flag, value()?)?),
            "--report-dir" => a.report_dir = Some(value()?),
            "--log-dir" => a.log_dir = Some(value()?),
            "--rdp" => a.rdp = Some(num::<u8>(&flag, value()?)? != 0),
            "--vram-mib" => a.vram = Some(num(&flag, value()?)?),
            "--json" => a.json = true,
            "--help" | "-h" => a.help = true,
            _ => {
                return Err(format!(
                    "unknown argument {flag}; see voxxad --check-ready --help"
                ))
            }
        }
    }
    Ok(a)
}

/// The check: gather, evaluate, print; the manifest written when asked.
pub fn main(args: impl Iterator<Item = String>, offset: UtcOffset) -> Result<(), String> {
    let a = parse(args)?;
    if a.help {
        println!("{USAGE}");
        return Ok(());
    }
    let setlist = a.setlist.as_deref().ok_or("--setlist is required")?;
    let songs = load(Path::new(setlist))?;
    let (mut inputs, current) = gather(&a, &songs, offset)?;
    // As in the app: a folder that fails means that no song is known. It counts as one thing not read.
    let folder = (a.framework.as_ref()).map_or_else(store::this_pc, |dir| Ok(dir.into()));
    let read = folder.map(|dir| store::read(&dir, None));
    let (runs, skipped) = read.unwrap_or_else(|e| (vec![], vec![e]));
    inputs.statuses = carry::knows(&runs, &songs);
    let (runs, skipped) = (runs.len(), skipped.len());
    let report = check::evaluate(&inputs);
    if let Some(path) = &a.write {
        current.write(Path::new(path))?;
    }
    if a.json {
        let mut page = report.json();
        page["framework"] = json!([runs, skipped]);
        println!("{page}");
    } else {
        let mut lines = report.lines();
        lines.insert(lines.len() - 1, format!("framework {runs} {skipped}"));
        lines.iter().for_each(|l| println!("{l}"));
    }
    Ok(())
}

fn load(path: &Path) -> Result<Vec<Song>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let setlist: Setlist =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    check_setlist(&setlist.setlist)?;
    Ok(setlist.setlist)
}

/// A date at the start of the setlist's file name (`YYYY-MM-DD` or `YYYYMMDD`) against today;
/// `None` when the name carries none.
pub fn plan_is_today(path: &Path, today: Date) -> Option<bool> {
    let stem = path.file_stem()?.to_str()?;
    let digits: String = stem
        .chars()
        .take(10)
        .filter(|c| c.is_ascii_digit())
        .collect();
    let date = Date::parse(digits.get(..8)?, format_description!("[year][month][day]")).ok()?;
    Some(date == today)
}

/// This PC's own LAN address, through the route a packet to a far address would take (nothing
/// is sent).
pub fn lan_ip() -> Option<IpAddr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect((Ipv4Addr::new(10, 255, 255, 255), 1)).ok()?;
    Some(socket.local_addr().ok()?.ip()).filter(|ip| !ip.is_loopback())
}

/// Does anything answer a TCP connect at `addr` within a second? (The loopback self-probe:
/// FreeShow should answer only on loopback)
pub fn answers(addr: SocketAddr) -> bool {
    TcpStream::connect_timeout(&addr, Duration::from_secs(1)).is_ok()
}

/// The model to hash: `--model <name>`, else the smallest downloaded; its name for the canary
/// and its SHA-256 ("" with none).
fn model_sha256(name: Option<&str>) -> (Option<String>, String) {
    let engine = TranscriptionEngine::new();
    let wanted = name.map(|n| format!("ggml-{n}.bin"));
    let model: Option<WhisperModel> = (engine.model_status().into_iter())
        .find(|(m, downloaded, _)| wanted.as_deref().map_or(*downloaded, |w| m.filename() == w))
        .map(|(m, _, _)| m);
    let sha = model
        .as_ref()
        .and_then(|m| sha256_file(&engine.model_dir().join(m.filename())).ok());
    (
        model.map(|m| m.filename().to_string()),
        sha.unwrap_or_default(),
    )
}

/// The slides app: FreeShow asked with the password from the environment (the driver's own
/// connect, which also refuses an API with no password) and the LAN self-probe; Presenter by its
/// process; `none` for neither.
fn probe_app(a: &Args) -> Result<App, String> {
    match a.presenter.as_deref().unwrap_or("none") {
        "freeshow" => {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build();
            let mut presenter = make_controller(PresenterKind::FreeShow);
            let config = PresenterConfig {
                host: a.host.clone(),
                port: a.port,
                password: std::env::var("VOXXA_FS_KEY").ok(),
                ..Default::default()
            };
            let answering = rt
                .map_err(|e| e.to_string())?
                .block_on(presenter.connect(config))
                .is_ok();
            let port = a.port.unwrap_or(FREESHOW_PORT);
            let lan = lan_ip().is_some_and(|ip| answers(SocketAddr::new(ip, port)));
            Ok(App::probe("freeshow", Some(answering), lan))
        }
        kind @ ("keystroke" | "none") => Ok(App::probe(kind, None, false)),
        other => Err(format!(
            "unknown presenter {other}; see voxxad --check-ready --help"
        )),
    }
}

/// The canary against the manifest: its actions must equal the recorded list (any list passes
/// a manifest with none) and its pass time is compared with the recorded one.
fn run_canary(
    a: &Args,
    wav: &str,
    model: Option<&str>,
    old: Option<&Manifest>,
    current: &mut Manifest,
) -> Result<CanaryResult, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let setlist = Path::new(a.setlist.as_deref().unwrap_or_default());
    let budget = Duration::from_secs(a.budget.unwrap_or(30));
    let failed = CanaryResult {
        pass_ms: None,
        expected_ms: None,
        actions_ok: false,
    };
    let Ok(c) = canary::run(&exe, Path::new(wav), setlist, model, budget) else {
        return Ok(failed);
    };
    let expected = old.map(|m| m.canary_actions.clone()).unwrap_or_default();
    current.canary_actions = c.actions.clone();
    current.canary_pass_ms = c.pass_p95_ms;
    current.backend = c.backend.unwrap_or_default();
    Ok(CanaryResult {
        pass_ms: c.pass_p95_ms,
        expected_ms: old.and_then(|m| m.canary_pass_ms),
        actions_ok: expected.is_empty() || expected == c.actions,
    })
}

fn gather(
    a: &Args,
    songs: &[Song],
    offset: UtcOffset,
) -> Result<(check::Inputs, Manifest), String> {
    let app = probe_app(a)?;
    let old = a
        .manifest
        .as_deref()
        .map(|p| Manifest::read(Path::new(p)))
        .transpose()?;
    let (model_file, sha) = model_sha256(a.model.as_deref());
    let today = OffsetDateTime::now_utc().to_offset(offset).date();
    let dir = |given: &Option<String>, sub: &str| {
        given.as_ref().map(PathBuf::from).or_else(|| data_dir(sub))
    };
    let probe = Probe {
        device: a.device.clone(),
        seconds: Duration::from_secs(a.seconds.unwrap_or(10)),
        songs,
        app,
        model_sha256: sha,
        freeshow_version: a
            .freeshow_version
            .clone()
            .or_else(|| old.as_ref()?.freeshow_version.clone()),
        old: old.clone(),
        sessions: dir(&a.log_dir, "sessions"),
        reports: dir(&a.report_dir, "reports"),
        hold: 1,
        remote: a.rdp,
        vram_mib: a.vram,
        plan_date_ok: a
            .setlist
            .as_deref()
            .and_then(|s| plan_is_today(Path::new(s), today)),
    };
    let (mut inputs, mut current) = probe.inputs();
    if let Some(wav) = &a.canary {
        let model = model_file
            .as_deref()
            .and_then(|f| f.strip_prefix("ggml-")?.strip_suffix(".bin"));
        inputs.canary = Some(run_canary(a, wav, model, old.as_ref(), &mut current)?);
        inputs.manifest = old.map(|m| m.diff(&current)); // only now is it known where the model runs
    }
    Ok((inputs, current))
}

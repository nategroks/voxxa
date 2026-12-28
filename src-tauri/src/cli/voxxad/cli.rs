//! `voxxad`'s command line: the flags and the recogniser they configure.
//! Uses only `voxxa_lib`, so `tests/voxxad_events.rs` includes this file
//! and tests the wiring without a Whisper model.

use serde_json::{json, Value};
use std::str::FromStr;
use voxxa_lib::evidence::reader::ReaderConfig;
use voxxa_lib::input::InputConfig;
use voxxa_lib::transcription::{Decode, DecoderSettings, Rolling};

#[derive(Default)]
pub struct Args {
    pub setlist: Option<String>,
    pub wav: Option<String>,
    pub realtime: bool,
    pub device: Option<String>,
    pub presenter: Option<String>,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub shadow: bool,
    pub replay: Option<String>,
    pub list_devices: bool,
    pub model: Option<String>,
    pub log_dir: Option<String>,
    pub bias: bool,
    pub decoder: DecoderSettings,
    pub input: Option<InputConfig>,
    /// The reader's settings and the folder of the memory, when it is not
    /// this PC's own.
    pub reader: Option<ReaderConfig>,
    pub framework: Option<String>,
    /// The order re-sliced from FreeShow's slides before the loop runs.
    pub set_from_freeshow: bool,
    pub help: bool,
}

/// `text` as a `T` that passes `ok`, or an error naming the flag.
fn num<T: FromStr>(flag: &str, text: String, ok: fn(&T) -> bool) -> Result<Option<T>, String> {
    let n = text.parse().ok().filter(ok);
    n.map(Some).ok_or(format!("{flag}: not a valid value"))
}

/// The reader's settings as typed. A session log may hold a name this build does not know, and is
/// read all the same; here it is a slip, and the run would start with the default value. So is the
/// pace without the move it is for: it would do nothing.
fn reader(text: &str) -> Result<ReaderConfig, String> {
    let given: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let known = json!(ReaderConfig::default());
    let mut names = given.as_object().into_iter().flat_map(|given| given.keys());
    let alone = given["pace"] == true && given["ahead"] != true;
    match names.find(|name| known.get(name).is_none()) {
        Some(name) => Err(format!("no setting is called {name}")),
        None if alone => Err("\"pace\" needs \"ahead\"".into()),
        None => serde_json::from_value(given).map_err(|e| e.to_string()),
    }
}

pub fn parse_args(mut it: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut a = Args::default();
    while let Some(flag) = it.next() {
        let mut value = || it.next().ok_or(format!("{flag} needs a value"));
        match flag.as_str() {
            "--setlist" => a.setlist = Some(value()?),
            "--stdin-audio" => a.wav = Some(value()?),
            "--device" => a.device = Some(value()?),
            "--presenter" => a.presenter = Some(value()?),
            "--host" => a.host = Some(value()?),
            "--port" => a.port = Some(value()?.parse().map_err(|e| format!("--port: {e}"))?),
            "--replay" => a.replay = Some(value()?),
            "--model" => a.model = Some(value()?),
            "--log-dir" => a.log_dir = Some(value()?),
            "--realtime" => a.realtime = true,
            "--shadow" => a.shadow = true,
            "--bias" => a.bias = true,
            "--set-from-freeshow" => a.set_from_freeshow = true,
            // whisper.cpp starts n_threads - 1 threads every pass (so 1 to 64), fails
            // every pass whose audio_ctx is over 1500, and never ends its list of
            // temperatures on a tiny step (so 0, or 0.01 to 1).
            "--reuse-state" => a.decoder.reuse_state = true,
            "--max-tokens" => a.decoder.max_tokens = num(&flag, value()?, |&n| n > 0)?,
            "--n-threads" => a.decoder.n_threads = num(&flag, value()?, |n| (1..65).contains(n))?,
            "--audio-ctx" => a.decoder.audio_ctx = num(&flag, value()?, |n| (1..1501).contains(n))?,
            "--temperature-inc" => {
                a.decoder.temperature_inc =
                    num(&flag, value()?, |&t| t == 0.0 || (0.01..=1.0).contains(&t))?
            }
            "--input" => {
                a.input =
                    Some(serde_json::from_str(&value()?).map_err(|e| format!("--input: {e}"))?)
            }
            "--reader" => a.reader = Some(reader(&value()?).map_err(|e| format!("--reader: {e}"))?),
            "--framework" => a.framework = Some(value()?),
            "--list-devices" => a.list_devices = true,
            "--help" | "-h" => a.help = true,
            _ => return Err(format!("unknown argument {flag}; see voxxad --help")),
        }
    }
    Ok(a)
}

/// The hop recogniser over `decode`, biased only with `--bias`.
pub fn recognizer<D: Decode>(args: &Args, decode: D) -> Rolling<D> {
    let mut recognizer = Rolling::new(decode);
    recognizer.bias_enabled = args.bias;
    recognizer
}

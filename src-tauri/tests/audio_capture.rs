//! Listening must work on devices that capture only at their
//! mix rate (44.1 / 48 kHz on Windows shared mode). No audio device is opened.

use cpal::traits::HostTrait;
use cpal::SupportedStreamConfigRange as Range;
use cpal::{SampleFormat, SampleRate, SupportedBufferSize, SupportedStreamConfig};
use std::process::Command;
use voxxa_lib::{
    choose_config, downmix, inputs, AudioEngine, Resampler, TranscriptionEngine, WhisperModel,
};

/// Linux names one microphone a dozen times. The one name that follows its sound settings is the choice.
#[test]
fn linux_shows_the_input_of_its_sound_settings_alone() {
    let shown =
        |linux, names: &[&str]| inputs(names.iter().map(|n| n.to_string()).collect(), linux);
    let many = ["hw:CARD=USB,DEV=0", "jack", "pulse", "pipewire", "default"];
    assert_eq!(shown(true, &many), ["pipewire"]);
    assert_eq!(shown(true, &["samplerate", "default", "pulse"]), ["pulse"]);
    assert_eq!(
        shown(true, &["default", "hw:CARD=USB"]),
        ["default", "hw:CARD=USB"],
        "neither: all"
    );
    assert_eq!(shown(true, &[]), [""; 0]);
    assert_eq!(shown(false, &many), many, "elsewhere a name is only a name");
}

/// The window's own words for it, typed here from the agreed list.
const MIC_MISSING: &str =
    "I can't find the microphone you chose. Check its cable to this PC, then try again.";

/// What `voxxad --device` says when it gives up, with `model` and a device this PC does not have,
/// so no microphone can open.
fn gives_up(model: &WhisperModel) -> String {
    if !cfg!(feature = "cli") {
        panic!("run: cargo test --features cli");
    }
    let name = model.filename().trim_start_matches("ggml-");
    let out = Command::new(env!("CARGO_BIN_EXE_voxxad"))
        .args(["--setlist", "tests/fixtures/made-up-set.json"])
        .args(["--device", "no such microphone", "--shadow"])
        // It ends before it learns; if it ever does not, this is not the church's memory.
        .args(["--framework", "nowhere"])
        .args(["--model", name.trim_end_matches(".bin")])
        .output()
        .unwrap();
    assert!(!out.status.success());
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// A model can take 24 s to load. Sound that came in meanwhile would leave the loop that
/// far behind for the whole run, so the microphone opens after the load.
#[test]
fn voxxad_loads_the_model_before_it_opens_the_microphone() {
    let engine = TranscriptionEngine::new();
    let here = |m: &WhisperModel| engine.is_model_downloaded(m);
    // A model that cannot load is what it gives up on, not the microphone it never came to.
    if let Some(m) = WhisperModel::ALL.iter().find(|&m| !here(m)) {
        let said = gives_up(m);
        assert!(said.contains("Please download it first"), "{said}");
    }
    // With the model in, the microphone is what is missing (skipped without Tiny: CI has none).
    if here(&WhisperModel::Tiny) {
        let said = gives_up(&WhisperModel::Tiny);
        assert!(said.contains(MIC_MISSING), "{said}");
    }
}

/// The microphone that the person chose is not plugged in: the start says so, and takes no other in
/// its place. The engine keeps the name, for when it is back.
#[test]
fn a_start_without_the_chosen_microphone_says_so_and_keeps_the_choice() {
    if cpal::default_host().input_devices().is_err() {
        eprintln!("skipped: this PC cannot list its microphones");
        return;
    }
    let mut engine = AudioEngine::new();
    engine.select_device(Some("no such microphone".into()));
    for _ in 0..2 {
        let said = engine.start().err().map(|e| e.to_string());
        assert_eq!(said.as_deref(), Some(MIC_MISSING));
    }
    let kept = engine.select_device(None);
    assert_eq!(kept.as_deref(), Some("no such microphone"));
}

/// 1 s of a 440 Hz sine at `rate`, as interleaved stereo, through the callback's own downmix.
fn sine_mono(rate: u32) -> Vec<f32> {
    let stereo: Vec<f32> = (0..rate)
        .flat_map(|i| {
            let v = (2.0 * std::f32::consts::PI * 440.0 * i as f32 / rate as f32).sin();
            [v, v]
        })
        .collect();
    downmix(&stereo, 2, |s| s).collect()
}

/// Frequency from zero crossings over 1 s.
fn frequency(samples: &[f32]) -> f32 {
    let crossings = samples
        .windows(2)
        .filter(|w| (w[0] < 0.0) != (w[1] < 0.0))
        .count();
    crossings as f32 / 2.0
}

/// `sound` through the resampler, handed over in pieces of the lengths `pieces`, over and over, as the callback does.
fn in_pieces(rate: u32, sound: &[f32], pieces: &[usize]) -> Vec<f32> {
    let (mut r, mut rest, mut out) = (Resampler::new(rate), sound, Vec::new());
    for &n in pieces.iter().cycle() {
        if rest.is_empty() {
            break;
        }
        let (piece, after) = rest.split_at(n.min(rest.len()));
        out.extend(r.process(piece.iter().copied()));
        rest = after;
    }
    out
}

/// 1 s of the sine at `rate`, in pieces of `chunk`.
fn resample(rate: u32, chunk: usize) -> Vec<f32> {
    in_pieces(rate, &sine_mono(rate), &[chunk])
}

#[test]
fn device_rates_resample_to_16k_and_keep_the_pitch() {
    let out = resample(48_000, 480);
    assert_eq!(out.len(), 16_000);
    assert!(
        (frequency(&out) - 440.0).abs() <= 8.8,
        "{}",
        frequency(&out)
    );

    let out = resample(44_100, 441);
    assert!((15_999..=16_001).contains(&out.len()), "{}", out.len());
    assert!(
        (frequency(&out) - 440.0).abs() <= 8.8,
        "{}",
        frequency(&out)
    );

    assert_eq!(resample(16_000, 160).len(), 16_000);
}

/// The rates to hold: nearly every microphone and desk has one of the first two.
const RATES: [u32; 3] = [48_000, 44_100, 96_000];

/// How much louder a tone of `hz` is after the resampler than before it, in dB.
fn change_db(rate: u32, hz: f32) -> f32 {
    let step = std::f64::consts::TAU * f64::from(hz) / f64::from(rate);
    let tone: Vec<f32> = (0..rate)
        .map(|i| 0.5 * (step * f64::from(i)).sin() as f32)
        .collect();
    let out = in_pieces(rate, &tone, &[rate as usize / 100]);
    // Without the first 10 ms: a tone starts with a click, and a click has every pitch in it.
    let power = |s: &[f32]| s.iter().map(|s| s * s).sum::<f32>() / s.len() as f32;
    10.0 * (power(&out[160..]) / power(&tone)).log10()
}

/// White hiss (xorshift, fixed seed): every pitch at once.
fn hiss(samples: u32) -> Vec<f32> {
    let mut x = 0x2545_f491_u32;
    (0..samples)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            x as f32 / u32::MAX as f32 - 0.5
        })
        .collect()
}

/// 16 kHz has no room over 8 kHz: a cymbal at 11 kHz would come out at 5, in the middle of the words.
#[test]
fn what_is_too_high_for_16k_does_not_come_out_as_something_lower() {
    let high = [
        9_500.0, 10_000.0, 11_000.0, 12_500.0, 14_000.0, 15_500.0, 17_000.0, 19_000.0, 21_000.0,
        22_000.0, 23_500.0, 31_000.0, 47_000.0,
    ];
    let mut heard = Vec::new();
    for rate in RATES {
        for hz in high.into_iter().filter(|hz| hz * 2.0 < rate as f32) {
            let db = change_db(rate, hz);
            println!("{rate} Hz, a tone at {hz}: {db:.1} dB");
            if db > -40.0 {
                heard.push((rate, hz, db));
            }
        }
    }
    assert!(heard.is_empty(), "less than 40 dB down: {heard:.1?}");
}

#[test]
fn a_voice_comes_out_as_loud_as_it_went_in() {
    for rate in RATES {
        for (hz, most) in [(1_000.0, 0.5), (5_000.0, 0.5), (6_500.0, 3.0)] {
            let db = change_db(rate, hz);
            println!("{rate} Hz, a tone at {hz}: {db:.2} dB");
            assert!(db.abs() <= most, "{rate} Hz, a tone at {hz}: {db:.2} dB");
        }
    }
}

#[test]
fn the_edges_of_the_callbacks_do_not_show() {
    // The other rates a device may have, too, and an odd one.
    for rate in RATES.into_iter().chain([11_025, 16_001, 22_050, 192_000]) {
        let sound = hiss(rate);
        let whole = in_pieces(rate, &sound, &[sound.len()]);
        let odd = in_pieces(rate, &sound, &[1, 7, 0, 441, 2, 1_023, 96, 5]);
        // The last sample may wait for more sound in the one and not in the other.
        assert!(whole.len().abs_diff(odd.len()) <= 1, "{rate} Hz");
        for (i, (a, b)) in whole.iter().zip(&odd).enumerate() {
            assert!((a - b).abs() < 1e-5, "{rate} Hz, sample {i}: {a} and {b}");
        }
    }
}

/// A second of nothing but `odd`, one sample of it, 100 ms in.
fn with_one(rate: u32, odd: f32) -> Vec<f32> {
    let mut sound = vec![0.0; rate as usize];
    sound[rate as usize / 10] = odd;
    in_pieces(rate, &sound, &[rate as usize / 100])
}

#[test]
fn a_click_comes_out_less_than_2_ms_later() {
    for rate in RATES {
        let out = with_one(rate, 1.0);
        let loudest = (0..out.len()).max_by(|&a, &b| out[a].abs().total_cmp(&out[b].abs()));
        let late = loudest.unwrap() as f32 / 16.0 - 100.0;
        println!("{rate} Hz: {late} ms late");
        assert!((0.0..2.0).contains(&late), "{rate} Hz: {late} ms late");
    }
}

#[test]
fn a_broken_sample_is_gone_after_2_ms() {
    for rate in RATES {
        let out = with_one(rate, f32::NAN);
        let broken = out.iter().filter(|s| !s.is_finite()).count();
        // 2 ms are 32 samples, and one more where it comes in.
        assert!((1..=33).contains(&broken), "{rate} Hz: {broken} samples");
        assert!(out[1_634..].iter().all(|&s| s == 0.0), "{rate} Hz");
    }
}

#[test]
fn a_constant_stays_what_it_is() {
    for rate in RATES {
        let out = in_pieces(rate, &vec![0.25; rate as usize], &[480]);
        // The first 2 ms rise from the nothing before them.
        let off = out[33..].iter().map(|s| (s - 0.25).abs());
        assert!(off.fold(0.0, f32::max) < 1e-5, "{rate} Hz");
    }
}

/// A device at 16 kHz or under has nothing that is too high, so nothing is taken from it.
#[test]
fn a_slow_device_is_not_filtered() {
    let sound = hiss(8_000);
    assert_eq!(in_pieces(16_000, &sound, &[160]), sound);
    // At 8 kHz every second sample is the device's own, and the one after it is halfway to the next.
    let out = in_pieces(8_000, &sound, &[80]);
    assert_eq!(out.len(), 15_998);
    for (two, near) in out.as_chunks::<2>().0.iter().zip(sound.windows(2)) {
        assert_eq!(*two, [near[0], (near[0] + near[1]) / 2.0]);
    }
}

#[test]
fn the_channels_are_averaged() {
    let sound = [0.5, 0.0, -1.0, -0.5, 0.25, 0.25];
    let mono = |chans| downmix(&sound, chans, |s| s).collect::<Vec<f32>>();
    assert_eq!(mono(1), sound);
    assert_eq!(mono(2), [0.25, -0.75, 0.25]);
}

#[test]
fn config_chooser_prefers_float_then_16_bit_and_never_needs_16k() {
    let def =
        |fmt| SupportedStreamConfig::new(2, SampleRate(48_000), SupportedBufferSize::Unknown, fmt);
    let range = |fmt| {
        Range::new(
            2,
            SampleRate(48_000),
            SampleRate(48_000),
            SupportedBufferSize::Unknown,
            fmt,
        )
    };
    // The Windows mix format: float at 48 kHz.
    let all = [
        range(SampleFormat::U8),
        range(SampleFormat::I16),
        range(SampleFormat::F32),
    ];
    assert_eq!(
        choose_config(&def(SampleFormat::F32), &all),
        Some((2, 48_000, SampleFormat::F32))
    );
    // A U8 default is never used; float wins over 16-bit.
    assert_eq!(
        choose_config(&def(SampleFormat::U8), &all),
        Some((2, 48_000, SampleFormat::F32))
    );
    assert_eq!(
        choose_config(&def(SampleFormat::U8), &all[..2]),
        Some((2, 48_000, SampleFormat::I16))
    );
    assert_eq!(choose_config(&def(SampleFormat::U8), &all[..1]), None);
}

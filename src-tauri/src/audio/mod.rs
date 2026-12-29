use anyhow::{Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, StreamConfig, SupportedStreamConfig, SupportedStreamConfigRange};
use std::sync::mpsc;

/// Audio sample rate for Whisper (16kHz mono).
pub const SAMPLE_RATE: u32 = 16000;

/// Why a start fails when the chosen input is not plugged in.
pub const MIC_MISSING: &str =
    "I can't find the microphone you chose. Check its cable to this PC, then try again.";

/// Wrapper to make cpal::Stream Send+Sync (it's only used from one thread at a time).
struct SendStream(#[allow(dead_code)] cpal::Stream);
unsafe impl Send for SendStream {}
unsafe impl Sync for SendStream {}

/// Manages audio capture from the system microphone.
#[derive(Default)]
pub struct AudioEngine {
    device_name: Option<String>,
    stream: Option<SendStream>,
}

impl AudioEngine {
    pub fn new() -> Self {
        Self::default()
    }

    /// List available audio input devices.
    pub fn list_devices() -> Result<Vec<String>> {
        let devices = cpal::default_host().input_devices();
        let devices = devices.context("Failed to enumerate input devices")?;
        let names = devices.filter_map(|d| d.name().ok()).collect();
        Ok(inputs(names, cfg!(target_os = "linux")))
    }

    /// Select an audio input device by name, plugged in or not; the one selected before comes back.
    pub fn select_device(&mut self, name: Option<String>) -> Option<String> {
        std::mem::replace(&mut self.device_name, name)
    }

    /// Start capturing audio. Returns a receiver of 16 kHz mono chunks.
    ///
    /// Whisper expects 16 kHz mono, but Windows shared-mode devices only
    /// capture at their mix rate (usually 44.1 or 48 kHz). So the device is
    /// opened at its default config and downmixed and resampled here. A selected device that is not
    /// there is an error, never a reason to listen to another one.
    pub fn start(&mut self) -> Result<mpsc::Receiver<Vec<f32>>> {
        let host = cpal::default_host();
        let device = match &self.device_name {
            Some(name) => host
                .input_devices()
                .context("Failed to enumerate input devices")?
                .find(|d| d.name().is_ok_and(|n| n == *name))
                .context(MIC_MISSING)?,
            None => host
                .default_input_device()
                .context("No default audio input device")?,
        };

        let default = device
            .default_input_config()
            .context("Failed to get the default input config")?;
        let supported: Vec<_> = device
            .supported_input_configs()
            .context("Failed to get supported configs")?
            .collect();
        let (channels, rate, sample_format) =
            choose_config(&default, &supported).ok_or_else(|| {
                anyhow::anyhow!(
                    "device {} offers no 32-bit float or 16-bit capture format",
                    device.name().unwrap_or_else(|_| "?".into())
                )
            })?;
        let config = StreamConfig {
            channels,
            sample_rate: cpal::SampleRate(rate),
            buffer_size: cpal::BufferSize::Default,
        };

        let (tx, rx) = mpsc::channel::<Vec<f32>>();
        let chans = channels as usize;
        let mut resampler = Resampler::new(rate);
        let on_error = |err| log::error!("Audio stream error: {}", err);
        let stream = match sample_format {
            SampleFormat::F32 => device.build_input_stream(
                &config,
                move |data: &[f32], _: &cpal::InputCallbackInfo| {
                    let _ = tx.send(resampler.process(downmix(data, chans, |s| s)));
                },
                on_error,
                None,
            )?,
            _ => device.build_input_stream(
                &config,
                move |data: &[i16], _: &cpal::InputCallbackInfo| {
                    let mono = downmix(data, chans, |s| s as f32 / i16::MAX as f32);
                    let _ = tx.send(resampler.process(mono));
                },
                on_error,
                None,
            )?,
        };

        stream.play().context("Failed to start audio stream")?;
        self.stream = Some(SendStream(stream));

        log::info!(
            "Audio capture started at {rate} Hz x{channels}, resampled to {SAMPLE_RATE} Hz mono"
        );
        Ok(rx)
    }

    /// Stop capturing audio.
    pub fn stop(&mut self) {
        self.stream = None;
        log::info!("Audio capture stopped");
    }
}

/// The inputs to choose from. Linux has a dozen technical names for one microphone. The one that follows
/// its sound settings, where the person has chosen already, stands alone if it is there.
pub fn inputs(names: Vec<String>, linux: bool) -> Vec<String> {
    let follows = ["pipewire", "pulse"].map(String::from);
    let one = follows.into_iter().find(|n| linux && names.contains(n));
    one.map_or(names, |n| vec![n])
}

/// The mean of each frame's channels. The sound callback runs this, so it fills no buffer.
pub fn downmix<S: Copy>(
    data: &[S],
    chans: usize,
    to_f32: fn(S) -> f32,
) -> impl ExactSizeIterator<Item = f32> + '_ {
    let frames = data.chunks_exact(chans);
    frames.map(move |frame| frame.iter().map(|&s| to_f32(s)).sum::<f32>() / chans as f32)
}

/// The capture format: the device default when it is 32-bit float or 16-bit,
/// else a float, then a 16-bit config near the default rate. Never U8 (the
/// callbacks handle only F32 and I16) and never a required 16 kHz.
pub fn choose_config(
    default: &SupportedStreamConfig,
    supported: &[SupportedStreamConfigRange],
) -> Option<(u16, u32, SampleFormat)> {
    let rate = default.sample_rate().0;
    if matches!(
        default.sample_format(),
        SampleFormat::F32 | SampleFormat::I16
    ) {
        return Some((default.channels(), rate, default.sample_format()));
    }
    let span = |c: &SupportedStreamConfigRange| (c.min_sample_rate().0, c.max_sample_rate().0);
    [SampleFormat::F32, SampleFormat::I16]
        .iter()
        .find_map(|&fmt| {
            supported
                .iter()
                .filter(|c| c.sample_format() == fmt)
                .min_by_key(|c| !(span(c).0..=span(c).1).contains(&rate))
                .map(|c| (c.channels(), rate.clamp(span(c).0, span(c).1), fmt))
        })
}

/// Resampler from the device rate to 16 kHz mono: a low-pass, then the straight line between two samples.
/// 16 kHz has no room over 8 kHz: without the low-pass a cymbal or an "s" from up there comes out
/// lower, in the middle of the voice. It keeps its position and the sound it still needs across
/// callbacks, so chunk edges do not jitter the pitch.
pub struct Resampler {
    /// Input samples per output sample.
    step: f64,
    /// The low-pass, its sum 1. Just the 1 for a device at 16 kHz or under: that has nothing to take out.
    taps: Vec<f32>,
    /// The input that a later output sample still needs, silence at the start.
    held: Vec<f32>,
    /// Next read position in `held`.
    pos: f64,
}

impl Resampler {
    pub fn new(from_rate: u32) -> Self {
        // A windowed sinc (Hamming) that reaches 1 ms to each side, so the sound comes 1 ms later. Half way down
        // at 7.5 kHz: level to 6.5 kHz, and over 50 dB down from 8.4 kHz on.
        let reach = i32::from(from_rate > SAMPLE_RATE) * (from_rate / 1000) as i32;
        let tap = |i: i32| {
            // Never 0, so that the middle one is no 0 / 0.
            let x = std::f64::consts::PI * (f64::from(i) + 1e-9);
            let window = 0.54 + 0.46 * (x / f64::from(reach.max(1))).cos();
            window * (x * 2.0 * 7_500.0 / f64::from(from_rate)).sin() / x
        };
        let sum: f64 = (-reach..=reach).map(tap).sum();
        Self {
            step: from_rate as f64 / SAMPLE_RATE as f64,
            taps: (-reach..=reach).map(|i| (tap(i) / sum) as f32).collect(),
            held: vec![0.0; 2 * reach as usize],
            pos: 0.0,
        }
    }

    pub fn process(&mut self, input: impl ExactSizeIterator<Item = f32>) -> Vec<f32> {
        if self.step == 1.0 {
            return input.collect();
        }
        let mut out = Vec::with_capacity((input.len() as f64 / self.step) as usize + 1);
        self.held.extend(input);
        while self.pos as usize + self.taps.len() < self.held.len() {
            let (near, frac) = (&self.held[self.pos as usize..], self.pos.fract() as f32);
            let line = near.windows(2).map(|s| s[0] * (1.0 - frac) + s[1] * frac);
            out.push(line.zip(&self.taps).map(|(s, tap)| s * tap).sum());
            self.pos += self.step;
        }
        // Never past the end: the low-pass is longer than a step.
        self.held.drain(..self.pos as usize);
        self.pos = self.pos.fract();
        out
    }
}

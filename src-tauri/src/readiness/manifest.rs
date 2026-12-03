//! The service manifest (ADR-034 § 5): what the last rehearsal ran, frozen, and diffed at the
//! check. Hashes and indices only, never titles or words. V12's `--learn` writes it at its stop;
//! until then `voxxad --check-ready --write-manifest` does.

use crate::{SmartConfig, Song};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

/// The whisper backend of this build. whisper.cpp runs on the CPU here; a GPU build names its own.
pub const BACKEND: &str = "cpu";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SongEntry {
    /// FNV-1a over the song's JSON (title, slides, sections): the same text is the same song.
    pub fp: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub practice_fp: Option<String>,
    /// `promoted` lets voxxa move the song; anything else (or none) is suggest-only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub version: String,
    pub model_sha256: String,
    pub backend: String,
    pub config_fnv1a: String,
    pub setlist_fnv1a: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub freeshow_version: Option<String>,
    pub songs: Vec<SongEntry>,
    /// The canary's expected actions as (song, slide) and its pass-time p95 in ms, when it ran.
    #[serde(default)]
    pub canary_actions: Vec<(usize, usize)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canary_pass_ms: Option<u32>,
    /// Seconds since the epoch at the write: the Practice row's age.
    pub written_at: u64,
}

/// The diff of a manifest against what runs now (ADR-034 § 5): `red` when the build, model,
/// backend or FreeShow version differs; per song 0 same and promoted, 1 differs, 2 same but not
/// promoted (both suggest-only).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Diff {
    pub red: bool,
    pub build: bool,
    pub model: bool,
    pub backend: bool,
    pub freeshow: bool,
    pub songs: Vec<u8>,
}

pub fn fnv1a(bytes: &[u8]) -> String {
    let hash = (bytes.iter()).fold(0xcbf2_9ce4_8422_2325_u64, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

pub fn fnv1a_json<T: Serialize>(value: &T) -> String {
    fnv1a(&serde_json::to_vec(value).unwrap_or_default())
}

/// The setlist fingerprint as `voxxad`'s start line carries it (FNV-1a over the songs' JSON).
pub fn setlist_fnv1a(songs: &[Song]) -> String {
    fnv1a_json(&songs)
}

pub fn sha256_file(path: &Path) -> std::io::Result<String> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    std::io::copy(&mut file, &mut hasher)?;
    Ok(format!("{:x}", hasher.finalize()))
}

impl Manifest {
    /// What runs now. A song that `old` knows (same `fp`) keeps its practice fields.
    pub fn now(
        version: &str,
        model_sha256: String,
        config: &SmartConfig,
        songs: &[Song],
        freeshow_version: Option<String>,
        old: Option<&Manifest>,
        written_at: u64,
    ) -> Manifest {
        let entries = songs.iter().map(|song| {
            let fp = fnv1a_json(song);
            let known = old.and_then(|m| m.songs.iter().find(|e| e.fp == fp));
            SongEntry {
                fp,
                practice_fp: known.and_then(|e| e.practice_fp.clone()),
                status: known.and_then(|e| e.status.clone()),
            }
        });
        Manifest {
            version: version.to_string(),
            model_sha256,
            backend: BACKEND.to_string(),
            config_fnv1a: fnv1a_json(config),
            setlist_fnv1a: setlist_fnv1a(songs),
            freeshow_version,
            songs: entries.collect(),
            canary_actions: old.map(|m| m.canary_actions.clone()).unwrap_or_default(),
            canary_pass_ms: old.and_then(|m| m.canary_pass_ms),
            written_at,
        }
    }

    pub fn read(path: &Path) -> Result<Manifest, String> {
        let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn write(&self, path: &Path) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, text + "\n").map_err(|e| format!("{}: {e}", path.display()))
    }

    /// `self` is the frozen manifest; `now` is what runs today.
    pub fn diff(&self, now: &Manifest) -> Diff {
        let songs = (now.songs.iter())
            .map(|song| match self.songs.iter().find(|e| e.fp == song.fp) {
                Some(e) if e.status.as_deref() == Some("promoted") => 0,
                Some(_) => 2,
                None => 1,
            })
            .collect();
        let (build, model) = (
            self.version != now.version,
            self.model_sha256 != now.model_sha256,
        );
        let backend = self.backend != now.backend;
        let freeshow = self.freeshow_version != now.freeshow_version;
        Diff {
            red: build || model || backend || freeshow,
            build,
            model,
            backend,
            freeshow,
            songs,
        }
    }

    /// How many of `diff`'s songs voxxa moves (0) and how many it only suggests on.
    pub fn today(diff: &Diff) -> (usize, usize) {
        let moves = diff.songs.iter().filter(|&&s| s == 0).count();
        (moves, diff.songs.len() - moves)
    }
}

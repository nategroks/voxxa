//! The `get_show` parser: FreeShow's
//! reply becomes ids, indices, groups and text in the order `index_select_slide`
//! counts them, and the reply is dropped. The order is `ref()`'s flattening of the
//! active layout (`shows.ts:393-459`, tag `v1.6.7`): each layout entry whose slide
//! exists is one parent, then each of its `children` in order; a null entry and a
//! missing slide are skipped (`:402`, `:403-412`, `:435-447`) and nothing else is,
//! a disabled entry included (it keeps its index and is flagged here). Text is the
//! first text item's lines, each line its `text[].value` joined, lines joined with
//! `\n` (`types/Show.ts:104-112`, `:292-300`).

use serde_json::Value;
use sha2::{Digest, Sha256};

/// One slide as FreeShow counts it: `app_index` is its position in the flattened
/// active layout, the index voxxa sends plus one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShowSlide {
    pub app_index: u32,
    /// The parent's `group` label; a child inherits it.
    pub group: Option<String>,
    pub text: String,
    /// The layout entry is disabled in FreeShow; it still holds its index.
    pub disabled: bool,
}

/// A show's slides as voxxa follows them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShowSlides {
    pub show_id: String,
    pub layout_id: String,
    pub slides: Vec<ShowSlide>,
    /// SHA-256 (hex) over `app_index`, group, text and the mark of an off slide, in order.
    pub fingerprint: String,
    /// The stamp of a show whose slides a formatter laid out for voxxa (`meta.voxxaFormat.hash` with `v == 1`). voxxa only reads it.
    pub formatted: Option<String>,
}

impl ShowSlides {
    /// A show with no slide, or with nothing written on any, has no words to follow.
    pub fn has_words(&self) -> bool {
        self.slides.iter().any(|s| !s.text.trim().is_empty())
    }
}

/// The reply of `get_show {id}` (`apiGet.ts:16-19`) as [`ShowSlides`]. An `Err`
/// names the missing key, never a word of the body.
pub fn show_slides(show_id: &str, reply: &Value) -> Result<ShowSlides, String> {
    let show = &reply["data"];
    let layout_id = (show["settings"]["activeLayout"].as_str()).ok_or("no active layout")?;
    let entries = (show["layouts"][layout_id]["slides"].as_array()).ok_or("no layout slides")?;
    let by_id = &show["slides"];
    let mut slides: Vec<ShowSlide> = Vec::new();
    let mut push = |group: &Option<String>, slide: &Value, disabled: bool| {
        slides.push(ShowSlide {
            app_index: slides.len() as u32,
            group: group.clone(),
            text: text_of(slide),
            disabled,
        });
    };
    for entry in entries {
        let Some(id) = entry["id"].as_str() else {
            continue;
        };
        let parent = &by_id[id];
        if parent.is_null() {
            continue;
        }
        let group = parent["group"].as_str().map(str::to_string);
        push(&group, parent, entry["disabled"].as_bool().unwrap_or(false));
        // A child stored as an array is flattened as `ref()` does (`shows.ts:416-424`).
        let children =
            (parent["children"].as_array().into_iter().flatten()).flat_map(|c| match c {
                Value::Array(a) => a.iter().filter_map(Value::as_str).collect(),
                c => c.as_str().into_iter().collect::<Vec<_>>(),
            });
        for child_id in children {
            let child = &by_id[child_id];
            if child.is_null() {
                continue;
            }
            let disabled = entry["children"][child_id]["disabled"].as_bool();
            push(&group, child, disabled.unwrap_or(false));
        }
    }
    let stamp = &show["meta"]["voxxaFormat"];
    let formatted = (stamp["v"] == 1)
        .then(|| stamp["hash"].as_str().map(str::to_string))
        .flatten();
    Ok(ShowSlides {
        show_id: show_id.to_string(),
        layout_id: layout_id.to_string(),
        fingerprint: fingerprint(&slides),
        slides,
        formatted,
    })
}

/// The first text item's lines joined with `\n`; empty with no text item.
fn text_of(slide: &Value) -> String {
    let items = slide["items"].as_array().into_iter().flatten();
    let Some(lines) = items.filter_map(|i| i["lines"].as_array()).next() else {
        return String::new();
    };
    let line = |l: &Value| -> String {
        (l["text"].as_array().into_iter().flatten())
            .filter_map(|t| t["value"].as_str())
            .collect()
    };
    lines.iter().map(line).collect::<Vec<_>>().join("\n")
}

/// SHA-256 over `app_index \x1f group \x1f text \x1e` per slide, in order; `\x1d` before the `\x1e` of
/// one that is off, so that a show without one keeps the number it had before the mark counted.
pub fn fingerprint(slides: &[ShowSlide]) -> String {
    let mut h = Sha256::new();
    for s in slides {
        h.update(s.app_index.to_string());
        h.update([0x1f]);
        h.update(s.group.as_deref().unwrap_or(""));
        h.update([0x1f]);
        h.update(&s.text);
        h.update(&[0x1d, 0x1e][usize::from(!s.disabled)..]);
    }
    format!("{:x}", h.finalize())
}

/// How many lines a slide's text has; 0 for an empty slide.
pub fn line_count(text: &str) -> usize {
    if text.is_empty() {
        0
    } else {
        text.lines().count()
    }
}

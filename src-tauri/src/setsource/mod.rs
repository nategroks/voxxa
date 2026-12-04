//! The set source (ADR-038; its own row, ADR-028 amendment 5): FreeShow holds the
//! slides and voxxa's set is derived from them. The `get_show` parser (`parse`)
//! turns a show into ids, indices, groups and text; the rest of this module lands
//! with the re-slice, the set file and the readiness check.

pub mod parse;

pub use parse::{ShowSlide, ShowSlides};

//! Conversion between Python's patch data and Kit's retained diff state.
use crate::kit::Props;
use gpui_kit::{
    component::diff::{DiffFile, DiffLineRange, DiffMode, DiffSide},
    *,
};
use serde_json::{Value, json};

pub(crate) fn patch(text: &str) -> Result<Vec<DiffFile>, String> {
    if text.trim().is_empty() {
        Ok(Vec::new())
    } else {
        DiffFile::parse(text).map_err(|error| format!("invalid unified diff: {error}"))
    }
}

pub(crate) fn files(p: &Props) -> Vec<DiffFile> {
    if let Some(source) = p.0["source"].as_str() {
        vec![DiffFile::unchanged(p.s("path"), source)]
    } else {
        patch(p.s("patch").as_str()).expect("validated unified diff")
    }
}

pub(crate) fn mode(p: &Props) -> DiffMode {
    if p.s("mode").as_str() == "split" {
        DiffMode::Split
    } else {
        DiffMode::Unified
    }
}

pub(crate) fn context_lines(p: &Props) -> Option<usize> {
    p.0["context_lines"].as_u64().map(|value| value as usize)
}

pub(crate) fn selection(range: &DiffLineRange) -> Value {
    fn side(value: DiffSide) -> &'static str {
        match value {
            DiffSide::Original => "old",
            DiffSide::Modified => "new",
        }
    }

    json!({
        "path": range.path(),
        "side": side(range.side()),
        "start": range.start(),
        "end_side": side(range.end_side()),
        "end": range.end(),
    })
}

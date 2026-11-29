//! Application-wide direction backed by GPUI Kit's native layout policy.
use gpui_kit::{App, base::LayoutDirection};

#[derive(Clone, Copy)]
pub(crate) enum Direction {
    Auto,
    Explicit(LayoutDirection),
}

impl Direction {
    pub(crate) fn parse(value: &str) -> Result<Self, &'static str> {
        match value {
            "auto" => Ok(Self::Auto),
            "ltr" => Ok(Self::Explicit(LayoutDirection::Ltr)),
            "rtl" => Ok(Self::Explicit(LayoutDirection::Rtl)),
            _ => Err("direction requires auto, ltr or rtl"),
        }
    }

    pub(crate) fn apply(self, cx: &mut App) {
        match self {
            Self::Auto => LayoutDirection::system(),
            Self::Explicit(direction) => direction,
        }
        .set_global(cx);
    }
}

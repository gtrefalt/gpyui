//! Native grid state and keyed composition.
use crate::{kit::Props, view::NativeView};
use gpui_kit::{
    component::{ActiveTheme, grid_layout::*},
    prelude::FluentBuilder,
    *,
};
use serde_json::Value;
use std::collections::HashSet;

pub(crate) fn key(value: &str) -> bool {
    !value.trim().is_empty() && value.chars().count() <= 128
}

pub(crate) fn areas(value: &Value) -> Option<Vec<GridArea>> {
    let raw = value.as_array()?;
    if raw.len() > 256 {
        return None;
    }
    let areas: Vec<GridArea> = serde_json::from_value(value.clone()).ok()?;
    let mut keys = HashSet::new();
    areas
        .iter()
        .all(|a| {
            key(&a.id)
                && keys.insert(a.id.clone())
                && a.col < 64
                && a.row < 4096
                && (1..=64).contains(&a.col_span)
                && (1..=4096).contains(&a.row_span)
                && (1..=a.col_span).contains(&a.min_col_span)
                && (1..=a.row_span).contains(&a.min_row_span)
                && a.max_col_span
                    .is_none_or(|v| (a.col_span..=1_000_000).contains(&v))
                && a.max_row_span
                    .is_none_or(|v| (a.row_span..=1_000_000).contains(&v))
        })
        .then_some(areas)
}

pub(crate) fn state(p: &Props, cx: &mut Context<GridLayoutState>) -> GridLayoutState {
    GridLayoutState::new(cx)
        .cols(p.ix("columns"))
        .compaction(match p.s("compaction").as_str() {
            "horizontal" => Some(Axis::Horizontal),
            "vertical" => Some(Axis::Vertical),
            _ => None,
        })
        .prevent_collision(p.b("prevent_collision"))
        .draggable(p.b("draggable"))
        .resizable(p.b("resizable"))
        .default_areas(areas(&p.0["value"]).expect("validated grid areas"))
}

pub(crate) fn item(
    state: &Entity<GridLayoutState>,
    key: SharedString,
    title: SharedString,
    content: AnyElement,
    cx: &App,
) -> GridItem {
    let has_title = !title.is_empty();
    let mut body = div().min_h_0().flex_1().w_full().child(content);
    if has_title {
        // The outer Kit item takes focus on mouse-down. The header may select
        // the panel, while the content must keep focus on the clicked editor.
        body = body.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
    }
    let movable =
        state.read(cx).is_draggable() && state.read(cx).area(&key).is_some_and(|area| !area.locked);
    GridItem::new(key.clone())
        .rounded(cx.theme().radius)
        .flex()
        .flex_col()
        .overflow_hidden()
        .drag_handle_only(has_title)
        .when(has_title, |item| {
            item.accessibility_label(title.clone()).child(
                grid_drag_handle(state, key)
                    .px_2()
                    .py_1()
                    .bg(cx.theme().muted)
                    .when(movable, |handle| handle.cursor_move())
                    .child(title),
            )
        })
        .child(body)
}

pub(crate) fn render(
    id: u64,
    state: &Entity<GridLayoutState>,
    row_height: f32,
    items: impl IntoIterator<Item = GridItem>,
    cx: &Context<NativeView>,
) -> AnyElement {
    grid_layout(("grid-layout", id), state, cx)
        .row_height(rems(row_height))
        .w_full()
        .items(items)
        .into_any_element()
}

//! Native Kit components. No Python callback is retained by this module.
use crate::{commands::parse_keystroke, view::NativeView};
use gpui_kit::{
    base::{LayoutDirection, LogicalStyledExt},
    component::{self as c, ActiveTheme, Disableable, Sizable},
    prelude::FluentBuilder,
    *,
};
use serde_json::{Map, Value, json};

pub(crate) fn fields(kind: &str) -> Option<&'static [&'static str]> {
    Some(match kind {
        "row" | "container" | "scroll" | "toolbar" | "status_bar" | "spinner" | "skeleton"
        | "bubble" => &[],
        "group_box" => &["title"],
        "form" => &["label_layout", "columns", "label_width", "size", "error"],
        "field" => &["label", "name", "help", "required", "error", "col_span"],
        "resizable" => &["vertical"],
        "grid_item" => &["key", "title"],
        "grid_layout" => &[
            "value",
            "columns",
            "row_height",
            "draggable",
            "resizable",
            "prevent_collision",
            "compaction",
        ],
        "diff" => &[
            "patch",
            "source",
            "path",
            "mode",
            "context_lines",
            "split_ratio",
            "line_numbers",
            "header_visible",
            "soft_wrap",
        ],
        "tree" => &["items", "value"],
        "markdown" | "html" => &["text"],
        "dialog" | "sheet" => &["title", "value"],
        "calendar" | "date_picker" | "time_field" | "color_picker" | "carousel" => &["value"],
        "checkbox" | "switch" | "radio" | "toggle" => &["text", "value", "disabled"],
        "radio_group" | "tabs" | "sidebar" | "breadcrumb" | "accordion" | "stepper" | "list" => {
            &["items", "value", "disabled"]
        }
        "rating" => &["value", "disabled"],
        "slider" => &["value", "minimum", "maximum", "step", "disabled"],
        "select" | "combobox" | "multi_select" => &["items", "value", "placeholder", "disabled"],
        "textarea" | "editor" => &["value", "placeholder", "disabled", "read_only"],
        "number_input" => &[
            "value",
            "placeholder",
            "disabled",
            "minimum",
            "maximum",
            "step",
        ],
        "command_palette" => &[
            "value",
            "items",
            "placeholder",
            "searchable",
            "filterable",
            "loading",
        ],
        "otp_input" => &["value", "length", "disabled"],
        "progress" | "progress_circle" => &["value", "loading"],
        "tag" => &["text", "variant"],
        "badge" => &["count", "text"],
        "avatar" | "icon" => &["name"],
        "image" => &[
            "source",
            "fit",
            "grayscale",
            "aspect_ratio",
            "loading_text",
            "error_text",
            "_revision",
        ],
        "separator" => &["text", "vertical"],
        "link" => &["text", "href", "disabled"],
        "pagination" => &["value", "pages"],
        "description_list" => &["items"],
        "empty" => &["title", "description"],
        "alert" => &["text", "title", "variant"],
        "shimmer" | "clipboard" | "tooltip" | "popover" | "hover_card" => &["text"],
        "kbd" => &["key"],
        "collapsible" => &["text", "value"],
        "table" => &[
            "columns",
            "rows",
            "value",
            "column_width",
            "row_keys",
            "column_widths",
            "sort_types",
            "sortable",
            "sort_column",
            "sort_descending",
            "filter",
        ],
        "line_chart" | "area_chart" | "bar_chart" | "pie_chart" | "candlestick_chart" => &["data"],
        "message" => &["text", "author"],
        "marker" => &["text", "loading"],
        "attachment" => &["title", "description"],
        _ => return None,
    })
}

fn finite(value: &Value) -> bool {
    value
        .as_f64()
        .is_some_and(|n| n.is_finite() && n.abs() <= 1e9)
}
fn strings(value: &Value) -> bool {
    value
        .as_array()
        .is_some_and(|a| a.len() <= 10_000 && a.iter().all(Value::is_string))
}
fn integer(value: &Value) -> bool {
    value.as_u64().is_some_and(|v| v <= 1_000_000)
}

fn valid_field(kind: &str, property: &str, value: &Value) -> bool {
    match property {
        "key" if kind == "grid_item" => value.as_str().is_some_and(crate::grid_layout::key),
        "value" if kind == "grid_layout" => crate::grid_layout::areas(value).is_some(),
        "columns" if kind == "grid_layout" => value.as_u64().is_some_and(|v| (1..=64).contains(&v)),
        "row_height" => value.as_f64().is_some_and(|v| (0.5..=64.).contains(&v)),
        "compaction" => matches!(value.as_str(), Some("none" | "vertical" | "horizontal")),
        "draggable" | "resizable" | "prevent_collision" | "line_numbers" | "header_visible"
        | "soft_wrap" => value.is_boolean(),
        "patch" => value.as_str().is_some_and(|v| v.len() <= 2_000_000),
        "source" if kind == "diff" => {
            value.is_null() || value.as_str().is_some_and(|v| v.len() <= 2_000_000)
        }
        "path" => value.as_str().is_some_and(|v| !v.trim().is_empty()),
        "mode" => matches!(value.as_str(), Some("unified" | "split")),
        "context_lines" => value.is_null() || integer(value),
        "split_ratio" => value.as_f64().is_some_and(|v| (0.1..=0.9).contains(&v)),
        "text" | "title" | "description" | "author" | "placeholder" | "href" | "label" | "help"
        | "error" | "loading_text" | "error_text" | "filter" => value.is_string(),
        "source" => crate::images::valid_source(value),
        "fit" => value
            .as_str()
            .is_some_and(|v| matches!(v, "contain" | "cover" | "fill" | "scale_down" | "none")),
        "aspect_ratio" => finite(value) && value.as_f64().unwrap() >= 0.,
        "_revision" => integer(value),
        "name" if kind == "field" => value.as_str().is_some_and(|name| {
            name.is_empty() || (!name.trim().is_empty() && name.chars().count() <= 128)
        }),
        "columns" | "col_span" if kind == "form" || kind == "field" => {
            value.as_u64().is_some_and(|v| (1..=12).contains(&v))
        }
        "label_layout" => value
            .as_str()
            .is_some_and(|v| matches!(v, "vertical" | "horizontal")),
        "label_width" => value
            .as_f64()
            .is_some_and(|v| v.is_finite() && (0. ..=1e9).contains(&v)),
        "size" => value
            .as_str()
            .is_some_and(|v| matches!(v, "small" | "medium" | "large")),
        "key" => value.as_str().is_some_and(|s| parse_keystroke(s).is_ok()),
        "name" => value.as_str().is_some_and(|s| {
            kind != "icon"
                || (!s.is_empty()
                    && s.bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'))
        }),
        "disabled" | "loading" | "vertical" | "required" | "grayscale" | "read_only"
        | "searchable" | "filterable" | "sortable" | "sort_descending" => value.is_boolean(),
        "minimum" | "maximum" if kind == "number_input" => value.is_null() || finite(value),
        "minimum" | "maximum" | "step" => finite(value),
        "sort_column" => value
            .as_i64()
            .is_some_and(|v| (-1..=1_000_000).contains(&v)),
        "column_widths" => value.as_array().is_some_and(|a| {
            a.len() <= 10_000 && a.iter().all(|v| finite(v) && v.as_f64().unwrap() >= 24.)
        }),
        "row_keys" | "sort_types" => strings(value),
        "column_width" => finite(value) && value.as_f64().unwrap() >= 24.,
        "count" | "pages" | "length" => integer(value),
        "variant" => value.as_str().is_some_and(|s| {
            matches!(
                s,
                "primary" | "secondary" | "success" | "warning" | "danger" | "info"
            )
        }),
        "columns" => strings(value),
        "items" if matches!(kind, "accordion" | "description_list") => {
            value.as_array().is_some_and(|a| {
                a.len() <= 10_000
                    && a.iter()
                        .all(|r| strings(r) && r.as_array().unwrap().len() == 2)
            })
        }
        "items" if kind == "command_palette" => value.as_array().is_some_and(|a| {
            a.len() <= 1024 && a.iter().all(|v| v.as_u64().is_some_and(|id| id > 0))
        }),
        "items" if kind == "tree" => valid_tree(value),
        "items" => strings(value),
        "rows" => value
            .as_array()
            .is_some_and(|a| a.len() <= 10_000 && a.iter().all(strings)),
        "data" => value.as_array().is_some_and(|a| {
            a.len() <= 10_000
                && a.iter().all(|r| {
                    r.as_array().is_some_and(|r| {
                        r.len() == if kind == "candlestick_chart" { 5 } else { 2 }
                            && r[0].is_string()
                            && r[1..].iter().all(finite)
                            && (kind != "pie_chart" || r[1].as_f64().unwrap() >= 0.)
                            && (kind != "candlestick_chart" || {
                                let n = |i: usize| r[i].as_f64().unwrap();
                                n(3) <= n(1).min(n(4)) && n(1).max(n(4)) <= n(2)
                            })
                    })
                })
        }),
        "value" => match kind {
            "checkbox" | "switch" | "radio" | "toggle" | "collapsible" | "dialog" | "sheet" => {
                value.is_boolean()
            }
            "calendar" | "date_picker" => value.as_str().is_some_and(|s| {
                s.is_empty() || jiff::civil::Date::strptime("%Y-%m-%d", s).is_ok()
            }),
            "time_field" => value
                .as_str()
                .is_some_and(|s| jiff::civil::Time::strptime("%H:%M:%S", s).is_ok()),
            "color_picker" => value.as_str().is_some_and(|s| {
                matches!(s.len(), 7 | 9)
                    && s.starts_with('#')
                    && s[1..].bytes().all(|b| b.is_ascii_hexdigit())
            }),
            "multi_select" => strings(value),
            "command_palette" | "select" | "combobox" | "textarea" | "number_input"
            | "otp_input" | "editor" | "tree" => value.is_string(),
            "slider" => finite(value),
            "progress" | "progress_circle" => {
                finite(value) && (0. ..=100.).contains(&value.as_f64().unwrap())
            }
            "rating" => value.as_u64().is_some_and(|v| v <= 5),
            _ => integer(value),
        },
        _ => false,
    }
}

pub(crate) fn validate_property(
    kind: &str,
    initial: &Map<String, Value>,
    property: &str,
    value: &Value,
) -> bool {
    if (kind == "slider" && matches!(property, "minimum" | "maximum" | "step"))
        || (kind == "table"
            && matches!(
                property,
                "columns" | "column_width" | "column_widths" | "sort_types" | "sortable"
            ))
        || (matches!(kind, "dialog" | "sheet") && property == "title")
        || (kind == "otp_input" && property == "length")
        || (kind == "tree" && property == "items")
        || (kind == "resizable" && property == "vertical")
        || (kind == "field" && property == "name")
        || (kind == "grid_item" && property == "key")
        || (kind == "grid_layout" && matches!(property, "columns" | "compaction"))
        || (kind == "diff" && matches!(property, "source" | "path"))
    {
        return false;
    }
    if !(fields(kind).is_some_and(|fields| fields.contains(&property))
        && valid_field(kind, property, value))
    {
        return false;
    }
    let _ = initial;
    kind != "diff" || property != "patch" || crate::diff::patch(value.as_str().unwrap()).is_ok()
}

pub(crate) fn validate(kind: &str, props: &Map<String, Value>) -> Result<(), String> {
    let fields = fields(kind).ok_or_else(|| format!("unsupported Kit component: {kind}"))?;
    if props.len() != fields.len()
        || fields
            .iter()
            .any(|f| !props.get(*f).is_some_and(|v| valid_field(kind, f, v)))
    {
        return Err(format!("invalid properties for Kit {kind}"));
    }
    let p = Props(props);
    if kind == "grid_layout"
        && crate::grid_layout::areas(&props["value"])
            .unwrap()
            .iter()
            .any(|area| {
                area.col + area.col_span > p.ix("columns") || area.row + area.row_span > 4096
            })
    {
        return Err("grid area extends beyond the grid".into());
    }
    if kind == "diff" && !props["source"].is_null() && !p.s("patch").is_empty() {
        return Err("Diff accepts a patch or source text".into());
    }
    if kind == "tree" && !p.s("value").is_empty() && !tree_has(&props["items"], &p.s("value")) {
        return Err("tree value must be an item ID".into());
    }
    if kind == "slider"
        && !(p.n("minimum") < p.n("maximum")
            && p.n("step") > 0.
            && (p.n("minimum")..=p.n("maximum")).contains(&p.n("value")))
    {
        return Err("invalid slider range/value".into());
    }
    if matches!(kind, "select" | "combobox" | "multi_select") {
        let items = props["items"].as_array().unwrap();
        let mut seen = std::collections::HashSet::new();
        if items
            .iter()
            .any(|v| v == "" || !seen.insert(v.as_str().unwrap()))
        {
            return Err("select items must be unique and nonempty".into());
        }
        let values = if kind == "multi_select" {
            props["value"].as_array().unwrap().clone()
        } else if props["value"] == "" {
            vec![]
        } else {
            vec![props["value"].clone()]
        };
        let mut selected = std::collections::HashSet::new();
        if values
            .iter()
            .any(|v| !items.contains(v) || !selected.insert(v.as_str().unwrap()))
        {
            return Err("selected values must be unique items".into());
        }
    }
    if kind == "number_input"
        && (p.n("step") <= 0.
            || (props["minimum"]
                .as_f64()
                .zip(props["maximum"].as_f64())
                .is_some_and(|(min, max)| min > max)))
    {
        return Err("invalid numeric bounds/step".into());
    }
    if kind == "otp_input"
        && (!(1..=32).contains(&p.ix("length"))
            || p.s("value").len() > p.ix("length")
            || !p.s("value").bytes().all(|b| b.is_ascii_digit()))
    {
        return Err("invalid OTP length/value".into());
    }
    if kind == "table" {
        let columns = p.strings("columns").len();
        let rows = p.rows("rows");
        let keys = p.strings("row_keys");
        let unique: std::collections::HashSet<_> = keys.iter().collect();
        if rows.iter().any(|r| r.len() != columns)
            || keys.len() != rows.len()
            || unique.len() != keys.len()
            || keys.iter().any(|key| key.is_empty())
            || props["column_widths"].as_array().unwrap().len() != columns
            || p.strings("sort_types").len() != columns
            || p.strings("sort_types")
                .iter()
                .any(|s| !matches!(s.as_str(), "text" | "number"))
            || props["sort_column"].as_i64().unwrap() >= columns as i64
            || (!rows.is_empty() && p.ix("value") >= rows.len())
        {
            return Err("invalid table columns, rows, keys or selection".into());
        }
    }
    if kind == "pagination" && (p.ix("pages") == 0 || p.ix("value") >= p.ix("pages")) {
        return Err("invalid page index".into());
    }
    Ok(())
}

pub(crate) fn validate_style(style: &Map<String, Value>) -> Result<(), String> {
    for (key, value) in style {
        let valid = match key.as_str() {
            "width" | "height" | "min_width" | "min_height" | "padding" | "gap" | "radius"
            | "font_size" | "flex" => finite(value) && value.as_f64().unwrap() >= 0.,
            "full_width" | "full_height" | "border" | "bold" => value.is_boolean(),
            "background" | "color" => value.as_str().is_some_and(|s| {
                matches!(
                    s,
                    "background"
                        | "foreground"
                        | "muted"
                        | "muted_foreground"
                        | "primary"
                        | "primary_foreground"
                        | "secondary"
                        | "secondary_foreground"
                        | "border"
                        | "accent"
                        | "accent_foreground"
                        | "danger"
                        | "success"
                        | "warning"
                        | "info"
                        | "transparent"
                        | "popover"
                        | "sidebar"
                )
            }),
            "align" => value
                .as_str()
                .is_some_and(|s| matches!(s, "start" | "center" | "end" | "stretch")),
            "justify" => value
                .as_str()
                .is_some_and(|s| matches!(s, "start" | "center" | "end" | "between")),
            _ => false,
        };
        if !valid {
            return Err(format!("invalid style {key}"));
        }
    }
    Ok(())
}

pub(crate) struct Props<'a>(pub(crate) &'a Map<String, Value>);
impl Props<'_> {
    pub(crate) fn s(&self, key: &str) -> SharedString {
        self.0[key].as_str().unwrap().to_owned().into()
    }
    pub(crate) fn b(&self, key: &str) -> bool {
        self.0[key].as_bool().unwrap()
    }
    pub(crate) fn n(&self, key: &str) -> f32 {
        self.0[key].as_f64().unwrap() as f32
    }
    pub(crate) fn ix(&self, key: &str) -> usize {
        self.0[key].as_u64().unwrap() as usize
    }
    pub(crate) fn strings(&self, key: &str) -> Vec<SharedString> {
        self.0[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_owned().into())
            .collect()
    }
    pub(crate) fn rows(&self, key: &str) -> Vec<Vec<SharedString>> {
        self.0[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                r.as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_str().unwrap().to_owned().into())
                    .collect()
            })
            .collect()
    }
    fn points(&self) -> Vec<(SharedString, Vec<f64>)> {
        self.0["data"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                let r = r.as_array().unwrap();
                (
                    r[0].as_str().unwrap().to_owned().into(),
                    r[1..].iter().map(|v| v.as_f64().unwrap()).collect(),
                )
            })
            .collect()
    }
}

pub(crate) enum NativeState {
    None,
    Palette(Entity<c::command::CommandState>),
    Image(Entity<crate::images::NativeImage>),
    Slider(Entity<c::slider::SliderState>),
    Select(Entity<c::select::SelectState<Vec<SharedString>>>),
    Table(Entity<c::table::TableState<TableData>>),
    Combobox(Entity<c::combobox::ComboboxState<Vec<SharedString>>>),
    Textarea(Entity<c::input::TextareaState>),
    Number(Entity<c::input::InputState>),
    Otp(Entity<c::input::OtpState>),
    Calendar(Entity<c::calendar::CalendarState>),
    DatePicker(Entity<c::date_picker::DatePickerState>),
    Time(Entity<c::time_field::TimeFieldState>),
    Color(Entity<c::color_picker::ColorPickerState>),
    Carousel(Entity<c::carousel::CarouselState>),
    Editor(Entity<c::input::EditorState>),
    Tree(Entity<c::tree::TreeState>),
    Resizable(Entity<c::ResizableState>),
    GridLayout(Entity<c::grid_layout::GridLayoutState>),
    Diff(Entity<c::diff::DiffState>),
}

pub(crate) struct NativeKit {
    pub(crate) kind: String,
    pub(crate) props: Map<String, Value>,
    pub(crate) children: Vec<u64>,
    pub(crate) state: NativeState,
}

pub(crate) struct TableData {
    pub(crate) columns: Vec<SharedString>,
    pub(crate) rows: Vec<Vec<SharedString>>,
    pub(crate) order: Vec<usize>,
    widths: Vec<f32>,
    sort_types: Vec<SharedString>,
    sort_column: i64,
    descending: bool,
    sortable: bool,
    id: u64,
    view: WeakEntity<NativeView>,
}

impl TableData {
    pub(crate) fn select_row(
        state: &mut c::table::TableState<Self>,
        row: usize,
        cx: &mut Context<c::table::TableState<Self>>,
    ) {
        // Kit 0.11 decouples programmatic selection from scrolling.
        let scroll = match state.selected_row() {
            Some(previous) if row <= previous => ScrollStrategy::Top,
            _ => ScrollStrategy::Bottom,
        };
        state.set_selected_row(row, cx);
        state.vertical_scroll_handle.scroll_to_item(row, scroll);
    }

    pub(crate) fn new(props: &Map<String, Value>, id: u64, view: WeakEntity<NativeView>) -> Self {
        let mut data = Self {
            columns: vec![],
            rows: vec![],
            order: vec![],
            widths: vec![],
            sort_types: vec![],
            sort_column: -1,
            descending: false,
            sortable: false,
            id,
            view,
        };
        data.configure(props);
        data
    }
    fn configure(&mut self, props: &Map<String, Value>) {
        let p = Props(props);
        self.columns = p.strings("columns");
        self.rows = p.rows("rows");
        self.widths = props["column_widths"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap() as f32)
            .collect();
        self.sort_types = p.strings("sort_types");
        self.sort_column = props["sort_column"].as_i64().unwrap();
        self.descending = p.b("sort_descending");
        self.sortable = p.b("sortable");
        let filter = p.s("filter").to_lowercase();
        self.order = (0..self.rows.len())
            .filter(|ix| {
                filter.is_empty()
                    || self.rows[*ix]
                        .iter()
                        .any(|cell| cell.to_lowercase().contains(&filter))
            })
            .collect();
        if self.sort_column >= 0 {
            let col = self.sort_column as usize;
            let numeric = self.sort_types[col] == "number";
            self.order.sort_by(|a, b| {
                let a = self.rows[*a][col].as_str();
                let b = self.rows[*b][col].as_str();
                let compare = if numeric {
                    let a_number = a.parse::<f64>().ok().filter(|v| v.is_finite());
                    let b_number = b.parse::<f64>().ok().filter(|v| v.is_finite());
                    match (a_number, b_number) {
                        (Some(a), Some(b)) => a.total_cmp(&b),
                        (Some(_), None) => std::cmp::Ordering::Less,
                        (None, Some(_)) => std::cmp::Ordering::Greater,
                        (None, None) => a.cmp(b),
                    }
                } else {
                    a.cmp(b)
                };
                if self.descending {
                    compare.reverse()
                } else {
                    compare
                }
            });
        }
    }
}

impl c::table::TableDelegate for TableData {
    fn columns_count(&self, _: &App) -> usize {
        self.columns.len()
    }
    fn rows_count(&self, _: &App) -> usize {
        self.order.len()
    }
    fn column(&self, ix: usize, _: &App) -> c::table::Column {
        let col = c::table::Column::new(format!("col-{ix}"), self.columns[ix].clone())
            .width(px(self.widths[ix]));
        if self.sortable {
            col.sort(if self.sort_column != ix as i64 {
                c::table::ColumnSort::Default
            } else if self.descending {
                c::table::ColumnSort::Descending
            } else {
                c::table::ColumnSort::Ascending
            })
        } else {
            col
        }
    }
    fn perform_sort(
        &mut self,
        col: usize,
        sort: c::table::ColumnSort,
        window: &mut Window,
        cx: &mut Context<c::table::TableState<Self>>,
    ) {
        let id = self.id;
        let view = self.view.clone();
        let column = if sort == c::table::ColumnSort::Default {
            -1
        } else {
            col as i64
        };
        let descending = sort == c::table::ColumnSort::Descending;
        window.defer(cx, move |window, cx| {
            _ = view.update(cx, |view, cx| {
                view.table_sort(id, column, descending, window, cx)
            });
        });
    }
    fn render_td(
        &mut self,
        row: usize,
        col: usize,
        _: &mut Window,
        _: &mut Context<c::table::TableState<Self>>,
    ) -> impl IntoElement {
        div().child(
            self.order
                .get(row)
                .and_then(|ix| self.rows.get(*ix))
                .and_then(|row| row.get(col))
                .cloned()
                .unwrap_or_default(),
        )
    }
}

impl NativeKit {
    pub(crate) fn value(&self, cx: &App) -> Option<Value> {
        Some(match &self.state {
            // Confirm/cancel dispatch synchronously while CommandState is leased.
            // Query callbacks mirror text after that lease releases, so activation
            // snapshots must use this mirror instead of reading the leased entity.
            NativeState::Palette(_) => return self.props.get("value").cloned(),
            NativeState::Editor(s) => json!(s.read(cx).value().as_str()),
            NativeState::Tree(s) => json!(
                s.read(cx)
                    .selected_item()
                    .map(|item| item.id.as_str())
                    .unwrap_or("")
            ),
            NativeState::Textarea(s) => json!(s.read(cx).value().as_str()),
            NativeState::Number(s) => json!(s.read(cx).value().as_str()),
            NativeState::Otp(s) => json!(s.read(cx).value().as_str()),
            NativeState::Slider(s) => match s.read(cx).value() {
                c::slider::SliderValue::Single(v) => json!(v),
                _ => unreachable!(),
            },
            NativeState::Select(s) => json!(
                s.read(cx)
                    .selected_value()
                    .map(SharedString::as_str)
                    .unwrap_or("")
            ),
            NativeState::Combobox(s) if self.kind == "multi_select" => json!(
                s.read(cx)
                    .selected_values()
                    .iter()
                    .map(SharedString::as_str)
                    .collect::<Vec<_>>()
            ),
            NativeState::Combobox(s) => json!(
                s.read(cx)
                    .selected_value()
                    .as_ref()
                    .map(SharedString::as_str)
                    .unwrap_or("")
            ),
            NativeState::Calendar(s) => json!(date_string(s.read(cx).date())),
            NativeState::DatePicker(s) => json!(date_string(s.read(cx).date())),
            NativeState::Time(s) => json!(s.read(cx).time().strftime("%H:%M:%S").to_string()),
            NativeState::Color(s) => {
                use c::Colorize;
                json!(s.read(cx).value().map(|v| v.to_hex()).unwrap_or_default())
            }
            NativeState::Carousel(s) => json!(s.read(cx).selected_index().unwrap_or(0)),
            NativeState::GridLayout(s) => json!(s.read(cx).areas()),
            _ => return self.props.get("value").cloned(),
        })
    }
    pub(crate) fn apply(
        &mut self,
        property: &str,
        value: Value,
        window: &mut Window,
        cx: &mut Context<NativeView>,
    ) {
        self.props.insert(property.to_owned(), value);
        let p = Props(&self.props);
        match &self.state {
            NativeState::GridLayout(state) => state.update(cx, |state, cx| match property {
                "value" => state.set_areas(crate::grid_layout::areas(&p.0["value"]).unwrap(), cx),
                "draggable" => state.set_draggable(p.b("draggable"), cx),
                "resizable" => state.set_resizable(p.b("resizable"), cx),
                "prevent_collision" => state.set_prevent_collision(p.b("prevent_collision"), cx),
                _ => (),
            }),
            NativeState::Diff(state) => state.update(cx, |state, cx| match property {
                "patch" => state.set_files(crate::diff::files(&p), cx),
                "mode" => state.set_mode(crate::diff::mode(&p), cx),
                "context_lines" => state.set_context_lines(crate::diff::context_lines(&p), cx),
                _ => (),
            }),
            NativeState::Palette(state) if matches!(property, "value" | "loading") => {
                state.update(cx, |state, cx| {
                    if property == "value" {
                        state.set_query(p.s("value"), window, cx);
                    } else {
                        state.set_loading(p.b("loading"), window, cx);
                    }
                })
            }
            NativeState::Image(state) if matches!(property, "source" | "_revision") => {
                state.update(cx, |state, cx| state.reset(&self.props, window, cx));
            }
            NativeState::Editor(state) => state.update(cx, |state, cx| {
                if property == "value" {
                    state.set_value(p.s("value"), window, cx);
                } else if property == "placeholder" {
                    state.set_placeholder(p.s("placeholder"), window, cx);
                }
            }),
            NativeState::Tree(state) if property == "value" => state.update(cx, |state, cx| {
                let item = c::tree::TreeItem::new(p.s("value"), "");
                state.set_selected_item(
                    if p.s("value").is_empty() {
                        None
                    } else {
                        Some(&item)
                    },
                    cx,
                );
            }),
            NativeState::Slider(state) if property == "value" => {
                state.update(cx, |state, cx| state.set_value(p.n("value"), window, cx))
            }
            NativeState::Select(state) if matches!(property, "items" | "value") => {
                state.update(cx, |state, cx| {
                    if property == "items" {
                        state.set_items(p.strings("items"), window, cx);
                    }
                    state.set_selected_value(&p.s("value"), window, cx);
                })
            }
            NativeState::Combobox(state) if matches!(property, "items" | "value") => {
                state.update(cx, |state, cx| {
                    if property == "items" {
                        state.set_items(p.strings("items"), window, cx);
                    }
                    let values = if self.kind == "multi_select" {
                        p.strings("value")
                    } else if p.s("value").is_empty() {
                        vec![]
                    } else {
                        vec![p.s("value")]
                    };
                    state.set_selected_values(&values, window, cx);
                })
            }
            NativeState::Textarea(state) => state.update(cx, |state, cx| {
                if property == "value" {
                    state.set_value(p.s("value"), window, cx);
                } else if property == "placeholder" {
                    state.set_placeholder(p.s("placeholder"), window, cx);
                }
            }),
            NativeState::Number(state) => state.update(cx, |state, cx| {
                match property {
                    "minimum" => state.set_min(self.props["minimum"].as_f64(), window, cx),
                    "maximum" => state.set_max(self.props["maximum"].as_f64(), window, cx),
                    "step" => state.set_step(
                        Some(c::input::NumberStep::Fixed(
                            self.props["step"].as_f64().unwrap(),
                        )),
                        window,
                        cx,
                    ),
                    _ => (),
                }
                if property == "value" {
                    state.set_value(p.s("value"), window, cx);
                } else if property == "placeholder" {
                    state.set_placeholder(p.s("placeholder"), window, cx);
                }
            }),
            NativeState::Otp(state) if property == "value" => {
                state.update(cx, |state, cx| state.set_value(p.s("value"), window, cx))
            }
            NativeState::Calendar(state) if property == "value" => state.update(cx, |state, cx| {
                state.set_date(date_value(&p.s("value")), window, cx)
            }),
            NativeState::DatePicker(state) if property == "value" => state
                .update(cx, |state, cx| {
                    state.set_date(date_value(&p.s("value")), window, cx)
                }),
            NativeState::Time(state) if property == "value" => state.update(cx, |state, cx| {
                state.set_time(
                    jiff::civil::Time::strptime("%H:%M:%S", p.s("value").as_str()).unwrap(),
                    window,
                    cx,
                )
            }),
            NativeState::Color(state) if property == "value" => state.update(cx, |state, cx| {
                state.set_value(color_value(&p.s("value")), window, cx)
            }),
            NativeState::Carousel(state) if property == "value" => {
                state.update(cx, |state, cx| state.set_selected_index(p.ix("value"), cx))
            }
            _ => (),
        }
    }

    pub(crate) fn sync_table(&self, cx: &mut Context<NativeView>) {
        if let NativeState::Table(state) = &self.state {
            let p = Props(&self.props);
            state.update(cx, |state, cx| {
                state.delegate_mut().configure(&self.props);
                state.refresh(cx);
                let selected = state
                    .delegate()
                    .order
                    .iter()
                    .position(|ix| *ix == p.ix("value"));
                if let Some(selected) = selected {
                    if state.selected_row() != Some(selected) {
                        TableData::select_row(state, selected, cx);
                    }
                } else {
                    state.clear_selection(cx);
                }
            });
        }
    }

    pub(crate) fn render(
        &self,
        id: u64,
        children: Vec<AnyElement>,
        style: &Map<String, Value>,
        actions: &crate::commands::Actions,
        cx: &Context<NativeView>,
    ) -> AnyElement {
        let p = Props(&self.props);
        let eid = ("kit", id);
        let change =
            move |view: &mut NativeView,
                  value: &Value,
                  _: &mut Window,
                  cx: &mut Context<NativeView>| view.change(id, value.clone(), cx);
        match self.kind.as_str() {
            "command_palette" => {
                let NativeState::Palette(state) = &self.state else {
                    unreachable!()
                };
                let commands = actions.borrow();
                let items = self.props["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter_map(|id| commands.get(&id.as_u64().unwrap()))
                    .map(|command| {
                        c::command::CommandItem::new()
                            .label(command.label.clone())
                            .disabled(!command.enabled)
                            .checked(command.checked)
                            .action(Box::new(crate::commands::InvokeCommand { id: command.id }))
                    })
                    .collect::<Vec<_>>();
                let query_view = cx.weak_entity();
                let cancel_view = query_view.clone();
                c::command::Command::new(state)
                    .items(items)
                    .placeholder(p.s("placeholder"))
                    .searchable(p.b("searchable"))
                    .filterable(p.b("filterable"))
                    .on_query(move |query, _, cx| {
                        _ = query_view.update(cx, |view, cx| view.change(id, json!(query), cx));
                    })
                    .on_cancel(move |_, cx| {
                        _ = cancel_view
                            .update(cx, |view, cx| view.event(id, "cancel", Value::Null, cx));
                    })
                    .into_any_element()
            }
            "image" => {
                let NativeState::Image(state) = &self.state else {
                    unreachable!()
                };
                crate::images::ImageElement {
                    state: state.clone(),
                    id,
                    // Never copy encoded source payloads on every paint.
                    props: self
                        .props
                        .iter()
                        .filter(|(key, _)| key.as_str() != "source")
                        .map(|(key, value)| (key.clone(), value.clone()))
                        .collect(),
                    style: style.clone(),
                }
                .into_any_element()
            }
            "row" | "container" | "scroll" => apply_style(
                div()
                    .id(eid)
                    .flex()
                    .gap_3()
                    .when(self.kind == "row", |el| {
                        el.flex_row_dir(cx).justify_flex_start().items_center()
                    })
                    .when(self.kind != "row", |el| el.flex_col())
                    .when(self.kind == "scroll", |el| el.overflow_y_scroll()),
                style,
                cx,
            )
            .children(children)
            .into_any_element(),
            "group_box" => c::group_box::GroupBox::new()
                .title(p.s("title"))
                .child(div().flex().flex_col().gap_3().children(children))
                .into_any_element(),
            "toolbar" => c::toolbar::Toolbar::new(eid)
                .contents(children)
                .into_any_element(),
            "grid_item" => div()
                .flex()
                .flex_col()
                .size_full()
                .children(children)
                .into_any_element(),
            "diff" => {
                let NativeState::Diff(state) = &self.state else {
                    unreachable!()
                };
                apply_style(
                    c::diff::Diff::new(state)
                        .line_number(p.b("line_numbers"))
                        .header_visible(p.b("header_visible"))
                        .soft_wrap(p.b("soft_wrap"))
                        .split_ratio(p.n("split_ratio"))
                        .size_full(),
                    style,
                    cx,
                )
                .into_any_element()
            }
            "resizable" => {
                let NativeState::Resizable(state) = &self.state else {
                    unreachable!()
                };
                let group = if p.b("vertical") {
                    c::v_resizable(eid)
                } else {
                    c::h_resizable(eid)
                };
                group
                    .with_state(state)
                    .children(
                        children
                            .into_iter()
                            .map(|child| c::resizable_panel().child(child)),
                    )
                    .on_resize(
                        cx.listener(move |v, state: &Entity<c::ResizableState>, _, cx| {
                            v.event(
                                id,
                                "resize",
                                json!(
                                    state
                                        .read(cx)
                                        .sizes()
                                        .iter()
                                        .map(|p| f32::from(*p))
                                        .collect::<Vec<_>>()
                                ),
                                cx,
                            )
                        }),
                    )
                    .into_any_element()
            }
            "markdown" => c::text::TextView::markdown(eid, p.s("text"))
                .selectable(true)
                .into_any_element(),
            "html" => c::text::TextView::html(eid, p.s("text"))
                .selectable(true)
                .into_any_element(),
            "editor" => {
                let NativeState::Editor(state) = &self.state else {
                    unreachable!()
                };
                c::input::Editor::new(state)
                    .readonly(p.b("read_only"))
                    .disabled(p.b("disabled"))
                    .h_full()
                    .into_any_element()
            }
            "tree" => {
                let NativeState::Tree(state) = &self.state else {
                    unreachable!()
                };
                c::tree::Tree::new(state, |i, entry, _, _, _| {
                    c::list::ListItem::new(("tree-item", i))
                        .pl(px(entry.depth() as f32 * 16. + 12.))
                        .child(
                            div()
                                .flex()
                                .gap_2()
                                .child(if entry.is_folder() {
                                    c::IconName::Folder
                                } else {
                                    c::IconName::File
                                })
                                .child(entry.item().label.clone()),
                        )
                })
                .into_any_element()
            }
            "status_bar" => c::status_bar::StatusBar::new()
                .children(children)
                .into_any_element(),
            "checkbox" => c::checkbox::Checkbox::new(eid)
                .with_size(crate::theme::checkbox_size(cx))
                .when(crate::theme::platform_controls(cx), |el| {
                    el.text_size(cx.theme().font_size)
                })
                .label(p.s("text"))
                .checked(p.b("value"))
                .disabled(p.b("disabled"))
                .on_change(
                    cx.listener(move |v, value: &bool, w, cx| change(v, &json!(value), w, cx)),
                )
                .into_any_element(),
            "switch" => c::switch::Switch::new(eid)
                .with_size(crate::theme::switch_size(cx))
                .color(crate::theme::switch_color(cx))
                .label(p.s("text"))
                .checked(p.b("value"))
                .disabled(p.b("disabled"))
                .on_change(
                    cx.listener(move |v, value: &bool, w, cx| change(v, &json!(value), w, cx)),
                )
                .into_any_element(),
            "radio" => c::radio::Radio::new(eid)
                .label(p.s("text"))
                .checked(p.b("value"))
                .disabled(p.b("disabled"))
                .on_change(
                    cx.listener(move |v, value: &bool, w, cx| change(v, &json!(value), w, cx)),
                )
                .into_any_element(),
            "toggle" => c::button::Toggle::new(eid)
                .label(p.s("text"))
                .checked(p.b("value"))
                .disabled(p.b("disabled"))
                .on_click(
                    cx.listener(move |v, value: &bool, w, cx| change(v, &json!(value), w, cx)),
                )
                .into_any_element(),
            "radio_group" => c::radio::RadioGroup::horizontal(eid)
                .children(
                    p.strings("items")
                        .into_iter()
                        .enumerate()
                        .map(|(i, s)| c::radio::Radio::new(("radio-item", i)).label(s)),
                )
                .selected_index(Some(p.ix("value")))
                .disabled(p.b("disabled"))
                .on_change(
                    cx.listener(move |v, value: &usize, w, cx| change(v, &json!(value), w, cx)),
                )
                .into_any_element(),
            "tabs" => c::tab::TabBar::new(eid)
                .children(
                    p.strings("items")
                        .into_iter()
                        .map(|s| c::tab::Tab::new().label(s).disabled(p.b("disabled"))),
                )
                .selected_index(p.ix("value"))
                .on_click(
                    cx.listener(move |v, value: &usize, w, cx| change(v, &json!(value), w, cx)),
                )
                .into_any_element(),
            "sidebar" => c::sidebar::Sidebar::new(eid)
                .child(c::sidebar::SidebarMenu::new().children(
                    p.strings("items").into_iter().enumerate().map(|(i, s)| {
                        c::sidebar::SidebarMenuItem::new(s)
                            .active(i == p.ix("value"))
                            .disable(p.b("disabled"))
                            .on_click(cx.listener(move |v, _, w, cx| change(v, &json!(i), w, cx)))
                    }),
                ))
                .into_any_element(),
            "breadcrumb" => c::breadcrumb::Breadcrumb::new()
                .children(p.strings("items").into_iter().enumerate().map(|(i, s)| {
                    c::breadcrumb::BreadcrumbItem::new(s)
                        .disabled(p.b("disabled"))
                        .on_click(cx.listener(move |v, _, w, cx| change(v, &json!(i), w, cx)))
                }))
                .into_any_element(),
            "rating" => c::rating::Rating::new(eid)
                .value(p.ix("value"))
                .disabled(p.b("disabled"))
                .on_click(
                    cx.listener(move |v, value: &usize, w, cx| change(v, &json!(value), w, cx)),
                )
                .into_any_element(),
            "slider" => {
                let NativeState::Slider(state) = &self.state else {
                    unreachable!()
                };
                c::slider::Slider::new(state)
                    .disabled(p.b("disabled"))
                    .w_full()
                    .into_any_element()
            }
            "select" => {
                let NativeState::Select(state) = &self.state else {
                    unreachable!()
                };
                crate::theme::select(
                    c::select::Select::new(state)
                        .id(eid)
                        .placeholder(p.s("placeholder"))
                        .disabled(p.b("disabled"))
                        .appearance(!crate::theme::field_frame(cx))
                        .with_size(crate::theme::size(cx))
                        .w_full(),
                    state.focus_handle(cx),
                    p.b("disabled"),
                    style,
                    cx,
                )
            }
            "table" => {
                let NativeState::Table(state) = &self.state else {
                    unreachable!()
                };
                c::table::DataTable::new(state)
                    .stripe(true)
                    .bordered(true)
                    .into_any_element()
            }
            "combobox" | "multi_select" => {
                let NativeState::Combobox(state) = &self.state else {
                    unreachable!()
                };
                c::combobox::Combobox::new(state)
                    .placeholder(p.s("placeholder"))
                    .disabled(p.b("disabled"))
                    .w_full()
                    .into_any_element()
            }
            "textarea" => {
                let NativeState::Textarea(state) = &self.state else {
                    unreachable!()
                };
                crate::theme::field(
                    c::input::Textarea::new(state)
                        .readonly(p.b("read_only"))
                        .disabled(p.b("disabled"))
                        .appearance(!crate::theme::field_frame(cx))
                        .h_full(),
                    state.focus_handle(cx),
                    p.b("disabled"),
                    true,
                    style,
                    cx,
                )
            }
            "number_input" => {
                let NativeState::Number(state) = &self.state else {
                    unreachable!()
                };
                c::input::NumberInput::new(state)
                    .placeholder(p.s("placeholder"))
                    .disabled(p.b("disabled"))
                    .w_full()
                    .into_any_element()
            }
            "otp_input" => {
                let NativeState::Otp(state) = &self.state else {
                    unreachable!()
                };
                c::input::OtpInput::new(state)
                    .disabled(p.b("disabled"))
                    .into_any_element()
            }
            "calendar" => {
                let NativeState::Calendar(state) = &self.state else {
                    unreachable!()
                };
                c::calendar::Calendar::new(state).into_any_element()
            }
            "date_picker" => {
                let NativeState::DatePicker(state) = &self.state else {
                    unreachable!()
                };
                c::date_picker::DatePicker::new(state).into_any_element()
            }
            "time_field" => {
                let NativeState::Time(state) = &self.state else {
                    unreachable!()
                };
                c::time_field::TimeField::new(state).into_any_element()
            }
            "color_picker" => {
                let NativeState::Color(state) = &self.state else {
                    unreachable!()
                };
                c::color_picker::ColorPicker::new(state).into_any_element()
            }
            "carousel" => {
                let NativeState::Carousel(state) = &self.state else {
                    unreachable!()
                };
                c::carousel::Carousel::new(eid, state)
                    .child(c::carousel::CarouselContent::new(state).children(
                        children.into_iter().enumerate().map(|(i, child)| {
                            c::carousel::CarouselItem::new(("carousel-item", i), i, state)
                                .child(child)
                        }),
                    ))
                    .child(c::carousel::CarouselPrevious::new(state))
                    .child(c::carousel::CarouselNext::new(state))
                    .into_any_element()
            }
            "dialog" | "sheet" => div().into_any_element(),
            "stepper" => c::stepper::Stepper::new(eid)
                .items(
                    p.strings("items")
                        .into_iter()
                        .map(|s| c::stepper::StepperItem::new().child(s)),
                )
                .selected_index(p.ix("value"))
                .disabled(p.b("disabled"))
                .on_click(
                    cx.listener(move |v, value: &usize, w, cx| change(v, &json!(value), w, cx)),
                )
                .into_any_element(),
            "list" => div()
                .id(eid)
                .flex()
                .flex_col()
                .children(p.strings("items").into_iter().enumerate().map(|(i, s)| {
                    c::list::ListItem::new(("list-item", i))
                        .child(s)
                        .selected(p.ix("value") == i)
                        .disabled(p.b("disabled"))
                        .on_click(cx.listener(move |v, _, w, cx| change(v, &json!(i), w, cx)))
                }))
                .into_any_element(),
            "progress" => c::progress::Progress::new(eid)
                .value(p.n("value"))
                .loading(p.b("loading"))
                .into_any_element(),
            "progress_circle" => c::progress::ProgressCircle::new(eid)
                .value(p.n("value"))
                .loading(p.b("loading"))
                .into_any_element(),
            "spinner" => c::spinner::Spinner::new().into_any_element(),
            "tag" => {
                let tag = match p.s("variant").as_str() {
                    "primary" => c::tag::Tag::primary(),
                    "success" => c::tag::Tag::success(),
                    "warning" => c::tag::Tag::warning(),
                    "danger" => c::tag::Tag::danger(),
                    "info" => c::tag::Tag::info(),
                    _ => c::tag::Tag::secondary(),
                };
                tag.child(p.s("text")).into_any_element()
            }
            "badge" => c::badge::Badge::new()
                .count(p.ix("count"))
                .child(p.s("text"))
                .into_any_element(),
            "avatar" => c::avatar::Avatar::new()
                .name(p.s("name"))
                .into_any_element(),
            "icon" => c::Icon::default()
                .path(format!("icons/{}.svg", p.s("name")))
                .into_any_element(),
            "separator" => {
                let s = if p.b("vertical") {
                    c::separator::Separator::vertical()
                } else {
                    c::separator::Separator::horizontal()
                };
                s.label(p.s("text")).into_any_element()
            }
            "link" => c::link::Link::new(eid)
                .href(p.s("href"))
                .disabled(p.b("disabled"))
                .child(p.s("text"))
                .on_click(cx.listener(move |v, _, _, cx| v.click(id, cx)))
                .into_any_element(),
            "pagination" => c::pagination::Pagination::new(eid)
                .total_pages(p.ix("pages"))
                .current_page(p.ix("value") + 1)
                .on_click(cx.listener(move |v, value: &usize, w, cx| {
                    change(v, &json!(value.saturating_sub(1)), w, cx)
                }))
                .into_any_element(),
            "description_list" => c::description_list::DescriptionList::new()
                .columns(1)
                .label_width(px(110.))
                .children(p.rows("items").into_iter().map(|r| {
                    c::description_list::DescriptionItem::new(r[0].clone()).value(r[1].clone())
                }))
                .into_any_element(),
            "empty" => c::empty::Empty::new()
                .header(
                    c::empty::EmptyHeader::new()
                        .title(c::empty::EmptyTitle::new().child(p.s("title")))
                        .description(c::empty::EmptyDescription::new().child(p.s("description"))),
                )
                .into_any_element(),
            "alert" => {
                let alert = match p.s("variant").as_str() {
                    "success" => c::alert::Alert::success(eid, p.s("text")),
                    "warning" => c::alert::Alert::warning(eid, p.s("text")),
                    "danger" => c::alert::Alert::error(eid, p.s("text")),
                    _ => c::alert::Alert::info(eid, p.s("text")),
                };
                alert.title(p.s("title")).into_any_element()
            }
            "skeleton" => c::skeleton::Skeleton::new()
                .w_full()
                .h_6()
                .into_any_element(),
            "shimmer" => c::shimmer::ShimmerText::new(p.s("text")).into_any_element(),
            "kbd" => c::kbd::Kbd::new(parse_keystroke(&p.s("key")).expect("validated keystroke"))
                .into_any_element(),
            "collapsible" => c::collapsible::Collapsible::new()
                .motion_id(eid)
                .open(p.b("value"))
                .child(
                    c::button::Button::new(("collapse", id))
                        .label(p.s("text"))
                        .on_click(cx.listener(move |v, _, _, cx| v.toggle(id, cx))),
                )
                .content(div().flex().flex_col().gap_3().children(children))
                .into_any_element(),
            "accordion" => {
                let mut a = c::accordion::Accordion::new(eid).disabled(p.b("disabled"));
                for (i, r) in p.rows("items").into_iter().enumerate() {
                    a = a.item(|item| {
                        item.title(r[0].clone())
                            .child(r[1].clone())
                            .open(i == p.ix("value"))
                    });
                }
                a.on_toggle_click(cx.listener(move |v, values: &[usize], w, cx| {
                    if let Some(i) = values.first() {
                        change(v, &json!(i), w, cx);
                    }
                }))
                .into_any_element()
            }
            "line_chart" => {
                let data = p.points();
                let (low, high) = chart_domain(&data);
                c::chart::LineChart::new(data)
                    .id(eid)
                    .x(|p| p.0.clone())
                    .y(|p| p.1[0])
                    .y_axis(true)
                    .y_domain(low, high)
                    .stroke(cx.theme().success)
                    .into_any_element()
            }
            "area_chart" => c::chart::AreaChart::new(p.points())
                .id(eid)
                .x(|p| p.0.clone())
                .y(|p| p.1[0])
                .y_axis(true)
                .stroke(cx.theme().success)
                .fill(cx.theme().primary.opacity(0.15))
                .into_any_element(),
            "bar_chart" => c::chart::BarChart::new(p.points())
                .id(eid)
                .band(|p| p.0.clone())
                .value(|p| p.1[0])
                .into_any_element(),
            "pie_chart" => c::chart::PieChart::new(p.points())
                .id(eid)
                .value(|p| p.1[0] as f32)
                .label(|p| p.0.clone())
                .inner_radius(0.5)
                .into_any_element(),
            "candlestick_chart" => c::chart::CandlestickChart::new(p.points())
                .id(eid)
                .x(|p| p.0.clone())
                .open(|p| p.1[0])
                .high(|p| p.1[1])
                .low(|p| p.1[2])
                .close(|p| p.1[3])
                .into_any_element(),
            "bubble" => c::bubble::Bubble::new()
                .children(children)
                .into_any_element(),
            "message" => c::message::Message::new()
                .header(c::message::MessageHeader::new().child(p.s("author")))
                .content(
                    c::message::MessageContent::new()
                        .bubble(c::bubble::Bubble::new().child(p.s("text"))),
                )
                .into_any_element(),
            "marker" => c::marker::Marker::new()
                .id(eid)
                .loading(p.b("loading"))
                .content(c::marker::MarkerContent::new().text(p.s("text")))
                .into_any_element(),
            "attachment" => c::attachment::Attachment::new()
                .id(eid)
                .content(
                    c::attachment::AttachmentContent::new()
                        .title(c::attachment::AttachmentTitle::new(p.s("title")))
                        .description(c::attachment::AttachmentDescription::new(
                            p.s("description"),
                        )),
                )
                .into_any_element(),
            "clipboard" => c::clipboard::Clipboard::new(eid)
                .value(p.s("text"))
                .into_any_element(),
            "tooltip" => {
                let text = p.s("text");
                div()
                    .id(eid)
                    .children(children)
                    .tooltip(move |w, cx| c::tooltip::Tooltip::new(text.clone()).build(w, cx))
                    .into_any_element()
            }
            "popover" | "hover_card" => {
                let ids = self.children.clone();
                let view = cx.entity();
                if self.kind == "popover" {
                    c::popover::Popover::new(eid)
                        .trigger(c::button::Button::new(("popover-trigger", id)).label(p.s("text")))
                        .content(move |_, _, cx| {
                            view.update(cx, |v, cx| {
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    .children(ids.iter().map(|id| v.render_control(*id, cx)))
                            })
                        })
                        .into_any_element()
                } else {
                    c::hover_card::HoverCard::new(eid)
                        .trigger(c::button::Button::new(("hover-trigger", id)).label(p.s("text")))
                        .content(move |_, _, cx| {
                            view.update(cx, |v, cx| {
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    .children(ids.iter().map(|id| v.render_control(*id, cx)))
                            })
                        })
                        .into_any_element()
                }
            }
            _ => unreachable!("validated Kit component"),
        }
    }
}

// Return the actual Kit Field so Form can supply layout/grid properties.
pub(crate) fn form_field(
    kit: &NativeKit,
    children: Vec<AnyElement>,
    style: &Map<String, Value>,
    cx: &App,
) -> c::form::Field {
    let p = Props(&kit.props);
    let help = p.s("help");
    let error = p.s("error");
    let field = c::form::Field::new()
        .label(p.s("label"))
        .required(p.b("required"))
        .col_span(p.ix("col_span") as u16)
        .children(children)
        .when(!help.is_empty() || !error.is_empty(), |field| {
            field.description_fn(move |_, cx| {
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .when(!help.is_empty(), |el| {
                        el.child(
                            div()
                                .text_color(cx.theme().muted_foreground)
                                .child(help.clone()),
                        )
                    })
                    .when(!error.is_empty(), |el| {
                        el.child(div().text_color(cx.theme().danger).child(error.clone()))
                    })
            })
        });
    apply_style(field, style, cx)
}

pub(crate) fn form(
    kit: &NativeKit,
    fields: Vec<c::form::Field>,
    style: &Map<String, Value>,
    cx: &App,
) -> AnyElement {
    let p = Props(&kit.props);
    let form = c::form::Form::new()
        .label_layout(if p.s("label_layout") == "horizontal" {
            Axis::Horizontal
        } else {
            Axis::Vertical
        })
        .columns(p.ix("columns"))
        .label_width(px(p.n("label_width")))
        .with_size(c::Size::from_str(&p.s("size")))
        .children(fields)
        .when(!p.s("error").is_empty(), |form| {
            form.footer(
                div()
                    .w_full()
                    .text_sm()
                    .text_color(cx.theme().danger)
                    .child(p.s("error")),
            )
        });
    apply_style(form, style, cx).into_any_element()
}

pub(crate) fn date_value(value: &str) -> c::calendar::Date {
    c::calendar::Date::Single(if value.is_empty() {
        None
    } else {
        Some(jiff::civil::Date::strptime("%Y-%m-%d", value).unwrap())
    })
}
pub(crate) fn date_string(date: c::calendar::Date) -> String {
    match date {
        c::calendar::Date::Single(Some(date)) => date.to_string(),
        _ => String::new(),
    }
}

fn valid_tree(value: &Value) -> bool {
    fn visit(value: &Value, depth: usize, ids: &mut std::collections::HashSet<String>) -> bool {
        if depth > 32 {
            return false;
        }
        value.as_array().is_some_and(|nodes| {
            nodes.iter().all(|node| {
                node.as_object().is_some_and(|n| {
                    n.len() == 3
                        && n.get("text").is_some_and(Value::is_string)
                        && n.get("id").and_then(Value::as_str).is_some_and(|id| {
                            !id.is_empty() && ids.len() < 10_000 && ids.insert(id.to_owned())
                        })
                        && n.get("children")
                            .is_some_and(|children| visit(children, depth + 1, ids))
                })
            })
        })
    }
    visit(value, 0, &mut std::collections::HashSet::new())
}
fn tree_has(items: &Value, id: &str) -> bool {
    items
        .as_array()
        .unwrap()
        .iter()
        .any(|item| item["id"] == id || tree_has(&item["children"], id))
}
pub(crate) fn tree_items(items: &Value) -> Vec<c::tree::TreeItem> {
    items
        .as_array()
        .unwrap()
        .iter()
        .map(|item| {
            c::tree::TreeItem::new(
                item["id"].as_str().unwrap().to_owned(),
                item["text"].as_str().unwrap().to_owned(),
            )
            .children(tree_items(&item["children"]))
            .expanded(true)
        })
        .collect()
}

fn color(token: &str, cx: &App) -> Hsla {
    let t = cx.theme();
    match token {
        "background" => t.background,
        "foreground" => t.foreground,
        "muted" => t.muted,
        "muted_foreground" => t.muted_foreground,
        "primary" => t.primary,
        "primary_foreground" => t.primary_foreground,
        "secondary" => t.secondary,
        "secondary_foreground" => t.secondary_foreground,
        "border" => t.border,
        "accent" => t.accent,
        "accent_foreground" => t.accent_foreground,
        "danger" => t.danger,
        "success" => t.success,
        "warning" => t.warning,
        "info" => t.info,
        "popover" => t.popover,
        "sidebar" => t.sidebar,
        _ => transparent_black(),
    }
}

pub(crate) fn styled(
    id: u64,
    child: AnyElement,
    style: &Map<String, Value>,
    cx: &App,
) -> AnyElement {
    if style.is_empty() {
        return child;
    }
    apply_style(div().id(("style", id)), style, cx)
        .child(child)
        .into_any_element()
}

pub(crate) fn apply_style<T: Styled + FluentBuilder>(
    el: T,
    style: &Map<String, Value>,
    cx: &App,
) -> T {
    el.when(style.contains_key("flex"), |el| el.min_w_0().min_h_0())
        .map(|mut el| {
            let vertical_rtl = LayoutDirection::global(cx).is_rtl()
                && matches!(
                    el.style().flex_direction,
                    Some(FlexDirection::Column | FlexDirection::ColumnReverse)
                );
            for (key, value) in style {
                el = match key.as_str() {
                    "width" => el.w(px(value.as_f64().unwrap() as f32)).flex_shrink_0(),
                    "height" => el.h(px(value.as_f64().unwrap() as f32)).flex_shrink_0(),
                    "min_width" => el.min_w(px(value.as_f64().unwrap() as f32)),
                    "min_height" => el.min_h(px(value.as_f64().unwrap() as f32)),
                    "padding" => el.p(px(value.as_f64().unwrap() as f32)),
                    "gap" => el.gap(px(value.as_f64().unwrap() as f32)),
                    "radius" => el.rounded(px(value.as_f64().unwrap() as f32)),
                    "font_size" => el.text_size(px(value.as_f64().unwrap() as f32)),
                    "flex" => el
                        .flex_grow(value.as_f64().unwrap() as f32)
                        .flex_basis(relative(0.)),
                    "full_width" if value.as_bool().unwrap() => el.w_full(),
                    "full_height" if value.as_bool().unwrap() => el.h_full(),
                    "border" if value.as_bool().unwrap() => {
                        el.border_1().border_color(cx.theme().border)
                    }
                    "bold" if value.as_bool().unwrap() => el.font_weight(FontWeight::SEMIBOLD),
                    "background" => el.bg(color(value.as_str().unwrap(), cx)),
                    "color" => el.text_color(color(value.as_str().unwrap(), cx)),
                    "align" => match value.as_str().unwrap() {
                        "center" => el.items_center(),
                        "end" if vertical_rtl => el.items_start(),
                        "end" => el.items_end(),
                        "stretch" => el.items_stretch(),
                        _ if vertical_rtl => el.items_end(),
                        _ => el.items_start(),
                    },
                    "justify" => match value.as_str().unwrap() {
                        "center" => el.justify_center(),
                        "end" => el.justify_flex_end(),
                        "between" => el.justify_between(),
                        _ => el.justify_flex_start(),
                    },
                    _ => el,
                };
            }
            el
        })
}

fn chart_domain(data: &[(SharedString, Vec<f64>)]) -> (f64, f64) {
    let low = data.iter().map(|p| p.1[0]).fold(f64::INFINITY, f64::min);
    let high = data
        .iter()
        .map(|p| p.1[0])
        .fold(f64::NEG_INFINITY, f64::max);
    if data.is_empty() {
        return (0., 1.);
    }
    let padding = ((high - low) * 0.15).max(0.01);
    (low - padding, high + padding)
}

pub(crate) fn color_value(value: &str) -> Hsla {
    let hex = u32::from_str_radix(&value[1..], 16).expect("validated color");
    if value.len() == 9 {
        rgba(hex).into()
    } else {
        rgb(hex).into()
    }
}

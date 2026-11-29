"""Native dashboard layout with a serializable, keyed arrangement."""

from collections.abc import Iterable
from dataclasses import asdict, dataclass
from typing import Any

from .controls import Control
from .widgets import BOOL, TEXT, KitControl, boolean, choice, integer, number, text


def grid_key(value: Any) -> str:
    key = text(value)
    if not key.strip() or len(key) > 128:
        raise ValueError("grid item keys require 1–128 characters")
    return key


@dataclass(frozen=True)
class GridArea:
    """An item's position and size in zero-based grid cells."""

    id: str
    col: int = 0
    row: int = 0
    col_span: int = 1
    row_span: int = 1
    min_col_span: int = 1
    min_row_span: int = 1
    max_col_span: int | None = None
    max_row_span: int | None = None
    locked: bool = False

    def __post_init__(self) -> None:
        grid_key(self.id)
        integer(self.col)
        integer(self.row)
        boolean(self.locked)
        for span, minimum, maximum in (
            (self.col_span, self.min_col_span, self.max_col_span),
            (self.row_span, self.min_row_span, self.max_row_span),
        ):
            if not 1 <= integer(minimum) <= integer(span):
                raise ValueError("grid spans must be positive and at least their minimum")
            if maximum is not None and integer(maximum) < span:
                raise ValueError("grid spans must be no greater than their maximum")


def grid_areas(value: Any) -> list[dict[str, Any]]:
    if not isinstance(value, list | tuple) or len(value) > 256:
        raise ValueError("grid layout requires up to 256 areas")
    areas = [item if isinstance(item, GridArea) else GridArea(**item) for item in value]
    if len({area.id for area in areas}) != len(areas):
        raise ValueError("grid area IDs must be unique")
    return [asdict(area) for area in areas]


def grid_columns(value: Any) -> int:
    columns = integer(value)
    if not 1 <= columns <= 64:
        raise ValueError("grid requires 1–64 columns")
    return columns


def grid_row_height(value: Any) -> float:
    height = number(value)
    if not 0.5 <= height <= 64:
        raise ValueError("grid row height requires 0.5–64 rem")
    return height


class GridItem(KitControl):
    """A keyed dashboard panel with an optional title that doubles as a drag handle."""

    native = "grid_item"
    container = True
    fields = {"key": ("", grid_key), "title": TEXT}
    readonly = ("key",)


class GridLayout(KitControl):
    """Native draggable and resizable grid. Assign value to restore saved areas."""

    native = "grid_layout"
    container = True
    fields = {
        "value": ([], grid_areas),
        "columns": (12, grid_columns),
        "row_height": (2.5, grid_row_height),
        "draggable": (True, boolean),
        "resizable": (True, boolean),
        "prevent_collision": BOOL,
        "compaction": ("none", choice("none", "vertical", "horizontal")),
    }
    events = ("change", "select")
    readonly = ("columns", "compaction")

    def __init__(self, *args: Any, children: Iterable[Control] = (), **properties: Any):
        children = tuple(children)
        self._validate_children(children)
        super().__init__(*args, children=children, **properties)

    def _validate(self, props: dict[str, Any]) -> None:
        for area in props["value"]:
            if area["col"] + area["col_span"] > props["columns"]:
                raise ValueError("grid area extends past the column count")
            if area["row"] + area["row_span"] > 4096:
                raise ValueError("grid area extends past row 4096")

    def _validate_children(self, children: tuple[Control, ...]) -> None:
        names: set[str] = set()
        for child in children:
            if not isinstance(child, GridItem):
                raise TypeError("GridLayout accepts GridItem children")
            if child.key in names:
                raise ValueError("GridItem keys must be unique within a grid")
            names.add(child.key)

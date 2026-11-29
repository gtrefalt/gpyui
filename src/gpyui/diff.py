"""Read-only native patch and source viewer."""

from typing import Any

from .widgets import KitControl, boolean, choice, integer, number, text


def diff_text(value: Any) -> str:
    value = text(value)
    if len(value.encode("utf-8")) > 2_000_000:
        raise ValueError("diff text requires at most 2 MB of UTF-8")
    return value


def optional_source(value: Any) -> str | None:
    return None if value is None else diff_text(value)


def context_lines(value: Any) -> int | None:
    return None if value is None else integer(value)


def split_ratio(value: Any) -> float:
    ratio = number(value)
    if not 0.1 <= ratio <= 0.9:
        raise ValueError("split ratio requires a value between 0.1 and 0.9")
    return ratio


class Diff(KitControl):
    """Display a unified patch, or pass source and path for an unchanged file."""

    native = "diff"
    fields = {
        "patch": ("", diff_text),
        "mode": ("unified", choice("unified", "split")),
        "source": (None, optional_source),
        "path": ("source.txt", text),
        "context_lines": (None, context_lines),
        "split_ratio": (0.5, split_ratio),
        "line_numbers": (True, boolean),
        "header_visible": (True, boolean),
        "soft_wrap": (False, boolean),
    }
    readonly = ("source", "path")
    events = ("selection", "file_expand", "file_collapse")

    def _validate(self, props: dict[str, Any]) -> None:
        if props["source"] is not None and props["patch"]:
            raise ValueError("Diff accepts a patch or source text")
        if not props["path"].strip():
            raise ValueError("Diff path must be nonempty")

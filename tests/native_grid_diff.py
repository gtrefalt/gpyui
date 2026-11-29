"""Exercise GridLayout and Diff through the public Python API."""

import asyncio
import json
import sys
from pathlib import Path

import gpyui as ui

directory, mode = Path(sys.argv[1]), sys.argv[2]
initial = [ui.GridArea("notes", col_span=3, row_span=3), ui.GridArea("status", col=7, col_span=3)]


def write(name, value):
    path = directory / f"{name}.json"
    temporary = path.with_suffix(".tmp")
    temporary.write_text(json.dumps(value))
    temporary.replace(path)


def record_layout(event):
    write("layout", {"event": event.value, "mirror": grid.value})


async def start():
    write("ready", await app.snapshot())
    while True:
        path = directory / "command.json"
        if path.exists():
            command = json.loads(path.read_text())
            path.unlink()
            if command == "restore":
                grid.set_children(reversed(grid.children))
                grid.value = initial
            elif command == "split":
                diff.mode = "split"
                diff.patch = "--- a/next.txt\n+++ b/next.txt\n@@ -1 +1 @@\n-old\n+new\n"
            write(command, await app.snapshot())
        await asyncio.sleep(0.025)


app = ui.Application(title=f"gpyui component regression {mode}", width=660, height=430, on_start=start)
with app:
    if mode == "grid":
        with ui.GridLayout(
            initial, on_change=record_layout, on_select=lambda e: write("selected", e.value)
        ) as grid:
            with ui.GridItem("notes", title="Notes"):
                entry = ui.TextInput("Draft")
            with ui.GridItem("status", title="Status"):
                status = ui.Label("Ready")
    else:
        diff = ui.Diff(
            "--- a/settings.py\n+++ b/settings.py\n@@ -1,2 +1,2 @@\n-old = 30\n+new = 60\n retries = 3\n",
            on_file_collapse=lambda e: write("collapsed", e.value),
            on_file_expand=lambda e: write("expanded", e.value),
        ).style(height=280, full_width=True)
app.run()
assert not app.errors, app.errors

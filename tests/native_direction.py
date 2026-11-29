"""Drive layout-direction changes through the public Python API."""

import asyncio
import json
import sys
from pathlib import Path

from gpyui import Application, Button, Column, Row, TextInput

directory = Path(sys.argv[1])


def write(name, value):
    target = directory / f"{name}.json"
    temp = target.with_suffix(".tmp")
    temp.write_text(json.dumps(value))
    temp.replace(target)


async def start():
    write("ready", await app.window_snapshot())
    while True:
        path = directory / "command.json"
        if path.exists():
            direction = json.loads(path.read_text())
            path.unlink()
            if direction in {"ltr", "rtl", "auto"}:
                app.direction = direction
            write(
                direction,
                {
                    "direction": (await app.window_snapshot())["direction"],
                    "text": (await app.snapshot())[editor.id]["value"],
                },
            )
        await asyncio.sleep(0.025)


app = Application(title="gpyui bidi regression", width=600, height=300, direction="rtl", on_start=start)
with app, Column():
    with Row().style(full_width=True, justify="start"):
        Button("First", on_click=lambda: write("first", app.direction)).style(width=100)
        Button("Second", on_click=lambda: write("second", app.direction)).style(width=100)
    editor = TextInput("سلام")
    with Column().style(full_width=True, align="start"):
        Button("Start edge", on_click=lambda: write("start-edge", app.direction)).style(width=100)
app.run()
assert not app.errors, app.errors

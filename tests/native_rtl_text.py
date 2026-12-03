"""Native text-paint fixture for issue #29."""

import asyncio
import json
import sys
from pathlib import Path

from gpyui import Application, Column, Label

ROOT = Path(sys.argv[1])
SAMPLES = (
    "داشبورد مدیریت",
    "افزودن کاربر",
    "کاربران فعال: 120",
    "نسخه GPUI 0.8.0",
    "السَّلَامُ عَلَيْكُمْ",
    "می‌روم",
    "85%",
    "English text",
)


def publish(name, data):
    target = ROOT / f"{name}.json"
    temporary = target.with_suffix(".tmp")
    temporary.write_text(json.dumps(data))
    temporary.replace(target)


async def start():
    publish("ready", await app.window_snapshot())
    while True:
        command = ROOT / "command.json"
        if command.exists():
            name, direction = json.loads(command.read_text())
            command.unlink()
            app.direction = direction
            publish(name, (await app.window_snapshot())["direction"])
        await asyncio.sleep(0.025)


app = Application(
    title="gpyui RTL paint regression",
    width=760,
    height=540,
    theme="light",
    direction="ltr",
    on_start=start,
)
with app, Column().style(full_width=True, gap=0, align="stretch"):
    for sample in SAMPLES:
        with Column().style(full_width=True, height=52, gap=0, align="stretch", font_size=24):
            Label(sample)
app.run()
assert not app.errors, app.errors

"""Native interaction coverage for retained grid panels and diff state."""

import json
import os
import subprocess
import sys
import time
from pathlib import Path

import pytest
from test_native import close_window, wait_file, xdo

pytestmark = [
    pytest.mark.native,
    pytest.mark.skipif(os.environ.get("GPYUI_NATIVE_TESTS") != "1", reason="requires a native display"),
]


@pytest.mark.parametrize("mode", ["grid", "diff"])
def test_grid_and_diff_real_window(tmp_path, mode):
    with (tmp_path / "app.log").open("w+") as log:
        process = subprocess.Popen(
            [sys.executable, str(Path(__file__).with_name("native_grid_diff.py")), str(tmp_path), mode],
            stdout=log,
            stderr=subprocess.STDOUT,
        )

        def read(name):
            return wait_file(tmp_path / f"{name}.json", process)

        def command(name):
            temp = tmp_path / "command.tmp"
            temp.write_text(json.dumps(name))
            temp.replace(tmp_path / "command.json")
            return read(name)

        try:
            ready = read("ready")
            window = xdo(
                "search", "--onlyvisible", "--name", f"^gpyui component regression {mode}$"
            ).splitlines()[-1]
            xdo("windowfocus", "--sync", window)
            time.sleep(0.2)
            if mode == "grid":
                grid_id = next(key for key, item in ready.items() if item["type"] == "grid_layout")
                input_id = next(key for key, item in ready.items() if item["type"] == "input")
                xdo("mousemove", "--window", window, 65, 71, "click", 1)
                xdo("key", "ctrl+a")
                xdo("type", "Keep this edit")
                xdo("mousemove", "--window", window, 65, 38, "click", 1)
                assert read("selected") == "notes"
                xdo("key", "Right")
                moved = read("layout")
                assert moved["mirror"] == moved["event"]
                assert next(area for area in moved["event"] if area["id"] == "notes")["col"] == 1
                (tmp_path / "layout.json").unlink()
                xdo("key", "shift+Right")
                resized = read("layout")
                assert next(area for area in resized["event"] if area["id"] == "notes")["col_span"] == 4
                restored = command("restore")
                assert restored[grid_id]["value"] == ready[grid_id]["value"]
                assert restored[grid_id]["children"] == list(reversed(ready[grid_id]["children"]))
                assert restored[input_id]["value"] == "Keep this edit"
            else:
                diff_id = next(key for key, item in ready.items() if item["type"] == "diff")
                xdo("mousemove", "--window", window, 39, 39, "click", 1)
                assert read("collapsed") == "settings.py"
                xdo("click", 1)
                assert read("expanded") == "settings.py"
                replaced = command("split")
                assert replaced[diff_id]["mode"] == "split"
                assert "next.txt" in replaced[diff_id]["patch"]
            close_window(window)
            assert process.wait(timeout=10) == 0
        except BaseException:
            log.seek(0)
            print(log.read())
            raise
        finally:
            if process.poll() is None:
                process.terminate()
                process.wait(timeout=5)

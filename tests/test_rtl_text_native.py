"""Compare rendered ink, not just Unicode state, across direction switches."""

import json
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

import pytest
from test_native import ARTIFACTS, close_window, wait_file, xdo


def normalized_ink(rows):
    """Remove translation while preserving glyph geometry."""
    points = [(x, y) for y, row in enumerate(rows) for x, value in enumerate(row) if value < 128]
    assert points, "no text ink captured"
    left = min(x for x, _ in points)
    top = min(y for _, y in points)
    return {(x - left, y - top) for x, y in points}


def disagreement(first, second):
    """Allow a one-pixel rasterization shift; measure symmetric unmatched ink."""

    def unmatched(a, b):
        return sum(
            not any((x + dx, y + dy) in b for dx in (-1, 0, 1) for dy in (-1, 0, 1)) for x, y in a
        )

    return (unmatched(first, second) + unmatched(second, first)) / (len(first) + len(second))


def test_ink_comparison_detects_distortion():
    glyph = {(x, y) for x in range(8) for y in range(10)}
    distorted = {(x * 2, y) for x, y in glyph}
    assert disagreement(glyph, glyph) == 0
    assert disagreement(glyph, distorted) > 0.03
    assert normalized_ink([bytes([255, 0, 0]), bytes([255, 0, 0])]) == {(0, 0), (0, 1), (1, 0), (1, 1)}


@pytest.mark.native
@pytest.mark.skipif(os.environ.get("GPYUI_NATIVE_TESTS") != "1", reason="requires native display")
def test_rtl_label_paint_matches_ltr(tmp_path):
    if not shutil.which("import") or not shutil.which("convert"):
        pytest.skip("requires ImageMagick")
    ARTIFACTS.mkdir(exist_ok=True)
    with (ARTIFACTS / "rtl-text.log").open("w") as log:
        process = subprocess.Popen(
            [sys.executable, str(Path(__file__).with_name("native_rtl_text.py")), str(tmp_path)],
            stdout=log,
            stderr=subprocess.STDOUT,
        )
    try:
        assert wait_file(tmp_path / "ready.json", process)["direction"] == "ltr"
        window = xdo("search", "--onlyvisible", "--name", "^gpyui RTL paint regression$").splitlines()[-1]
        xdo("windowfocus", "--sync", window)
        xdo("mousemove", "--window", window, 740, 510)

        def capture(name):
            path = ARTIFACTS / f"rtl-text-{name}.png"
            deadline = time.monotonic() + 5
            previous = None
            while time.monotonic() < deadline:
                time.sleep(0.15)
                subprocess.run(["import", "-window", window, str(path)], check=True, timeout=10)
                data = subprocess.check_output(
                    [
                        "convert", str(path), "-crop", "712x416+24+24", "+repage",
                        "-colorspace", "Gray", "-depth", "8", "gray:-",
                    ],
                    timeout=10,
                )
                assert len(data) == 712 * 416, "unexpected capture dimensions"
                if data == previous:
                    rows = [data[i : i + 712] for i in range(0, len(data), 712)]
                    return [normalized_ink(rows[i : i + 52]) for i in range(0, 416, 52)]
                previous = data
            pytest.fail("text paint did not stabilize")

        def switch(name, direction):
            command = tmp_path / "command.tmp"
            command.write_text(json.dumps([name, direction]))
            command.replace(tmp_path / "command.json")
            assert wait_file(tmp_path / f"{name}.json", process) == direction
            return capture(name)

        baseline = capture("ltr")
        rtl = switch("rtl", "rtl")
        restored = switch("restored", "ltr")
        for index, (before, after, again) in enumerate(zip(baseline, rtl, restored, strict=True)):
            assert disagreement(before, again) <= 0.03, f"LTR restore changed row {index}"
            assert disagreement(before, after) <= 0.03, f"RTL changed glyph geometry in row {index}"
        close_window(window)
        assert process.wait(timeout=10) == 0
    finally:
        if process.poll() is None:
            process.terminate()
            process.wait(timeout=5)

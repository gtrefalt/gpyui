"""Real Windows keyboard/clipboard smoke on the installed candidate wheel.

Runs only on an isolated interactive Windows CI desktop. No mock input, direct
value edits in place of keyboard assertions, or clipboard/event normalization.
Screenshots are evidence for visual review, not automated shaping assertions.
"""

import asyncio
import ctypes
import importlib
import importlib.metadata
import json
import os
import platform
import subprocess
import sys
import tomllib
from ctypes import wintypes
from pathlib import Path
from typing import Any

import gpyui as ui

OUT = Path("artifacts/windows-text")
CF_UNICODETEXT = 13
VK_CONTROL, VK_SHIFT, VK_TAB, VK_HOME, VK_LEFT, VK_RIGHT, VK_X = 17, 16, 9, 36, 37, 39, 88
CARET_CASES = (
    ("1234", VK_RIGHT, 2, "12X34"),
    ("abc مرحبا", VK_RIGHT, 6, "abc مرXحبا"),
    ("سلام abc", VK_LEFT, 6, "سلام aXbc"),
    ("درود", VK_LEFT, 2, "درXود"),
)
WORDS = (
    ("arabic", "مرحبا"),
    ("hebrew", "שלום"),
    ("korean", "안녕하세요"),
    ("greek", "κάνεις"),
    ("english", "English"),
)


class Desktop:
    def __init__(self):
        if sys.platform != "win32":
            raise RuntimeError("requires an interactive Windows desktop")
        dll = ctypes.WinDLL
        self.user: Any = dll("user32", use_last_error=True)
        self.kernel: Any = dll("kernel32", use_last_error=True)
        self.user.GetForegroundWindow.restype = wintypes.HWND
        self.user.GetWindowThreadProcessId.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.DWORD)]
        self.user.GetClientRect.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.RECT)]
        self.user.ClientToScreen.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.POINT)]
        self.user.OpenClipboard.argtypes = [wintypes.HWND]
        self.user.GetClipboardData.argtypes = [wintypes.UINT]
        self.user.GetClipboardData.restype = wintypes.HANDLE
        self.user.SetClipboardData.argtypes = [wintypes.UINT, wintypes.HANDLE]
        self.user.SetClipboardData.restype = wintypes.HANDLE
        self.kernel.GlobalAlloc.argtypes = [wintypes.UINT, ctypes.c_size_t]
        self.kernel.GlobalAlloc.restype = wintypes.HGLOBAL
        self.kernel.GlobalLock.argtypes = [wintypes.HGLOBAL]
        self.kernel.GlobalLock.restype = ctypes.c_void_p
        self.kernel.GlobalUnlock.argtypes = [wintypes.HGLOBAL]
        self.kernel.GlobalFree.argtypes = [wintypes.HGLOBAL]
        self.kernel.GlobalFree.restype = wintypes.HGLOBAL
        self.grab: Any = importlib.import_module("PIL.ImageGrab").grab

    def foreground(self):
        hwnd = self.user.GetForegroundWindow()
        pid = wintypes.DWORD()
        self.user.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
        assert hwnd and pid.value == os.getpid(), ("CI desktop lost foreground", pid.value)
        return hwnd

    def key(self, vk, modifier=None):
        self.foreground()
        extended = 1 if vk in (VK_HOME, VK_LEFT, VK_RIGHT) else 0
        if modifier:
            self.user.keybd_event(modifier, 0, 0, 0)
        try:
            self.user.keybd_event(vk, 0, extended, 0)
            self.user.keybd_event(vk, 0, extended | 2, 0)
        finally:
            if modifier:
                self.user.keybd_event(modifier, 0, 2, 0)

    def click(self, x, y, *, double=False):
        self.foreground()
        assert self.user.SetCursorPos(x, y)
        for _ in range(2 if double else 1):
            self.user.mouse_event(2, 0, 0, 0, 0)
            self.user.mouse_event(4, 0, 0, 0, 0)

    async def clipboard(self, text=None):
        hwnd = self.foreground()
        for _ in range(30):
            if self.user.OpenClipboard(hwnd):
                break
            await asyncio.sleep(0.04)
        else:
            raise RuntimeError("could not open Windows clipboard")
        try:
            if text is None:
                handle = self.user.GetClipboardData(CF_UNICODETEXT)
                assert handle, "no Unicode text in clipboard"
                ptr = self.kernel.GlobalLock(handle)
                assert ptr
                try:
                    return ctypes.wstring_at(ptr)
                finally:
                    self.kernel.GlobalUnlock(handle)
            raw = (text + "\0").encode("utf-16-le")
            handle = self.kernel.GlobalAlloc(2, len(raw))  # movable; clipboard takes ownership
            assert handle
            try:
                ptr = self.kernel.GlobalLock(handle)
                assert ptr
                try:
                    ctypes.memmove(ptr, raw, len(raw))
                finally:
                    self.kernel.GlobalUnlock(handle)
                assert self.user.EmptyClipboard()
                assert self.user.SetClipboardData(CF_UNICODETEXT, handle)
                handle = None
            finally:
                if handle:
                    self.kernel.GlobalFree(handle)
            return None
        finally:
            self.user.CloseClipboard()

    def screenshot(self, name):
        hwnd = self.foreground()
        rect, origin = wintypes.RECT(), wintypes.POINT()
        assert self.user.GetClientRect(hwnd, ctypes.byref(rect))
        assert self.user.ClientToScreen(hwnd, ctypes.byref(origin))
        bounds = (origin.x, origin.y, origin.x + rect.right, origin.y + rect.bottom)
        image = self.grab(bbox=bounds, all_screens=True).convert("RGB")
        assert image.size == (rect.right, rect.bottom), (image.size, bounds)
        image.save(OUT / f"{name}.png")
        return image, bounds


def ink_point(blank, rendered):
    """Find a visible ink pixel changed from the blank, otherwise fail explicitly."""
    assert blank.size == rendered.size
    w, h = blank.size
    before, after = blank.load(), rendered.load()
    points = [
        (x, y) for y in range(4, h - 4) for x in range(4, w - 4) if sum(before[x, y]) - sum(after[x, y]) > 150
    ]
    assert points, "no new visible dark glyphs"
    x0, x1 = min(x for x, _ in points), max(x for x, _ in points)
    y0, y1 = min(y for _, y in points), max(y for _, y in points)
    assert x1 - x0 < w // 2 and y1 - y0 < 80, ("ambiguous ink region", x0, y0, x1, y1)
    return min(points, key=lambda pt: (pt[0] - (x0 + x1) / 2) ** 2 + (pt[1] - (y0 + y1) / 2) ** 2)


async def settle(app):
    await app.snapshot()
    await asyncio.sleep(0.5)


async def active(app, desktop):
    app.activate()
    for _ in range(30):
        await asyncio.sleep(0.1)
        try:
            desktop.foreground()
            return
        except AssertionError:
            pass
    desktop.foreground()


def run_input():
    desktop = Desktop()
    focused = asyncio.Event()
    editor = ui.TextInput("paste here", on_focus=lambda: focused.set()).style(full_width=True)
    completed = False

    async def started():
        nonlocal completed
        try:
            await active(app, desktop)
            await settle(app)
            desktop.screenshot("input-initial")
            if not focused.is_set():
                desktop.key(VK_TAB)
            await asyncio.wait_for(focused.wait(), 5)
            for text in ("12\n34", "12\r\n34", "12\r34"):
                await desktop.clipboard(text)
                assert await desktop.clipboard() == text
                desktop.key(65, VK_CONTROL)  # select all
                desktop.key(86, VK_CONTROL)  # paste
                await settle(app)
                actual = (await app.snapshot())[editor.id]["value"]
                assert actual == "12 34", (repr(text), repr(actual))
                print("paste", repr(text), repr(actual), flush=True)
            for initial, arrow, count, expected in CARET_CASES:
                editor.value = initial  # reset fixture, not an asserted edit
                await settle(app)
                desktop.key(VK_HOME)
                for _ in range(count):
                    desktop.key(arrow)
                    await asyncio.sleep(0.08)
                desktop.key(VK_X, VK_SHIFT)
                await settle(app)
                actual = (await app.snapshot())[editor.id]["value"]
                print("caret", repr(initial), repr(actual), flush=True)
                assert actual == expected, (initial, actual, expected)
            completed = True
        finally:
            try:
                desktop.screenshot("input-final")
            finally:
                app.close()

    app = ui.Application(
        editor, title="gpyui Windows text input", width=620, height=220, direction="rtl", on_start=started
    )
    app.run()
    assert completed and not app.errors, app.errors


def run_diff():
    desktop = Desktop()
    completed = False
    diff = ui.Diff(source=" \n", path="words.txt", header_visible=False, line_numbers=False).style(
        height=120, full_width=True
    )

    async def started():
        nonlocal diff, completed
        try:
            await active(app, desktop)
            await settle(app)
            blank, bounds = desktop.screenshot("diff-blank")
            for label, word in WORDS:
                diff.dispose()
                suffix = "\u037e" if label == "greek" else ""
                diff = ui.Diff(
                    source=word + suffix + "\n", path="words.txt", header_visible=False, line_numbers=False
                ).style(height=120, full_width=True)
                app.add(diff)
                await settle(app)
                image, current = desktop.screenshot(f"diff-{label}")
                assert current == bounds
                x, y = ink_point(blank, image)
                await desktop.clipboard("sentinel: not copied")
                assert await desktop.clipboard() == "sentinel: not copied"
                desktop.click(bounds[0] + x, bounds[1] + y, double=True)
                await asyncio.sleep(0.15)
                desktop.key(67, VK_CONTROL)
                await asyncio.sleep(0.3)
                actual = await desktop.clipboard()
                desktop.screenshot(f"diff-{label}-selected")
                print("clipboard", label, (x, y), repr(actual), flush=True)
                assert actual == word, (label, actual, word)
            completed = True
        finally:
            app.close()

    app = ui.Application(
        diff, title="gpyui Windows Diff clipboard", width=620, height=210, direction="ltr", on_start=started
    )
    app.run()
    assert completed and not app.errors, app.errors


def run_dashboard(direction):
    # Equivalent to the reporter's issue #29 dashboard, plus a mixed-script label.
    desktop = Desktop()
    completed = False

    async def started():
        nonlocal completed
        try:
            await active(app, desktop)
            await settle(app)
            assert (await app.window_snapshot())["direction"] == direction
            desktop.screenshot(f"dashboard-{direction}")
            completed = True
        finally:
            app.close()

    app = ui.Application(title="داشبورد مدیریت", direction=direction, width=900, height=600, on_start=started)
    with app, ui.Column():
        ui.Label("داشبورد مدیریت")
        ui.Label(f"نسخه GPUI {importlib.metadata.version('gpyui')} — ۱۲۰ — می‌روم — السَّلَامُ")
        with ui.Row():
            ui.Sidebar(items=["داشبورد", "کاربران", "گزارشات", "تنظیمات"])
            with ui.Column():
                with ui.Row():
                    for label, value in (
                        ("کاربران فعال", "120"),
                        ("سفارش جدید", "45"),
                        ("پیشرفت پروژه", "85%"),
                    ):
                        with ui.GroupBox(title=label):
                            ui.Label(value)
                with ui.GroupBox(title="پیشرفت کل سیستم"):
                    ui.Progress(value=85)
                with ui.Row():
                    ui.Button("افزودن کاربر")
                    ui.Button("گزارش روزانه")
    app.run()
    assert completed and not app.errors, app.errors


def run_components():
    """Exercise three native mount/dispose cycles; not a memory-leak measurement."""
    desktop = Desktop()
    completed = False
    ordinary = "# Preview\n\nNormal **bold** and `code` text."
    nested = (
        "**Before**\n\n" + "> " * 120 + "leaf\n\n**After**",
        "**Before**\n\n" + "- " * 80 + "leaf\n\n**After**",
    )

    async def started():
        nonlocal completed
        try:
            await active(app, desktop)
            for cycle in range(3):
                table = ui.Table(
                    columns=["Name", "Value"], rows=[["Alpha", "10"], ["Beta", "20"]], value=1
                ).style(height=124, full_width=True)
                tree = ui.Tree([{"id": "a", "text": "Alpha"}, {"id": "b", "text": "Beta"}], value="a").style(
                    height=92, full_width=True
                )
                markdown = ui.Markdown(ordinary).style(height=170, full_width=True)
                panel = ui.Column([table, tree, markdown]).style(gap=8, full_width=True)
                app.add(panel)
                await settle(app)
                state = await app.snapshot()
                assert all(state[c.id]["displayed"] for c in (table, tree, markdown))
                assert state[table.id]["value"] == 1
                assert state[tree.id]["value"] == "a"
                assert state[markdown.id]["text"] == ordinary
                if cycle == 0:
                    desktop.screenshot("components-ordinary")
                tree.value = "b"
                table.value = 0
                for index, source in enumerate(nested):
                    markdown.text = source
                    await settle(app)
                    state = await app.snapshot()
                    assert state[tree.id]["value"] == "b"
                    assert state[table.id]["value"] == 0
                    assert state[markdown.id]["text"] == source
                    assert state[markdown.id]["displayed"]
                    if cycle == 0:
                        desktop.screenshot(f"components-nested-{index}")
                ids = {c.id for c in (panel, table, tree, markdown)}
                panel.dispose()
                await settle(app)
                assert not ids.intersection(await app.snapshot())
                print("components mounted, updated, rendered and disposed", cycle + 1, flush=True)
            completed = True
        finally:
            app.close()

    app = ui.Application(
        ui.Label("Native component lifecycle"),
        title="gpyui native components",
        width=900,
        height=600,
        on_start=started,
    )
    app.run()
    assert completed and not app.errors, app.errors


def verify_candidate():
    """Compare the installed extension with the checked-out dependency pins."""
    root = Path(__file__).resolve().parents[1]
    manifest = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))
    metadata = tomllib.loads((root / "pyproject.toml").read_text(encoding="utf-8"))
    locked = tomllib.loads((root / "Cargo.lock").read_text(encoding="utf-8"))["package"]
    gpui = [package for package in locked if package["name"] == "gpui"]
    kit = [package for package in locked if package["name"] == "gpui-kit"]
    assert len(gpui) == len(kit) == 1, (gpui, kit)
    revision = manifest["dependencies"]["gpui-kit"]["rev"]
    assert kit[0]["source"].endswith("#" + revision)
    assert manifest["dependencies"]["reqwest_client"]["rev"] == revision
    core = importlib.import_module("gpyui._core")
    expected = {
        "version": metadata["project"]["version"],
        "gpui_version": gpui[0]["version"],
        "kit_revision": revision,
    }
    actual = {
        "version": importlib.metadata.version("gpyui"),
        "gpui_version": core.GPUI_VERSION,
        "kit_revision": core.GPUI_KIT_REVISION,
    }
    paths = {"gpyui": str(ui.__file__), "extension": str(core.__file__)}
    evidence = {
        "platform": platform.platform(),
        "python": sys.version,
        "paths": paths,
        "expected": expected,
        "actual": actual,
    }
    (OUT / "identity.json").write_text(json.dumps(evidence, indent=2), encoding="utf-8")
    print(json.dumps(evidence, indent=2), flush=True)
    for path in paths.values():
        assert Path(path).resolve().is_relative_to(Path(sys.prefix).resolve()), path
    assert actual == expected, (actual, expected)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    if len(sys.argv) == 1:
        assert sys.platform == "win32", "requires Windows"
        verify_candidate()
        failed = []
        for mode in ("rtl", "ltr", "input", "diff", "components"):
            with (OUT / f"{mode}.log").open("w", encoding="utf-8") as log:
                try:
                    result = subprocess.run(
                        [sys.executable, "-X", "faulthandler", __file__, mode],
                        stdout=log,
                        stderr=subprocess.STDOUT,
                        timeout=90,
                        env={**os.environ, "PYTHONUTF8": "1"},
                    )
                    if result.returncode:
                        failed.append(mode)
                except subprocess.TimeoutExpired:
                    failed.append(mode)
            print((OUT / f"{mode}.log").read_text(encoding="utf-8", errors="replace"), flush=True)
        assert not failed, failed
    elif sys.argv[1] == "input":
        run_input()
    elif sys.argv[1] == "diff":
        run_diff()
    elif sys.argv[1] == "components":
        run_components()
    else:
        run_dashboard(sys.argv[1])


if __name__ == "__main__":
    main()

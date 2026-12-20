"""Launch a real window and verify queued updates, native input state and shutdown."""

import asyncio
import json
import threading
from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from queue import SimpleQueue

from image_helpers import animated_gif, png

from gpyui import (
    Application,
    Button,
    Carousel,
    Column,
    Command,
    Dialog,
    DropdownMenu,
    Field,
    Form,
    Image,
    Label,
    Menu,
    MenuSeparator,
    Sheet,
    State,
    TextInput,
    Theme,
)

message = State("Starting")
observed = {}


@contextmanager
def hosted_image():
    data = png(width=17, height=11)
    retry_ready = threading.Event()
    retry_responses = SimpleQueue()

    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            if self.path == "/retry.png":
                status = 200 if retry_ready.is_set() else 503
                retry_responses.put(status)
                if status == 503:
                    self.send_error(status)
                    return
            elif self.path != "/preview.png":
                self.send_error(404)
                return
            self.send_response(200)
            self.send_header("Content-Type", "image/png")
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)

    with ThreadingHTTPServer(("127.0.0.1", 0), Handler) as server:
        worker = threading.Thread(target=server.serve_forever, daemon=True)
        worker.start()
        try:
            yield f"http://127.0.0.1:{server.server_port}", retry_ready, retry_responses
        finally:
            server.shutdown()
            worker.join()


async def started():
    await asyncio.sleep(0.3)  # Allow the native window to present its first frames.
    window = await app.window_snapshot()
    assert window["title"] == "gpyui installed wheel smoke test" and window["resizable"] is True
    app.title = "gpyui native window smoke"
    app.resize(app.width + 16, app.height + 16)
    for _ in range(50):
        window = await app.window_snapshot()
        if (window["width"], window["height"]) == (app.width, app.height):
            break
        await asyncio.sleep(0.02)
    assert window["title"] == app.title
    assert (window["width"], window["height"]) == (app.width, app.height)
    initial = await app.snapshot()
    assert initial[label.id]["text"] == "Starting"
    with app.batch():
        field.value = "Wheel test"
        message.value = "Updated from Python"
        button.disabled = True
    state = await app.snapshot()
    assert state[field.id]["value"] == "Wheel test"
    assert state[label.id]["text"] == "Updated from Python"
    assert state[button.id]["disabled"] is True
    # Run these structural/state checks on every released platform and architecture.
    with app.batch():
        extra = TextInput("Dynamic native input")
        panel.insert(0, extra)
        panel.children = tuple(reversed(panel.children))
        field.visible = False
    state = await app.snapshot()
    assert state[extra.id]["value"] == "Dynamic native input"
    assert state[field.id]["displayed"] is False
    assert state[field.id]["value"] == "Wheel test"
    with app.batch():
        panel.remove(field)
        app.add(field)
        field.visible = True
    state = await app.snapshot()
    assert state[field.id]["attached"] is True and state[field.id]["displayed"] is True
    assert state[field.id]["value"] == "Wheel test"
    panel.clear()
    state = await app.snapshot()
    assert state[extra.id]["attached"] is False
    assert state[label.id]["text"] == "Updated from Python"
    panel.add(label)
    extra.dispose()
    state = await app.snapshot()
    assert extra.id not in state
    assert state[label.id]["displayed"] is True
    # Stateful container bounds and open overlay content also follow child updates.
    last = Label("Last page")
    carousel = Carousel(value=1, children=[Label("First page"), last])
    app.add(carousel)
    state = await app.snapshot()
    assert state[carousel.id]["value"] == 1
    last.visible = False
    state = await app.snapshot()
    assert state[carousel.id]["value"] == 0
    carousel.clear()
    assert (await app.snapshot())[carousel.id]["value"] == 0
    carousel.dispose()
    for cls in (Dialog, Sheet):
        overlay = cls("Dynamic content", children=[Label("Original")])
        app.add(overlay)
        overlay.open()
        await app.snapshot()
        await asyncio.sleep(0.1)
        replacement = Button("Added while open")
        overlay.children = [replacement]
        state = await app.snapshot()
        assert state[overlay.id]["children"] == [replacement.id]
        assert state[replacement.id]["displayed"] is True
        await asyncio.sleep(0.1)
        overlay.visible = False
        state = await app.snapshot()
        assert state[replacement.id]["displayed"] is False
        overlay.visible = True
        await app.snapshot()
        overlay.dispose()
        state = await app.snapshot()
        assert overlay.id not in state and replacement.id not in state
    # Shared commands and queued callbacks are exercised by installed wheels on
    # every release platform, including the macOS system application menu path.
    completed = asyncio.Event()
    calls = []

    async def save(event):
        assert event.sender is action and event.name == "command"
        calls.append(field.value)
        label.text = "Saved by command"
        completed.set()

    action = Command("Save", save, shortcut="mod+s")
    with app.batch():
        app.add_command(action)
        action_button = Button(command=action)
        dropdown = DropdownMenu("More", [action, MenuSeparator(), Menu("Nested", [action])])
        app.add(action_button, dropdown)
        field.context_menu([action], native=True)
        app.menus = [Menu("File", [action])]
    action.execute()
    await asyncio.wait_for(completed.wait(), 5)
    state = await app.snapshot()
    assert calls == ["Wheel test"] and state[label.id]["text"] == "Saved by command"
    with app.batch():
        action.enabled = False
        action.checked = True
        dropdown.items = [action]
    action.execute()  # Disabled commands do not queue another callback.
    state = await app.snapshot()
    assert state[action.id]["enabled"] is False and state[action.id]["checked"] is True
    assert state[action_button.id]["disabled"] is True
    assert len(calls) == 1
    action.enabled = True
    app.menus = []
    await app.snapshot()
    # Real Kit Form/Field and Python async validation on every release platform.
    saved_values = []

    async def validate_name(value):
        await asyncio.sleep(0.01)
        return None if len(value) >= 3 else "Use at least three characters."

    async def submit_settings(values):
        await asyncio.sleep(0.01)
        saved_values.append(values)

    name_editor = TextInput("A")
    name_field = Field(
        "Name",
        name="name",
        control=name_editor,
        required=True,
        help="Display name",
        validators=[validate_name],
    )
    settings_form = Form(on_submit=submit_settings, children=[name_field])
    submit_button = Button(command=settings_form.submit_command)
    app.add(settings_form, submit_button)
    assert not await settings_form.submit()
    state = await app.snapshot()
    assert state[name_editor.id]["value"] == "A"
    assert state[name_field.id]["error"] == "Use at least three characters."
    assert not saved_values
    name_editor.value = "Ada"
    assert await settings_form.submit()
    assert saved_values == [{"name": "Ada"}]
    state = await app.snapshot()
    assert state[name_field.id]["error"] == "" and state[submit_button.id]["disabled"] is False
    settings_form.dispose()
    submit_button.dispose()
    await app.snapshot()
    image_loaded = asyncio.Event()
    image_failed = asyncio.Event()
    image_results = []

    async def loaded_image(event):
        image_results.append(event.value)
        image_loaded.set()

    preview = Image(png(), on_load=loaded_image, on_error=lambda: image_failed.set()).style(
        width=60, height=30
    )
    app.add(preview)
    await asyncio.wait_for(image_loaded.wait(), 10)
    assert image_results[-1] == {"width": 200, "height": 100, "frames": 1}
    image_loaded.clear()
    preview.source = animated_gif()
    await asyncio.wait_for(image_loaded.wait(), 10)
    assert image_results[-1]["frames"] == 2
    image_loaded.clear()
    with hosted_image() as (url, retry_ready, retry_responses):
        preview.source = f"{url}/preview.png"
        await asyncio.wait_for(image_loaded.wait(), 10)
        assert image_results[-1] == {"width": 17, "height": 11, "frames": 1}

        retry_loaded = asyncio.Event()
        retry_failed = asyncio.Event()
        retry_results = []

        def loaded_retry(event):
            retry_results.append(event.value)
            retry_loaded.set()

        retry = Image(f"{url}/retry.png", on_load=loaded_retry, on_error=lambda: retry_failed.set()).style(
            width=60, height=30
        )
        app.add(retry)
        await asyncio.wait_for(retry_failed.wait(), 10)
        assert retry_responses.get_nowait() == 503
        assert not retry_results
        assert (await app.snapshot())[retry.id]["image"]["status"] == "error"

        retry_ready.set()
        retry.reload()
        await asyncio.wait_for(retry_loaded.wait(), 10)
        assert retry_responses.get_nowait() == 200
        assert retry_results == [{"width": 17, "height": 11, "frames": 1}]
        assert (await app.snapshot())[retry.id]["image"]["status"] == "loaded"
        retry.dispose()
        assert retry.id not in await app.snapshot()
    image_failed.clear()
    preview.source = b"invalid image"
    await asyncio.wait_for(image_failed.wait(), 10)
    assert (await app.snapshot())[preview.id]["image"]["status"] == "error"
    image_loaded.clear()
    preview.source = png()
    await asyncio.wait_for(image_loaded.wait(), 10)
    image_loaded.clear()
    preview.reload()
    await asyncio.wait_for(image_loaded.wait(), 10)
    preview.dispose()
    assert preview.id not in await app.snapshot()
    # Exercise real preset application and Kit/Base consistency on every OS.
    for preset in ("macos", "windows", "shadcn-zinc", "shadcn-blue"):
        for mode in ("light", "dark"):
            app.theme = Theme(preset, mode=mode)
            applied = await app.theme_snapshot()
            expected_name = f"macOS Classic {mode.title()}" if preset == "macos" else preset
            assert applied["name"] == expected_name and applied["mode"] == mode
            assert applied["colors"]["button_primary"] == applied["colors"]["primary"]
            assert applied["base"]["primary"] == applied["colors"]["primary"]
            assert applied["base"]["radius"] == applied["radius"]
            if preset == "macos":
                assert applied["shadow"] is False
                assert applied["font_size"] == 16 and applied["radius"] == 6
            elif preset == "windows":
                assert applied["colors"]["switch_checked"] == applied["colors"]["primary"]
                assert applied["colors"]["slider_thumb"] == applied["colors"]["primary"]
            assert (await app.snapshot())[field.id]["value"] == "Wheel test"
            await asyncio.sleep(0.04)  # Present themed components on each target.
    app.theme = Theme(
        "windows",
        mode="dark",
        radius=9,
        shadow=False,
        colors={"primary": "#7c3aed", "primary_foreground": "#ffffff"},
    )
    applied = await app.theme_snapshot()
    assert applied["radius"] == 9 and applied["shadow"] is False
    app.theme = "light"
    applied = await app.theme_snapshot()
    assert applied["radius"] == 6 and applied["shadow"] is True and applied["font_size"] == 16
    observed.update(state)
    await asyncio.sleep(0.3)
    app.close()


app = Application(title="gpyui installed wheel smoke test", on_start=started)
with app, Column() as panel:
    Label("Name")
    field = TextInput(placeholder="Enter a name")
    label = Label().bind_text(message)
    button = Button("Greet")

app.run()
assert observed, "The native startup callback did not finish"
assert not app.errors, app.errors
assert not any(t.name == "gpyui-asyncio" for t in threading.enumerate())
Path("artifacts").mkdir(exist_ok=True)
Path("artifacts/native-smoke.json").write_text(json.dumps(observed))
print(
    "Native window, dynamic children, visibility, retained input state, shared commands, menus, forms/validation, native themes, asyncio and shutdown verified."
)

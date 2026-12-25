"""Optional browser integration test. Run with Playwright and Chromium installed."""

import json
import os
import subprocess
import threading
from contextlib import contextmanager
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from zipfile import ZipFile

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "target" / "browser-test"
URL_PATH = "/siberian-shred/"
SAVE = f"shred.1.{URL_PATH}"


class Handler(SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=ROOT / "docs", **kwargs)

    def translate_path(self, path):
        if not path.startswith(URL_PATH):
            return str(ROOT / "target" / "__missing__")
        return super().translate_path("/" + path[len(URL_PATH) :])

    def log_message(self, *_):
        pass


@contextmanager
def serve():
    with ThreadingHTTPServer(("127.0.0.1", 0), Handler) as server:
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            yield f"http://127.0.0.1:{server.server_port}{URL_PATH}"
        finally:
            server.shutdown()
            thread.join()


# Advance the host clock exactly one input sample at a time. Miniquad reads
# the previous frame's duration. Warm up at the same 100 ms cadence.
CLOCK = """
// Observe the sounds emitted by the game as a check on touch actions.
window.cues = [];
window.decoded = 0;
const decode = AudioContext.prototype.decodeAudioData;
AudioContext.prototype.decodeAudioData = function(data, success, failure) {
  return decode.call(this, data, clip => {
    if (clip.duration > 0) window.decoded++;
    success(clip);
  }, failure);
};
const instantiate = WebAssembly.instantiate;
WebAssembly.instantiate = (module, imports) => {
  const play = imports.env.shred_play;
  imports.env.shred_play = (...args) => {
    window.cues.push(args[0]);
    return play(...args);
  };
  return instantiate(module, imports);
};
let time = 1000000, nextId = 0;
const frames = new Map();
window.readyToStep = () => frames.size > 0 && !!window.wasm_exports;
Date.now = () => time;
window.requestAnimationFrame = callback => {
  frames.set(++nextId,callback); return nextId;
};
window.cancelAnimationFrame = id => frames.delete(id);
window.step = (n = 1) => {
  for(let i=0; i<n; i++) {
    time += 100;
    const pending = Array.from(frames.values());
    frames.clear();
    for (const fn of pending) fn(time);
  }
};
const get = HTMLCanvasElement.prototype.getContext;
HTMLCanvasElement.prototype.getContext = function(type, args) {
  return get.call(this,type,{...args,preserveDrawingBuffer:true});
};
window.replay = samples => {
  for (const keys of samples) {
    const codes = ['KeyA','KeyD','Space','KeyJ','KeyR','KeyV'];
    for(let b = 0; b < codes.length; b++) {
      if ((keys ^ (window.pressed || 0)) & (1<<b)) {
        const event = keys & (1<<b) ? 'keydown' : 'keyup';
        canvas.dispatchEvent(new KeyboardEvent(event, {code:codes[b], bubbles:true}));
      }
    }
    window.pressed = keys;
    step();
  }
};
"""


def open_game(browser, url, errors, width=800, height=450, mobile=False):
    page = browser.new_page(
        viewport={"width": width, "height": height},
        is_mobile=mobile,
        has_touch=mobile,
        device_scale_factor=2 if mobile else 1,
    )
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("console", lambda e: errors.append(e.text) if e.type == "error" else None)
    page.on(
        "response",
        lambda r: (
            errors.append(str(r.status) + " " + r.url) if r.status >= 400 else None
        ),
    )
    if url.startswith("file:"):
        page.context.set_offline(True)
        page.on(
            "request",
            lambda r: (
                errors.append("Offline request: " + r.url)
                if r.url.startswith("http")
                else None
            ),
        )
    page.add_init_script(CLOCK)
    page.goto(url)
    page.wait_for_function("window.readyToStep()", polling=40, timeout=10000)
    page.evaluate("step(3)")
    assert page.locator("#boot").count() == 0
    page.wait_for_function("window.decoded === 9", polling=50, timeout=12000)
    return page


def packages(browser, errors):
    with ZipFile(ROOT / "target/siberian-shred-web.zip") as archive:
        assert archive.testzip() is None
        manifest = json.loads(archive.read("manifest.webmanifest"))
        assert manifest["start_url"] == "./"
        for item in manifest["icons"]:
            assert item["src"].removeprefix("./") in archive.namelist()
        assert ".nojekyll" in archive.namelist()
        for name in archive.namelist():
            assert archive.read(name) == (ROOT / "docs" / name).read_bytes()

    page = open_game(browser, (ROOT / "target/siberian-shred.html").as_uri(), errors)
    press(page, "Enter")
    page.evaluate("step(52)")
    press(page, "v")
    page.evaluate("step(2)")
    assert 5 in page.evaluate("window.cues")
    picture(page, "offline")
    page.close()


def press(page, key):
    page.keyboard.press(key)
    page.evaluate("step()")


def picture(page, name):
    page.screenshot(path=OUT / (name + ".png"))
    assert page.evaluate("gl.getError()") == 0


def profile(page):
    raw = page.evaluate("key => localStorage.getItem(key)", SAVE)
    return json.loads(raw) if raw else [0] * 8


def keyboard(browser, url, errors):
    page = open_game(browser, url, errors)
    picture(page, "menu")
    press(page, "h")
    page.evaluate("step()")
    picture(page, "guide")
    press(page, "Escape")
    for index, course in enumerate(("Sayan", "Altai", "Ural")):
        if index:
            press(page, "ArrowRight")
        assert profile(page)[0] == index
        press(page, "Enter")
        values = [int(n) for n in (OUT / (course + ".txt")).read_text().splitlines()]
        start = 0
        for frame in [
            2,
            11,
            15,
            19,
            25,
            32,
            37,
            46,
            57,
            75,
            87,
            94,
            97,
            101,
            106,
            122,
            167,
            len(values) - 5,
            len(values),
        ]:
            page.evaluate("v => replay(v)", values[start:frame])
            if not index or frame in (2, 46, 97, 167, len(values) - 5):
                picture(page, f"{course}-{frame:04}")
            start = frame
        page.evaluate("replay([0]); step(13)")
        picture(page, f"{course}-end")
        record = profile(page)[2 + index * 2 : 4 + index * 2]
        print(course, "score and finish time (ms)", record, flush=True)
        native = [int(n) for n in (OUT / (course + ".result")).read_text().split()]
        assert record == native, (course, record, native)
        press(page, "Escape")
    saved = profile(page)
    page.reload()
    page.wait_for_function("window.readyToStep()", polling=40, timeout=10000)
    page.evaluate("step(3)")
    assert profile(page) == saved
    picture(page, "saved")
    page.close()


def mouse(browser, url, errors):
    page = open_game(browser, url, errors)

    def click(x, y, button="left"):
        page.mouse.click(x, y, button=button)
        page.evaluate("step(2)")

    press(page, "m")
    assert profile(page)[1] == 1
    press(page, "m")
    press(page, "n")
    assert profile(page)[1] == 2
    press(page, "n")
    assert profile(page)[1] == 0
    click(175, 308)
    page.evaluate("step(5)")
    click(712, 403)
    page.evaluate("step(4)")
    click(770, 28)
    picture(page, "mouse-pause")
    assert 3 not in page.evaluate("window.cues"), "Clicking pause fired a shot"
    click(400, 201)
    page.evaluate("step(5)")
    click(405, 198, "right")
    assert 5 in page.evaluate("window.cues")
    page.evaluate("step(8)")
    click(402, 194)
    assert 3 in page.evaluate("window.cues")
    # Restart from pause, launch off the centre ramp, then coast to a wipeout.
    press(page, "Escape")
    click(400, 258)
    assert page.evaluate("window.cues.filter(n=>n===2).length") == 2
    page.evaluate("step(5)")
    click(712, 403)
    page.evaluate("step(8)")
    page.mouse.down()
    page.evaluate("step(14)")
    page.mouse.up()
    page.evaluate("step(22)")
    page.keyboard.down("Space")
    page.keyboard.down("w")
    for index in range(8):
        page.evaluate("step(3)")
        picture(page, "flip-" + str(index))
    page.keyboard.up("Space")
    page.keyboard.up("w")
    page.evaluate("step(270)")
    picture(page, "wipeout")
    assert profile(page)[2] > 0 and profile(page)[3] == 0
    click(400, 327)
    assert page.evaluate("window.cues.filter(n=>n===2).length") == 3
    page.close()


def touch(browser, url, errors):
    page = open_game(browser, url, errors, 393, 852, True)
    picture(page, "phone-title")

    def tap(x, y):
        page.touchscreen.tap(x, y)
        page.evaluate("step(2)")

    # Course arrows, guide, launch, and cutscene skip.
    tap(335, 548)
    assert profile(page)[0] == 1
    tap(56, 548)
    assert profile(page)[0] == 0
    tap(192, 710)
    picture(page, "phone-guide")
    tap(194, 660)
    tap(194, 629)
    page.evaluate("step(9)")
    picture(page, "phone-drop")
    assert 2 in page.evaluate("window.cues")
    tap(338, 805)
    page.evaluate("step(14)")
    picture(page, "phone-ride")

    # Real multi-contact touch events, with no emulated mouse presses.
    cdp = page.context.new_cdp_session(page)
    cdp.send(
        "Input.dispatchTouchEvent",
        {
            "type": "touchStart",
            "touchPoints": [
                {"x": 48, "y": 799, "id": 1},
                {"x": 335, "y": 798, "id": 2},
            ],
        },
    )
    page.evaluate("step(5)")
    picture(page, "phone-carve-fire")
    assert page.evaluate("window.cues.filter(n=>n===3).length") >= 3
    cdp.send("Input.dispatchTouchEvent", {"type": "touchEnd", "touchPoints": []})
    page.evaluate("step(1)")
    tap(332, 725)
    assert 5 in page.evaluate("window.cues")
    picture(page, "phone-drink")
    tap(260, 800)
    picture(page, "phone-jump")
    tap(361, 32)
    picture(page, "phone-pause")
    page.set_viewport_size({"width": 844, "height": 390})
    page.evaluate("window.onresize(); step(2)")
    picture(page, "landscape-pause")
    tap(422, 174)
    page.evaluate("step(3)")
    picture(page, "landscape-ride")
    page.evaluate("window.dispatchEvent(new Event('blur')); step(2)")
    picture(page, "landscape-blur")
    tap(427, 315)
    picture(page, "landscape-title")
    tap(260, 224)
    assert profile(page)[0] == 1
    page.close()


if __name__ == "__main__":
    OUT.mkdir(exist_ok=True, parents=True)
    subprocess.run(
        ["cargo", "test", "--locked", "all_courses_have_a_playable_route"],
        cwd=ROOT,
        env=dict(os.environ, SHRED_REPLAY_DIR=str(OUT)),
        check=True,
    )
    errors = []
    with serve() as url, sync_playwright() as p:
        browser = p.chromium.launch(
            executable_path=os.getenv("CHROMIUM"),
            args=["--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"],
        )
        packages(browser, errors)
        touch(browser, url, errors)
        if not os.getenv("TOUCH_ONLY"):
            mouse(browser, url, errors)
            keyboard(browser, url, errors)
        browser.close()
    assert not errors, errors[:10]
    print("Browser checks passed. Screenshots in", OUT)

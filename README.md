# Siberian Shred

[**Play Siberian Shred on desktop or mobile**](https://wiltaylor.github.io/siberian-shred/)

Russia, 1986. Two Soviet soldiers throw you out of a helicopter with a snowboard, an AK‑47 and two bottles of vodka. Carve down the mountain, fight off charging bears and land a 1080° before the finish.

<img src="assets/gameplay.jpg" width="78%" alt="A frontflip 1080 over the first log on Sayan Pass"> <img src="assets/phone.jpg" width="20%" alt="Touch controls during a vodka boost on a phone">

## Play

Run this from the project folder with [just](https://github.com/casey/just) and a recent stable Rust toolchain installed.

```sh
just run
```

The first launch compiles the desktop game. Cargo downloads the locked dependencies. The executable embeds its art, fonts, soundtrack and effects. On Linux you need OpenGL, X11 or XWayland, and the ALSA development files (`alsa-lib` on Arch, `libasound2-dev` on Debian and Ubuntu). Use `SHRED_SILENT=1 just run` to skip the audio device.

To play the included browser build, run `just serve` with Python 3 installed and open [localhost on port 8080](http://127.0.0.1:8080/). Use `just serve 9000` to change the port. The multi-file site in `docs/` needs an HTTP server.

For an offline copy, run `just web` and open `target/siberian-shred.html` directly in a WebGL browser. That file embeds the whole game.

## Controls

| Action | Desktop | Touch |
| --- | --- | --- |
| Select a mountain | A / D or ← / → | Arrows next to the course |
| Start or skip the drop | Enter or Space | Start Run, then tap to skip |
| Carve | A / D or ← / → | Left and right arrows |
| Tuck or brake | W / S or ↑ / ↓ | Up and down arrows |
| Jump and spin | Space | Jump button |
| Fire the AK‑47 | Hold J or left mouse | Hold the red crosshair |
| Reload | R or empty the magazine | Automatic at empty |
| Drink vodka | V or right mouse | Bottle button |
| Pause and resume | P or Esc | Pause, then Resume |
| See controls | H from the menu or pause screen | How to Play |
| Toggle music, sound, fullscreen | N, M, F | Menu or pause icons where available |

**On phones**, use either orientation. Steer with your left thumb and fire, jump or drink with your right. You can hold more than one button. A browser tab losing focus pauses the run. The site includes a home-screen icon and a fullscreen manifest for browsers that support them.

**On desktop**, use R to restart or Q to return to the menu from pause or results. Enter also starts another run from results.

## Riding tips

* The red brackets lock onto a nearby bear. Three hits bring it down. Fire in short bursts to save rounds. Another option is to clear the bear with a well-timed jump.
* Follow the stars and carve into the bends. The board drifts wide if you coast. Every five scoring actions raise the multiplier up to 5×. A hit breaks the streak and costs a heart. Avoid lingering on the banks.
* Line up with a striped ramp. It launches you automatically. Hold jump through takeoff and the whole flight for a 1080°. Press tuck or brake on takeoff for a frontflip or backflip. You can combine either with a spin.
* A bottle grants four seconds of speed and protection. The rider lowers the rifle for the first 0.7 seconds. You can carry three bottles.
* The blue gates every 600 m restore one missing heart or award 500 points if you still have all four. The finish rewards surviving hearts and fast times.

| Run | Length | Conditions |
| --- | --- | --- |
| Sayan Pass | 1.8 km | Easy · morning light |
| Altai Ridge | 2.4 km | Hard · sunset |
| Polar Urals | 3.0 km | Expert · aurora |

Scores and fastest finishes are saved separately per course. The browser uses local storage for this site. The desktop game saves to `siberian-shred/records.txt` under `XDG_DATA_HOME`, `LOCALAPPDATA` or `~/.local/share`. The game works without storage.

## GitHub Pages

This repository publishes the `docs/` folder on `main`. After changing the game, run `just web` and include the updated `docs/` files in your commit.

The prebuilt [docs](docs/) folder contains the whole site, including the WASM binary. It uses relative URLs, so it works at a repository subpath. No running game server, package manager or CDN is required.

To publish your own copy, follow these steps.

1. Commit and push the project including `docs/` and `docs/.nojekyll`.
2. In the repository, open **Settings → Pages**. Under **Build and deployment**, select **Deploy from a branch**.
3. Choose the branch containing the build, select **/docs** and save. Open the URL shown by GitHub Pages after deployment.

GitHub also supports serving the root of a branch. For that layout, extract the **contents** of the web ZIP at the branch root. See [GitHub's publishing source instructions](https://docs.github.com/en/pages/getting-started-with-github-pages/configuring-a-publishing-source-for-your-github-pages-site).

### Rebuild the site

Install Rust through rustup and use Python 3. From the project folder, run

```sh
just web
```

This installs the `wasm32-unknown-unknown` target, compiles a release build, updates `docs/` and creates `target/siberian-shred-web.zip` and `target/siberian-shred.html`. The alias `just wasm` runs the same build. Use `just play-web` to rebuild and serve locally in one step.

## Development

* `src/run.rs` runs the game at a fixed 120 Hz. `src/course.rs` defines the terrain, objects and encounters.
* `src/render/` draws the 3D world and articulated characters with Macroquad. `src/ui/` handles menus and the HUD.
* `web/` contains the browser host, Web Audio bridge and Miniquad runtime. Edit the source here. `tools/package.py` copies it to `docs/`.
* [Art notes](assets/art/README.md) describe the original paintings and lettering. The original synth-rock music and effects were generated with Sound. Desktop uses Ogg Vorbis and the browser uses MP3. Third-party notices are in [licenses](licenses/).

Run `just check` with rustfmt, Clippy and the WebAssembly target installed to exercise the simulation and lint both targets. To also replay all three courses in a browser, rebuild with `just web`, then use a Python environment with Playwright and Chromium installed.

```sh
python3 -m pip install playwright
python3 -m playwright install chromium
python3 tools/test_web.py
```

The browser test checks the ZIP, boots the standalone file offline, serves the site under a project subpath, compares finish times and scores against the Rust simulation, and exercises multi-touch and mouse input. Screenshots go to `target/browser-test/`. Set `CHROMIUM` to use an existing Chromium executable.

"""Build the Pages directory, upload ZIP and a self-contained browser game."""

from base64 import b64encode
from html import escape
from pathlib import Path
from shutil import copyfile
from zipfile import ZIP_DEFLATED, ZipFile

root = Path(__file__).resolve().parents[1]
site = root / "docs"
site.mkdir(exist_ok=True)
sources = {
    "index.html": root / "web/index.html",
    "gl.js": root / "web/gl.js",
    "game.js": root / "web/game.js",
    "favicon.svg": root / "web/favicon.svg",
    "manifest.webmanifest": root / "web/manifest.webmanifest",
    "app-192.png": root / "web/app-192.png",
    "app-512.png": root / "web/app-512.png",
    "siberian-shred.wasm": root
    / "target/wasm32-unknown-unknown/release/siberian-shred.wasm",
}
for name, path in sources.items():
    copyfile(path, site / name)
(site / ".nojekyll").touch()
(site / "licenses.txt").write_text(
    "\n\n".join(
        file.read_text(encoding="utf-8")
        for file in sorted((root / "licenses").glob("*.txt"))
    ),
    encoding="utf-8",
)
with ZipFile(root / "target/siberian-shred-web.zip", "w", ZIP_DEFLATED) as archive:
    for name in [*sources, ".nojekyll", "licenses.txt"]:
        archive.write(site / name, name)
print("GitHub Pages site in docs/ and archive in target/siberian-shred-web.zip")


# A local HTML file can't fetch a sibling WASM file in most browsers. Embed
# the same build in a separate download so the site can cache the WASM as usual.
def encoded(name):
    return b64encode((site / name).read_bytes()).decode("ascii")


page = (site / "index.html").read_text(encoding="utf-8")
page = page.replace('<link rel="manifest" href="./manifest.webmanifest">', "")
page = page.replace(
    "./favicon.svg", "data:image/svg+xml;base64," + encoded("favicon.svg")
)
page = page.replace("./app-192.png", "data:image/png;base64," + encoded("app-192.png"))
data = encoded("siberian-shred.wasm")
notices = escape((site / "licenses.txt").read_text(encoding="utf-8"))
page = page.replace(
    "</head>", f'<script type="application/wasm" id="game-data">{data}</script></head>'
)
page = page.replace("</body>", f'<pre hidden id="licenses">{notices}</pre></body>')
for script in ["gl.js", "game.js"]:
    host = (site / script).read_text(encoding="utf-8")
    page = page.replace(
        f'<script src="./{script}"></script>', f"<script>{host}</script>"
    )
(root / "target/siberian-shred.html").write_text(page, encoding="utf-8")
print("Standalone game in target/siberian-shred.html")

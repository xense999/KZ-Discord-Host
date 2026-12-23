"""Screenshot every page through headless Edge. Needs: npx vite --port 1469"""
import subprocess
from pathlib import Path
from urllib.parse import quote
from PIL import Image
EDGE = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"
OUT = Path(__file__).parent
SHOTS = [("home", 420, 640, ""), ("detail", 960, 640, "click=.sideitem@0"),
         ("edit", 960, 640, "click=.sideitem@1,.auto .plain@0"), ("settings", 420, 480, "win=settings&click=.foldhead@0"),
         ("stopped", 960, 640, "click=.sideitem@2"), ("discard", 960, 640, "click=.sideitem@1,.auto .plain@0,.path-input@0,.sideitem@0"),
         ("backoff", 960, 640, "click=.sideitem@1"), ("again", 960, 640, "click=.list-foot button@0")]
for name, w, h, q in SHOTS:
    f = OUT / f"{name}.png"
    url = f"http://localhost:1469/.scratch/preview/index.html?w={w}&h={h}&{quote(q, safe='=&@,')}"
    subprocess.run([EDGE, "--headless=new", "--disable-gpu", "--hide-scrollbars", f"--window-size={w + 40},{h + 120}",
                    "--virtual-time-budget=4000", f"--screenshot={f}", url], capture_output=True)
    Image.open(f).convert("RGB").crop((0, 0, w, h)).save(f)
ims = {n: Image.open(OUT / f"{n}.png") for n, *_ in SHOTS}
wide = [n for n, w, *_ in SHOTS if w == 960]
sheet = Image.new("RGB", (1950, 670 * 4), (58, 66, 80))
for i, n in enumerate(wide):
    sheet.paste(ims[n], (10 + i % 2 * 970, 15 + i // 2 * 665))
sheet.paste(ims["home"], (10, 15 + 3 * 665))
sheet.paste(ims["settings"], (450, 15 + 3 * 665))
sheet.save(OUT / "sheet.png")

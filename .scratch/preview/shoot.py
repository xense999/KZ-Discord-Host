"""Screenshot every page through headless Edge. Needs: npx vite --port 1469"""
import subprocess
from pathlib import Path
from urllib.parse import quote
from PIL import Image
EDGE = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"
OUT = Path(__file__).parent
SHOTS = [("home", 420, 640, ""), ("detail", 960, 640, "click=.sideitem@0"),
         ("edit", 960, 640, "click=.sideitem@1,.auto .plain@0"), ("settings", 420, 480, "win=settings&click=.foldhead@0"),
         ("stopped", 960, 640, "click=.sideitem@2"), ("empty", 420, 640, "empty=1")]
for name, w, h, q in SHOTS:
    f = OUT / f"{name}.png"
    url = f"http://localhost:1469/.scratch/preview/index.html?w={w}&h={h}&{quote(q, safe='=&@,')}"
    subprocess.run([EDGE, "--headless=new", "--disable-gpu", "--hide-scrollbars", f"--window-size={w + 40},{h + 120}",
                    "--virtual-time-budget=4000", f"--screenshot={f}", url], capture_output=True)
    Image.open(f).convert("RGB").crop((0, 0, w, h)).save(f)
ims = {n: Image.open(OUT / f"{n}.png") for n, *_ in SHOTS}
sheet = Image.new("RGB", (1430, 1990), (58, 66, 80))
for n, x, y in [("home", 15, 15), ("detail", 455, 15), ("settings", 15, 675), ("edit", 455, 675), ("empty", 15, 1335), ("stopped", 455, 1335)]:
    sheet.paste(ims[n], (x, y))
sheet.save(OUT / "sheet.png")

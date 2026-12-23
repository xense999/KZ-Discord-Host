"""Screenshot every page through headless Edge. Needs: npx vite --port 1469"""
import subprocess, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from urllib.parse import quote
from PIL import Image
EDGE = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"
OUT = Path(__file__).parent / "shots"
OUT.mkdir(exist_ok=True)
SHOTS = {"failing": "", "running": "click=.pick@2", "missing": "click=.pick@0", "all": "click=.foot@0", "errors": "click=.pick@2,.logs .btn@0", "empty": "empty=1", "crowd": "n=24", "stopped": "click=.pick@3",
         "add": "win=bot&open=new", "picked": "win=bot&open=new&click=.start .btn", "bot": "win=bot&open=2", "edited": "win=bot&open=1&click=.row-control .input@0",
         "leaving": "win=bot&open=1&click=.row-control .input@0,.wbtn.close", "remove": "win=bot&open=1&click=.btn.danger", "long": "win=bot&open=2&long=1", "missing-only": "win=bot&open=2&long=1&click=.tools .btn", "manual": "win=bot&open=4&click=.add", "settings": "win=settings&open=x"}

def shot(item):
    name, q = item
    f = OUT / f"{name}.png"
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as profile:
        subprocess.run([EDGE, "--headless=new", "--disable-gpu", f"--user-data-dir={profile}", "--window-size=1040,800",
                        "--virtual-time-budget=5000", f"--screenshot={f}", f"http://localhost:1469/.scratch/preview/index.html?{quote(q, safe='=&@,')}"], capture_output=True, timeout=60)
    return Image.open(f).convert("RGB").crop((0, 0, 1000, 660))

with ThreadPoolExecutor(3) as pool:
    ims = list(pool.map(shot, SHOTS.items()))
for part in range(0, len(ims), 6):
    sheet = Image.new("RGB", (2020, 2010), (58, 66, 80))
    for i, im in enumerate(ims[part:part + 6]):
        sheet.paste(im, (5 + i % 2 * 1010, 5 + i // 2 * 670))
    sheet.save(OUT / f"sheet{part // 6 + 1}.png")

"""Screenshot every page through headless Edge. Needs: npx vite --port 1469"""
import subprocess, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from urllib.parse import quote
from PIL import Image
EDGE = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"
OUT = Path(__file__).parent / "shots"
OUT.mkdir(exist_ok=True)
SHOTS = {"main": "", "running": "click=.bot@0", "missing": "click=.bot@1", "failing": "click=.bot@2", "crowd": "n=24&click=.bot@3", "removing": "click=.bot@0,.edit .btn@1", "autostart": "click=.bot@0,.edit .yn button@1",
         "empty": "empty=1", "crowd-closed": "n=24", "duplicate": "pick=C:\\bots\\xense\\xense-bot.exe&click=.foot .btn@1", "no-toml": "bad=1&click=.foot .btn@0", "notice": "notice=expected value at line 1", "settings": "win=settings&open=x",
         "add": "win=bot&open=new", "bot": "win=bot&open=2", "leaving": "win=bot&open=1&click=.row-control .input@0,.wbtn.close", "remove": "win=bot&open=1&click=.btn.danger", "program": "win=bot&open=1&click=.categories button@1", "manual": "win=bot&open=4&click=.more .link@1,.more .link@0",
         "long": "win=bot&open=2&long=1", "toggles": "win=bot&open=2&long=1&click=.categories button@3", "missing-only": "win=bot&open=2&long=1&click=.tools .btn"}

def shot(item):
    name, q = item
    f = OUT / f"{name}.png"
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as profile:
        subprocess.run([EDGE, "--headless=new", "--disable-gpu", "--force-prefers-reduced-motion", f"--user-data-dir={profile}", "--window-size=1040,800",
                        "--virtual-time-budget=5000", f"--screenshot={f}", f"http://localhost:1469/.scratch/preview/index.html?{quote(q, safe='=&@,')}"], capture_output=True, timeout=60)
    return Image.open(f).convert("RGB").crop((0, 0, 1000, 660))

with ThreadPoolExecutor(3) as pool:
    ims = list(pool.map(shot, SHOTS.items()))
for part in range(0, len(ims), 6):
    sheet = Image.new("RGB", (2020, 2010), (58, 66, 80))
    for i, im in enumerate(ims[part:part + 6]):
        sheet.paste(im, (5 + i % 2 * 1010, 5 + i // 2 * 670))
    sheet.save(OUT / f"sheet{part // 6 + 1}.png")

"""Do things stay where they are when lists grow? Needs: npx vite --port 1469"""
import html, json, re, subprocess, tempfile
from concurrent.futures import ThreadPoolExecutor
from urllib.parse import quote
EDGE = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"
MAIN = ".left,.bot,.bot .lamp,.foot .btn,.panel,.top .btn,.edit .btn,.edit .toggle,.lines"
WIN = ".categories button,.card,.row-control,.bar .btn"
PAGES = {"4 bots": "measure=" + MAIN, "24 bots": "n=24&measure=" + MAIN, "open": "click=.bot@0&measure=" + MAIN, "24, open, stopped": "n=24&click=.bot@3&measure=" + MAIN,
         "removing": "click=.bot@0,.edit .btn@1&measure=" + MAIN,
         "closed again": "click=.bot@0,.bot@0&measure=" + MAIN,
         "3 settings": "win=bot&open=2&measure=" + WIN, "edited": "win=bot&open=2&click=.row-control .input@1&measure=" + WIN}

def read(q):
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as profile:
        r = subprocess.run([EDGE, "--headless=new", "--disable-gpu", "--force-prefers-reduced-motion", f"--user-data-dir={profile}", "--window-size=1040,800", "--virtual-time-budget=6000", "--dump-dom",
                            f"http://localhost:1469/.scratch/preview/index.html?{quote(q, safe='=&@,')}"], capture_output=True, timeout=60)
    m = re.search(r'data-m="([^"]*)"', r.stdout.decode("utf-8", "replace"))
    return json.loads(html.unescape(m[1])) if m else None

with ThreadPoolExecutor(3) as pool:
    for name, found in zip(PAGES, pool.map(read, PAGES.values())):
        print("==", name)
        for sel, rects in found or []:
            print(f"  {sel:42}", [tuple(round(v, 1) for v in r) for r in rects])

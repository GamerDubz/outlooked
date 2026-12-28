"""Lays out all cases and emails in Word, two at a time: python tools/measure.py. Then run compare.py."""
import glob, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

STEP = 17
jobs = []
for f in sorted(glob.glob("tools/cases?.py")):
    # The cases that the file hands to probe().
    count = subprocess.run([sys.executable, "-c", "import sys,runpy;sys.path.insert(0,'tools');import probe;probe.probe=lambda c,*a:print(len(c));runpy.run_path(sys.argv[1])", f], capture_output=True, text=True, check=True)
    n = int(count.stdout)
    jobs += [[f, str(i), str(min(i + STEP, n)), "quiet"] for i in range(0, n, STEP)]
jobs.append(["tools/mails.py", *sorted(glob.glob("tests/mail/*.html"))])

def run(job):
    for _ in range(2):  # Word is sometimes busy with starting
        r = subprocess.run([sys.executable, *job], capture_output=True, text=True)
        if not r.returncode: return print("done", *job[:2], flush=True)
    raise SystemExit(r.stderr)

for old in glob.glob("target/probe/c*") + glob.glob("target/mail/*"): Path(old).unlink()
with ThreadPoolExecutor(3) as pool: list(pool.map(run, jobs))

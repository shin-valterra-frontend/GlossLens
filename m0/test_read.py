"""The reading mode over a real page in Edge: pictures of what the user would see, and times.  test_read.py OUT_DIR [steps, e.g. shot1,shot2]"""
import os, pathlib, re, subprocess, sys, tempfile, time
R = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")); O = os.path.abspath(sys.argv[1]); os.makedirs(O, exist_ok=True); P = f"{R}/data/user_prefs.toml"; L = f"{R}/data/app.log"
if "glosslens.exe" in subprocess.run(["tasklist"], capture_output=True, text=True).stdout: raise SystemExit("the app is open")
extra = os.environ.get("PREFS", ""); keep = open(P, encoding="utf-8").read() if os.path.exists(P) else ""
open(P, "w", encoding="utf-8").write('voice = "Adam"\nlens = [760.0, 700.0]\nlens_at = [40, 130]\n' + extra.replace(";", "\n")); open(f"{O}/mouse.txt", "w").write(os.environ.get("AT", "5 5") + " 0")
edge = next(p for p in (r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe", r"C:\Program Files\Microsoft\Edge\Application\msedge.exe") if os.path.exists(p))
prof = tempfile.mkdtemp(prefix="kd-edge-"); page = pathlib.Path(f"{R}/m0/read/{os.environ.get('PAGE', 'article.html')}").as_uri() + os.environ.get("HASH", "")
e = subprocess.Popen([edge, f"--user-data-dir={prof}", "--no-first-run", "--no-default-browser-check", "--disable-features=msEdgeWelcomePage", "--window-position=20,20", "--window-size=1300,980", f"--app={page}"]); time.sleep(3)
p = subprocess.Popen([f"{R}/target/release/glosslens.exe"], env=dict(os.environ, KD_READ="1", KD_MOUSE=f"{O}/mouse.txt", KD_OUT="CABLE Input", KD_EXIT=os.environ.get("SECS", "16"), KD_SNAP=f"{O}/live", KD_STEPS=sys.argv[2] if len(sys.argv) > 2 else "shot1,shot2,shot3,shot4,shot5,shot6,shot7,shot8,shot9,shot10,shot11,shot12"))
try: p.wait(90)
finally:
    subprocess.run(["taskkill", "/T", "/F", "/PID", str(e.pid)], capture_output=True); open(P, "w", encoding="utf-8").write(keep)
log = open(L, encoding="utf-8").read(); print("\n".join(l for l in log.splitlines() if re.search(r"mode|letters|  \w+ |read|glass|panic|error|paused|view", l)))

#!/bin/bash
# What GitHub's Mac does with every change on the "macos" branch. Pictures, logs and the finished app land in out/.
cd "$(dirname "$0")/.."; O="$PWD/out"; mkdir -p "$O"; T=aarch64-apple-darwin
case "$1" in
build) set -o pipefail; { sw_vers; sysctl -n machdep.cpu.brand_string hw.memsize; rustc --version; } >"$O/machine.txt"; rustup target add $T
  cargo test --target $T -p app -p overlay -p audio-capture -p mixer -p config -p glass-tokens -p tts 2>&1 | tee "$O/test.log" || E=1
  bash tools/build_mac.sh 2>&1 | tee "$O/build.log" || E=1; ditto -c -k --keepParent GlossLens.app "$O/GlossLens-mac.zip"; exit ${E:-0};;
look) S='{"name":"card","on":true,"text":"Trước đây, họ có 159 tàu,\nnhiều tàu tốt được đóng với chi phí rất lớn.","tone":0,"w":900,"h":102}
{"name":"panel","panel":true}
{"name":"light","panel":false,"tone":60}
{"name":"serif","font":"playfair","look":"pearl","tone":-60}
{"name":"cormorant","font":"cormorant"}'
  printf '%s\n' "$S" > /tmp/steps; for p in mixed; do KD_UI_ONLY=1 KD_PAGE=$p KD_STEPS=@/tmp/steps KD_SNAP="$O/look-" KD_EXIT=9 GlossLens.app/Contents/MacOS/glosslens >"$O/look.out" 2>&1; echo "exit $?" >>"$O/look.out"; cp data/app.log "$O/look.log"; done
  KD_UI_ONLY=1 KD_EXIT=9 GlossLens.app/Contents/MacOS/glosslens >"$O/live.out" 2>&1 & sleep 6; screencapture -x "$O/screen.png"; wait; cp data/app.log "$O/live.log"; ls "$O";;
install) set -o pipefail; mkdir -p bin; cp "$O/GlossLens-mac.zip" bin/; time KD_MT=gemma3:1b bash install.sh --yes --no-open 2>&1 | tr '\r' '\n' | grep -v '^#\|%' | tail -60 | tee "$O/install.log";;
use) export KD_MT=gemma3:1b; W=/tmp/wav; mkdir -p $W; say -v '?' | grep -E 'en_US|ja_JP|zh_CN|ko_KR' >"$O/voices.txt"
  say -v Samantha -o $W/a.wav --data-format=LEI16@16000 'Good evening. The company said its new factory will open next spring, and employ about two thousand people from the area.'
  say -v Samantha -o $W/b.wav --data-format=LEI16@16000 'He never called back. We waited all evening anyway, because nobody wanted to be the first to leave.'
  say -v Kyoko -o $W/c.wav --data-format=LEI16@16000 '明日の会議は午後三時からです。資料を忘れないでください。'
  say -v Tingting -o $W/d.wav --data-format=LEI16@16000 '今天的天气很好，我们一起去公园散步吧。'
  export HF_HUB_CACHE="$PWD/models/hub" HF_HUB_OFFLINE=1
  python/bin/python3 -X utf8 tools/ci_mac.py $W/a.wav $W/b.wav $W/c.wav $W/d.wav 2>&1 | tee "$O/speech.txt"
  KD_ASR_GPU=0 python/bin/python3 -X utf8 tools/ci_mac.py $W/a.wav 2>&1 | tee "$O/speech-cpu.txt"
  (KD_AUTO=on KD_EXIT=75 GlossLens.app/Contents/MacOS/glosslens >"$O/app.out" 2>&1; echo "exit $?" >>"$O/app.out") & sleep 40; afplay $W/a.wav; afplay $W/b.wav; screencapture -x "$O/app.png"; wait; cp data/app.log "$O/app.log"; cp data/*.py.log "$O/"; sleep 3; ps ax | grep -E 'ollama|speech.py|tts.py' | grep -v grep >"$O/left-over.txt"; cat "$O/app.log";;
esac

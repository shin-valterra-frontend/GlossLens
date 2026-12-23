#!/bin/bash
# What GitHub's Mac does with every change on the "macos" branch. Pictures, logs and the finished app land in out/.
cd "$(dirname "$0")/.."; O="$PWD/out"; mkdir -p "$O"; T=aarch64-apple-darwin
case "$1" in
build) set -o pipefail; { sw_vers; sysctl -n machdep.cpu.brand_string hw.memsize; rustc --version; } >"$O/machine.txt"; rustup target add $T
  cargo test --target $T -p app -p overlay -p audio-capture -p mixer -p config -p glass-tokens -p tts 2>&1 | tee "$O/test.log" || E=1
  bash tools/build_mac.sh 2>&1 | tee "$O/build.log" || E=1; ditto -c -k --keepParent GlossLens.app "$O/GlossLens-mac.zip"; exit ${E:-0};;
look) S='{"name":"card","on":true,"text":"Trước đây, họ có 159 tàu,\nnhiều tàu tốt được đóng với chi phí rất lớn.","tone":0,"w":900,"h":102}
{"name":"panel","panel":true}
{"name":"panel","tab":0}
{"name":"light","tab":1,"look":"jade","tone":60}
{"name":"light"}'
  printf '%s\n' "$S" > /tmp/steps; for p in mixed; do KD_UI_ONLY=1 KD_PAGE=$p KD_STEPS=@/tmp/steps KD_SNAP="$O/look-" KD_EXIT=9 GlossLens.app/Contents/MacOS/glosslens >"$O/look.out" 2>&1; echo "exit $?" >>"$O/look.out"; cp data/app.log "$O/look.log"; done
  printf 'tone = -22\n' > data/user_prefs.toml
  KD_UI_ONLY=1 KD_PANEL=1 KD_EXIT=9 GlossLens.app/Contents/MacOS/glosslens >"$O/live.out" 2>&1 & sleep 6; screencapture -x "$O/screen.png"; wait; cp data/app.log "$O/live.log"; ls "$O";;
install) set -o pipefail; mkdir -p bin; cp "$O/GlossLens-mac.zip" bin/; time KD_MT=gemma3:1b bash install.sh --yes --no-open 2>&1 | tr '\r' '\n' | grep -v '^#\|%' | tail -60 | tee "$O/install.log";;
use) export KD_MT=gemma3:1b; W=/tmp/wav; mkdir -p $W; say -v '?' | grep -E 'en_US|ja_JP|zh_CN|ko_KR' >"$O/voices.txt"
  say -v Samantha -o $W/a.wav --data-format=LEI16@16000 'Good evening. The company said its new factory will open next spring, and employ about two thousand people from the area.'
  say -v Samantha -o $W/b.wav --data-format=LEI16@16000 'He never called back. We waited all evening anyway, because nobody wanted to be the first to leave.'
  say -v Kyoko -o $W/c.wav --data-format=LEI16@16000 '明日の会議は午後三時からです。資料を忘れないでください。'
  say -v Tingting -o $W/d.wav --data-format=LEI16@16000 '今天的天气很好，我们一起去公园散步吧。'
  export HF_HUB_CACHE="$PWD/models/hub" HF_HUB_OFFLINE=1
  python/bin/python3 -X utf8 tools/ci_mac.py $W/a.wav $W/b.wav $W/c.wav $W/d.wav 2>&1 | tee "$O/speech.txt"
  # The virtual Mac has no real graphics cores and 7 GB of memory, so the whole app runs here with small models: this proves the chain, not the speed.
  export KD_ASR_GPU=0 KD_GGML="$PWD/models/ggml-base.bin"; [ -f "$KD_GGML" ] || curl -sL --fail -o "$KD_GGML" https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-base.bin
  (KD_AUTO=on KD_EXIT=100 GlossLens.app/Contents/MacOS/glosslens >"$O/app.out" 2>&1; echo "exit $?" >>"$O/app.out") & P=$!
  for i in $(seq 60); do grep -q 'speech ready' data/app.log 2>/dev/null && break; sleep 1; done; sleep 2
  (sleep 9; screencapture -x "$O/app.png"; sleep 9; screencapture -x "$O/app2.png") & afplay $W/a.wav; echo "afplay $?" >"$O/sound.txt"; system_profiler SPAudioDataType >>"$O/sound.txt"; afplay $W/b.wav; wait $P; cp data/app.log "$O/app.log"; cp data/*.py.log "$O/"
  # A crash must leave nothing running.
  KD_AUTO=on KD_EXIT=60 GlossLens.app/Contents/MacOS/glosslens & P=$!; sleep 25; ps ax | grep -cE 'ollama/ollama|speech.py|tts.py' >"$O/left-over.txt"; kill -9 $P; sleep 30; ps ax | grep -E 'ollama/ollama|speech.py|tts.py' | grep -v grep >>"$O/left-over.txt"; cat "$O/app.log" "$O/left-over.txt";;
esac

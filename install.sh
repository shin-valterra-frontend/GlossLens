#!/bin/bash
# Cài GlossLens cho Mac chip M: tải Python, thư viện, model và Ollama vào chính thư mục này.
# Bị ngắt giữa chừng thì chạy lại, phần đã tải xong được giữ.   --yes: không hỏi   --no-open: không mở app khi xong
set -uo pipefail
R="$(cd "$(dirname "$0")" && pwd)"; cd "$R"; T="$R/tai-ve"; mkdir -p "$T"
YES=0; OPEN=1; for a in "$@"; do case "$a" in --yes) YES=1;; --no-open) OPEN=0;; esac; done
OLLAMA_URL="https://github.com/ollama/ollama/releases/download/v0.40.25/ollama-darwin.tgz"; OLLAMA_SHA=156f23311c9c6fe4c103f9f8dcbb9333856993d670991ab77205cfe23eadd988
PY_URL="https://github.com/astral-sh/python-build-standalone/releases/download/20261215/cpython-3.12.16%2B20261215-aarch64-apple-darwin-install_only_stripped.tar.gz"; PY_SHA=608715a9847420a9928bdf8d2fb8138b85fdd688880a5f957c25513160597255
MT="${KD_MT:-gemma4:e4b}"
stop() { printf '\n\033[33m%s\033[0m\n' "$1"; exit 1; }
step() { printf '\n\033[36m[%s/6] %s\033[0m\n' "$1" "$2"; }
run() { "$@" || stop "Lỗi khi chạy $(basename "$1"). Kiểm tra mạng rồi chạy lại: bash install.sh. Phần đã tải được giữ."; }
get() { # address, file, checksum
  if [ ! -f "$2" ]; then run curl -L --fail --retry 5 --retry-delay 3 -C - --progress-bar -o "$2.part" "$1"; mv "$2.part" "$2"; fi
  [ "$(shasum -a 256 "$2" | cut -d' ' -f1)" = "$3" ] || { rm -f "$2"; stop "File tải về bị hỏng: $1. Chạy lại: bash install.sh"; }
}

printf '\033[36mGLOSSLENS - cài đặt cho Mac\033[0m\n'
[ "$(uname -s)" = Darwin ] || stop 'Lệnh này dành cho Mac. Trên Windows, chạy install.cmd.'
[ "$(sysctl -n hw.optional.arm64 2>/dev/null)" = 1 ] || stop 'App cần Mac chip Apple (M1 trở lên).'
[ "$(sw_vers -productVersion | cut -d. -f1)" -ge 14 ] || stop "Máy đang dùng macOS $(sw_vers -productVersion). App cần macOS 14 trở lên. Cập nhật trong Cài đặt hệ thống, mục Cài đặt chung."
GB=$(( $(sysctl -n hw.memsize) / 1073741824 )); [ "$GB" -ge 16 ] || printf 'Máy có %s GB bộ nhớ. App cần khoảng 16 GB, ít hơn thì dịch sẽ chậm.\n' "$GB"
FREE=$(( $(df -k "$R" | awk 'NR==2 {print $4}') / 1048576 )); [ "$FREE" -ge 14 ] || [ -d models/ollama/manifests ] || stop "Ổ đĩa còn $FREE GB, cần khoảng 14 GB lúc cài (10 GB sau khi xong)."
if [ $YES = 0 ]; then read -r -p 'Sẽ tải khoảng 9 GB từ GitHub, PyPI, Hugging Face và Ollama vào thư mục này. Tiếp tục? (c/k) ' a; case "$a" in c*|C*|y*|Y*) ;; *) stop 'Đã dừng.';; esac; fi

step 1 'Python 3.12'
PY="$R/python/bin/python3"
if [ ! -x "$PY" ]; then get "$PY_URL" "$T/python.tgz" "$PY_SHA"; rm -rf "$T/python"; run tar -xzf "$T/python.tgz" -C "$T"; mv "$T/python" "$R/python"; fi
export HF_HUB_DISABLE_XET=1 PYTHONNOUSERSITE=1 PYTHONUTF8=1; unset PYTHONHOME PYTHONPATH

step 2 'Thư viện nghe và đọc'
run "$PY" -m pip install --disable-pip-version-check --no-warn-script-location --no-deps -q -r requirements-mac.txt

step 3 'Model nghe (Whisper) và giọng đọc (VieNeu)'
run "$PY" tools/get_models.py

step 4 'Ollama, trình chạy model dịch'
if [ ! -x ollama/ollama ]; then get "$OLLAMA_URL" "$T/ollama.tgz" "$OLLAMA_SHA"; rm -rf "$T/ollama"; mkdir "$T/ollama"; run tar -xzf "$T/ollama.tgz" -C "$T/ollama"; mv "$T/ollama" ollama; fi

step 5 "Model dịch $MT (6,6 GB)"
export OLLAMA_HOST=127.0.0.1:11539 OLLAMA_MODELS="$R/models/ollama" OLLAMA_NO_CLOUD=1
ollama/ollama serve >"$T/ollama.log" 2>&1 & SRV=$!; trap 'kill $SRV 2>/dev/null' EXIT
sleep 4; run ollama/ollama pull "$MT"; kill $SRV 2>/dev/null; wait $SRV 2>/dev/null; trap - EXIT

if [ -f bin/GlossLens-mac.zip ]; then rm -rf GlossLens.app; run ditto -x -k bin/GlossLens-mac.zip "$R"
elif command -v cargo >/dev/null; then run bash tools/build_mac.sh
else stop 'Thiếu bin/GlossLens-mac.zip. Cài Rust (rustup.rs) rồi chạy lại để tự build.'; fi

step 6 'Chạy thử (1 đến 3 phút, chỉ lần này)'
export HF_HUB_CACHE="$R/models/hub" HF_HUB_OFFLINE=1
OUT="$("$PY" -X utf8 workers/speech.py </dev/null 2>"$T/speech.log")"; "$PY" -X utf8 workers/tts.py </dev/null >/dev/null 2>"$T/tts.log" || OUT="$OUT \"error\": tts.py"
case "$OUT" in *'"error"'*) BAD=1;; *'"ready"'*) BAD=0;; *) BAD=1;; esac
[ $BAD = 0 ] || { printf '%s\n' "$OUT"; tail -5 "$T/speech.log" "$T/tts.log"; stop 'Model chưa chạy được. Hãy gửi các dòng trên lên GitHub.'; }
rm -rf "$T"; mkdir -p "$HOME/Applications"; ln -sfn "$R/GlossLens.app" "$HOME/Applications/GlossLens.app"
printf '\n\033[32mXong. GlossLens nằm trong thư mục Ứng dụng của bạn (~/Applications).\033[0m\n'
printf 'Lần đầu mở, macOS hỏi quyền Ghi màn hình: hãy bật cho GlossLens, rồi mở lại app. App cần quyền này để nghe tiếng của máy và để vẽ kính.\n'
[ $OPEN = 0 ] || open "$R/GlossLens.app"

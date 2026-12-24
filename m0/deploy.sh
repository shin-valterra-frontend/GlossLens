#!/bin/bash
# Copies the tested build into dist/, the copy the owner runs. Keeps dist/data (choices, logs). Refuses while it is open.
cd "$(dirname "$0")/.." || exit 1
if powershell -NoProfile -c "exit [int][bool](Get-Process glosslens -ErrorAction SilentlyContinue | ? Path -like '*\\dist\\*')"; then :; else echo "app is open, not updated"; exit 2; fi
mkdir -p dist && cp target/release/glosslens.exe runtime.toml glass.tokens.toml dist/ && mkdir -p dist/workers dist/assets && cp workers/{speech,tts,subtitle,mt,clause,diar,lens,piper_worker,cloning_worker,target}.py dist/workers/ && mkdir -p dist/models && cp -ru models/diar dist/models/ && cp -r assets/fonts assets/glosslens.ico dist/assets/ && { [ -d terminology ] && cp -rn terminology dist/ 2>/dev/null ; true; } && echo "dist updated"

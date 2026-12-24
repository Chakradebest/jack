#!/bin/bash
# Builds and tests Jack inside the test Linux (JackTest). Run from Windows with:
#   wsl -d JackTest -u root -- bash /mnt/c/<path to Jack>/scripts/test-linux.sh check|desktop|app-build|try|installer
set -e
export PATH="$HOME/.cargo/bin:/usr/local/bin:$PATH" CARGO_TERM_COLOR=never
FROM="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p ~/jack && cd ~/jack
rsync -a --delete --exclude node_modules --exclude target --exclude dist --exclude src-tauri/gen "$FROM"/{.gitignore,src,src-tauri,tests,scripts,index.html,package.json,package-lock.json,tsconfig.json,vite.config.ts} ./
[ -d node_modules ] || npm ci --no-audit --no-fund --silent
node scripts/get-engine.mjs | tail -1
[ -d dist ] || npm run build --silent >/dev/null
# A whole desktop that exists only in memory. Windows locks this folder in WSL, so open it first.
mountpoint -q /tmp/.X11-unix && umount /tmp/.X11-unix; mkdir -p /tmp/.X11-unix && chmod 1777 /tmp/.X11-unix
desktop() { xvfb-run -a -s "-screen 0 1920x1200x24" dbus-run-session -- bash -c "openbox >/dev/null 2>&1 & picom --backend xrender >/dev/null 2>&1 & sleep 1.5; $1"; }
case "$1" in
  check) cd src-tauri && cargo test 2>&1 | grep -E '^error|^warning: unused|-->|expected|= note|help:|test result: .* [1-9][0-9]* passed|FAILED|panicked' | head -60 ;;
  desktop) cd src-tauri && cargo test --no-run 2>&1 | grep -E '^error' || true; desktop "cargo test real_desktop -- --ignored --nocapture 2>&1 | grep -E 'read:|panicked|left:|right:|the |test platform|test result'" ;;
  app-build) npm run build --silent >/dev/null; npx tauri build --debug --no-bundle 2>&1 | grep -E '^error|Built' ;;
  try) ln -sfn "$([ -d ~/ai ] && echo ~/ai || echo "$FROM/models/ai")" ~/jack/models/ai; ln -sfn "$FROM/models/voice" ~/jack/models/voice; desktop "bash scripts/linux-try.sh '$2' '$3'" ;;
  installer) npx tauri build --bundles deb 2>&1 | grep -E 'rror|Finished|\.deb' ;;
esac

#!/usr/bin/env bash
set -e

# 1. Ensure DISPLAY is set
export DISPLAY="${DISPLAY:-:0}"

# 2. Start Termux:X11 if not already running
if ! pgrep -x "termux-x11" >/dev/null 2>&1; then
  echo "Starting Termux:X11 on $DISPLAY..."
  termux-x11 "$DISPLAY" >/dev/null 2>&1 &

  # Wait up to 3 seconds for the X0 socket to appear
  for _ in {1..30}; do
    [ -S "$PREFIX/tmp/.X11-unix/X0" ] && break
    sleep 0.1
  done
fi

# 3. Run the Rust app
exec watchexec -r -e rs,toml -- cargo run "$@"

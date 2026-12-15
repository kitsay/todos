#!/data/data/com.termux/files/usr/bin/sh
cd "$(dirname "$0")" || exit 1

export DISPLAY=:0 EGL_PLATFORM=x11
export MESA_LOADER_DRIVER_OVERRIDE=zink TU_DEBUG=noconform

# start the X server only if it isn't already running
if ! pgrep -f com.termux.x11 >/dev/null; then
  termux-x11 :0 >/dev/null 2>&1 &
  sleep 2
fi

termux-wake-lock
trap termux-wake-unlock EXIT

watchexec -c -r -e rs,toml --poll 1s -w src -w Cargo.toml -- \
  cargo run -q --features preview --bin preview
#
# export DISPLAY=:0 EGL_PLATFORM=x11
# export MESA_LOADER_DRIVER_OVERRIDE=zink TU_DEBUG=noconform
# watchexec --poll 1s -w src -w Cargo.toml -r -- cargo run --features preview --bin preview
#
#


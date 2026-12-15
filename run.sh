export DISPLAY=:0 EGL_PLATFORM=x11
export MESA_LOADER_DRIVER_OVERRIDE=zink TU_DEBUG=noconform
watchexec --poll 1s -w src -w Cargo.toml -r -- cargo run --features preview --bin preview

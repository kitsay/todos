use egui_software_backend::{BufferMutRef, ColorFieldOrder, EguiSoftwareRender};
use rustapp::ui;
use std::{
    os::unix::net::UnixStream,
    thread::sleep,
    time::{Duration, Instant},
};
use ui::egui::{self, Event as E, PointerButton, Rect, pos2, vec2};
use x11rb::{
    COPY_DEPTH_FROM_PARENT,
    connection::{Connection, RequestConnection},
    protocol::{Event, xproto::*},
    rust_connection::{DefaultStream, RustConnection},
    wrapper::ConnectionExt as _,
};

const SCALE: f32 = 2.5; // use about 1.25 if Termux:X11 is scaled to 200%

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let tmp = std::env::var("TMPDIR").unwrap_or("/data/data/com.termux/files/usr/tmp".into());
    let socket = UnixStream::connect(format!("{tmp}/.X11-unix/X0"))?;
    let (stream, _) = DefaultStream::from_unix_stream(socket)?;
    let conn = RustConnection::connect_to_stream(stream, 0)?;

    let screen = &conn.setup().roots[0];
    let (mut w, mut h) = (screen.width_in_pixels, screen.height_in_pixels);
    let win = conn.generate_id()?;
    let mask = EventMask::EXPOSURE
        | EventMask::STRUCTURE_NOTIFY
        | EventMask::BUTTON_PRESS
        | EventMask::BUTTON_RELEASE
        | EventMask::POINTER_MOTION;
    conn.create_window(
        COPY_DEPTH_FROM_PARENT,
        win,
        screen.root,
        0,
        0,
        w,
        h,
        0,
        WindowClass::INPUT_OUTPUT,
        screen.root_visual,
        &CreateWindowAux::new().event_mask(mask),
    )?;
    conn.change_property8(
        PropMode::REPLACE,
        win,
        AtomEnum::WM_NAME,
        AtomEnum::STRING,
        b"preview",
    )?;
    let gc = conn.generate_id()?;
    conn.create_gc(gc, win, &CreateGCAux::new())?;
    conn.map_window(win)?;
    conn.flush()?;

    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(SCALE);
    let mut renderer = EguiSoftwareRender::new(ColorFieldOrder::Bgra);
    let mut state = ui::State::default();
    let start = Instant::now();
    let mut events = Vec::new();
    let mut next = Some(Instant::now()); // when to draw next
    let mut last: Vec<[u8; 4]> = Vec::new(); // what's on screen now

    loop {
        while let Some(ev) = conn.poll_for_event()? {
            match ev {
                Event::Expose(_) => last.clear(),
                Event::ConfigureNotify(e) => {
                    (w, h) = (e.width, e.height);
                    last.clear();
                }
                Event::MotionNotify(e) => events.push(E::PointerMoved(
                    pos2(e.event_x as f32, e.event_y as f32) / SCALE,
                )),
                Event::ButtonPress(e) | Event::ButtonRelease(e) if e.detail == 1 => {
                    events.push(E::PointerButton {
                        pos: pos2(e.event_x as f32, e.event_y as f32) / SCALE,
                        button: PointerButton::Primary,
                        pressed: e.response_type & 0x7f == BUTTON_PRESS_EVENT,
                        modifiers: Default::default(),
                    })
                }
                _ => continue,
            }
            next = Some(Instant::now());
        }

        if next.is_some_and(|t| t <= Instant::now()) {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Default::default(),
                    vec2(w as f32, h as f32) / SCALE,
                )),
                time: Some(start.elapsed().as_secs_f64()),
                events: std::mem::take(&mut events),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |root| ui::draw(root, &mut state));
            next = out
                .viewport_output
                .get(&egui::ViewportId::ROOT)
                .and_then(|v| Instant::now().checked_add(v.repaint_delay));

            let prims = ctx.tessellate(out.shapes, out.pixels_per_point);
            let width = w as usize;
            let mut pixels = vec![[0u8; 4]; width * h as usize];
            renderer.render(
                &mut BufferMutRef::new(&mut pixels, width, h as usize),
                &prims,
                &out.textures_delta,
                out.pixels_per_point,
            );

            out.textures_delta.clear();

            // Small strips, so unchanged areas can be skipped
            let rows = ((conn.maximum_request_bytes() - 64) / (width * 4)).min(64);
            for (i, strip) in pixels.chunks(width * rows).enumerate() {
                let at = i * width * rows;
                if last.get(at..at + strip.len()) == Some(strip) {
                    continue;
                }
                conn.put_image(
                    ImageFormat::Z_PIXMAP,
                    win,
                    gc,
                    w,
                    (strip.len() / width) as u16,
                    0,
                    (i * rows) as i16,
                    0,
                    screen.root_depth,
                    strip.as_flattened(),
                )?;
            }
            conn.flush()?;
            last = pixels;
        }
        sleep(Duration::from_millis(16));
    }
}

use egui_glow::glow::{self, HasContext};
use khronos_egl as egl;
use rustapp::ui;
use std::{
    os::unix::net::UnixStream,
    sync::Arc,
    thread::sleep,
    time::{Duration, Instant},
};
use ui::egui::{self, Event as E, PointerButton, Rect, pos2, vec2};
use x11rb::{
    COPY_DEPTH_FROM_PARENT,
    connection::Connection,
    protocol::{Event, xproto::*},
    rust_connection::{DefaultStream, RustConnection},
};

const SCALE: f32 = 2.5;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let prefix = std::env::var("PREFIX")?;
    let socket = UnixStream::connect(format!("{prefix}/tmp/.X11-unix/X0"))?;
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
    conn.map_window(win)?;
    conn.get_input_focus()?.reply()?; // make sure the window exists

    // EGL: use Termux's Mesa library, not Android's
    let api = unsafe {
        egl::DynamicInstance::<egl::EGL1_4>::load_required_from_filename(format!(
            "{prefix}/lib/libEGL.so"
        ))?
    };
    let display = unsafe { api.get_display(egl::DEFAULT_DISPLAY) }.ok_or("no EGL display")?;
    api.initialize(display)?;
    api.bind_api(egl::OPENGL_ES_API)?;
    let mut configs = Vec::with_capacity(128);
    api.choose_config(
        display,
        &[
            egl::SURFACE_TYPE,
            egl::WINDOW_BIT,
            egl::RENDERABLE_TYPE,
            egl::OPENGL_ES2_BIT,
            egl::NONE,
        ],
        &mut configs,
    )?;
    let config = configs
        .into_iter()
        .find(|c| {
            api.get_config_attrib(display, *c, egl::NATIVE_VISUAL_ID)
                .ok()
                == Some(screen.root_visual as egl::Int)
        })
        .ok_or("no matching EGL config")?;
    let context = api.create_context(
        display,
        config,
        None,
        &[egl::CONTEXT_CLIENT_VERSION, 2, egl::NONE],
    )?;
    let surface = unsafe {
        api.create_window_surface(display, config, win as usize as egl::NativeWindowType, None)?
    };
    api.make_current(display, Some(surface), Some(surface), Some(context))?;
    api.swap_interval(display, 0)?;

    let gl = Arc::new(unsafe {
        glow::Context::from_loader_function(|name| {
            api.get_proc_address(name)
                .map_or(std::ptr::null(), |f| f as *const _)
        })
    });
    println!("GPU: {}", unsafe {
        gl.get_parameter_string(glow::RENDERER)
    });
    let mut painter = egui_glow::Painter::new(gl.clone(), "", None, false)?;

    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(SCALE);
    let mut state = ui::State::default();
    let start = Instant::now();
    let mut events = Vec::new();
    let mut next = Some(Instant::now());

    loop {
        while let Some(ev) = conn.poll_for_event()? {
            match ev {
                Event::Expose(_) => {}
                Event::ConfigureNotify(e) => (w, h) = (e.width, e.height),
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

            let t = Instant::now();
            painter.clear([w.into(), h.into()], [0.0, 0.0, 0.0, 1.0]);
            unsafe { gl.finish() };
            let wait = t.elapsed();
            painter.paint_and_update_textures(
                [w.into(), h.into()],
                out.pixels_per_point,
                &prims,
                &mut out.textures_delta,
            );
            out.textures_delta.clear();
            unsafe { gl.finish() };
            let draw = t.elapsed() - wait;
            api.swap_buffers(display, surface)?;
            println!(
                "wait {:?}, draw {:?}, present {:?}",
                wait,
                draw,
                t.elapsed() - wait - draw
            );
        }
        sleep(Duration::from_millis(8));
    }
}

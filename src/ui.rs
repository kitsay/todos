use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use std::collections::HashSet;
use std::sync::{Arc, Mutex, OnceLock};

const W: i32 = 64;
const H: i32 = 12;
const STEP: f32 = 1.0 / 120.0; // fixed physics step
const PW: f32 = 0.7;
const PH: f32 = 0.9;
const START: (f32, f32) = (1.5, 8.0);

struct Level {
  tiles: Vec<u8>,
  enemies: Vec<(f32, f32)>,
}

// '#' solid, 'o' coin, '^' spike, 'F' flag. Built once.
fn level() -> &'static Level {
  static L: OnceLock<Level> = OnceLock::new();
  L.get_or_init(|| {
    let mut t = vec![b' '; (W * H) as usize];
    let mut set = |x: i32, y: i32, c: u8| t[(y * W + x) as usize] = c;
    for x in 0..W {
      let gap = (14..17).contains(&x) || (30..33).contains(&x) || (47..50).contains(&x);
      if !gap {
        set(x, 10, b'#');
        set(x, 11, b'#');
      }
    }
    for &(x, y, n) in &[(19, 8, 3), (35, 8, 5), (40, 6, 3), (52, 8, 3)] {
      for i in 0..n {
        set(x + i, y, b'#');
      }
    }
    for &(x, y) in &[
      (6, 9),
      (7, 9),
      (8, 9),
      (11, 7),
      (12, 6),
      (13, 7),
      (15, 8),
      (19, 7),
      (20, 7),
      (21, 7),
      (25, 9),
      (27, 9),
      (31, 8),
      (36, 7),
      (37, 7),
      (38, 7),
      (40, 5),
      (41, 5),
      (42, 5),
      (53, 7),
      (54, 7),
      (55, 7),
      (58, 9),
      (59, 9),
    ] {
      set(x, y, b'o');
    }
    for &(x, y) in &[(10, 9), (24, 9), (44, 9), (45, 9), (57, 9)] {
      set(x, y, b'^');
    }
    for y in 5..=9 {
      set(62, y, b'F');
    }
    Level {
      tiles: t,
      enemies: vec![(26.0, 9.2), (38.0, 9.2), (56.0, 9.2)],
    }
  })
}

#[derive(Clone)]
struct Enemy {
  x: f32,
  y: f32,
  dir: f32,
  alive: bool,
}

struct Game {
  x: f32,
  y: f32,
  px: f32, // previous step position (for smooth drawing)
  py: f32,
  vx: f32,
  vy: f32,
  face: f32,
  on_ground: bool,
  coyote: f32,
  jump_buf: f32,
  jump_prev: bool,
  coins: HashSet<(i32, i32)>,
  enemies: Vec<Enemy>,
  deaths: u32,
  time: f32,
  won: bool,
  end_t: f32,
  acc: f32,
  touches: Vec<(egui::TouchId, Pos2)>,
}

impl Default for Game {
  fn default() -> Self {
    Self {
      x: START.0,
      y: START.1,
      px: START.0,
      py: START.1,
      vx: 0.0,
      vy: 0.0,
      face: 1.0,
      on_ground: false,
      coyote: 0.0,
      jump_buf: 0.0,
      jump_prev: false,
      coins: HashSet::new(),
      enemies: level()
        .enemies
        .iter()
        .map(|&(x, y)| Enemy {
          x,
          y,
          dir: -1.0,
          alive: true,
        })
        .collect(),
      deaths: 0,
      time: 0.0,
      won: false,
      end_t: 0.0,
      acc: 0.0,
      touches: vec![],
    }
  }
}

/// The one and only draw function: input + update + render.
pub fn draw(ui: &mut egui::Ui) {
  fn tile(x: i32, y: i32) -> u8 {
    if x < 0 || x >= W {
      return b'#';
    }
    if y < 0 || y >= H {
      return b' ';
    }
    level().tiles[(y * W + x) as usize]
  }
  fn hits(x: f32, y: f32) -> bool {
    for ty in y.floor() as i32..=(y + PH - 0.001).floor() as i32 {
      for tx in x.floor() as i32..=(x + PW - 0.001).floor() as i32 {
        if tile(tx, ty) == b'#' {
          return true;
        }
      }
    }
    false
  }

  // Shared state: cloning the Arc is nearly free.
  let id = ui.make_persistent_id("platformer_game");
  let game: Arc<Mutex<Game>> = ui.data_mut(|d| {
    d.get_temp_mut_or_insert_with(id, || Arc::new(Mutex::new(Game::default())))
      .clone()
  });
  let mut guard = game.lock().unwrap();
  let g: &mut Game = &mut guard;

  let frame_dt = ui.input(|i| i.unstable_dt).clamp(0.0, 0.1);

  let (resp, painter) = ui.allocate_painter(ui.available_size(), Sense::click());
  let r = resp.rect;
  let ts = (r.height() / H as f32).floor().max(8.0); // whole-pixel tile size
  let oy = r.top() + ((r.height() - ts * H as f32) / 2.0).floor();
  let view_w = r.width() / ts;
  let unit = r.width().min(r.height());

  // ---- Input: multi-touch + mouse + keyboard ----
  ui.input(|i| {
    for ev in &i.events {
      if let egui::Event::Touch {
        id: tid,
        phase,
        pos,
        ..
      } = ev
      {
        g.touches.retain(|t| t.0 != *tid);
        if matches!(phase, egui::TouchPhase::Start | egui::TouchPhase::Move) {
          g.touches.push((*tid, *pos));
        }
      }
    }
  });
  let mouse = ui.input(|i| {
    if i.pointer.primary_down() {
      i.pointer.latest_pos()
    } else {
      None
    }
  });
  let br = unit * 0.11;
  let left_c = Pos2::new(r.left() + br * 1.8, r.bottom() - br * 1.8);
  let right_c = left_c + Vec2::new(br * 2.7, 0.0);
  let jump_c = Pos2::new(r.right() - br * 1.9, r.bottom() - br * 1.9);
  let held = |c: Pos2| {
    g.touches.iter().any(|t| t.1.distance(c) < br * 1.35)
      || mouse.map_or(false, |p| p.distance(c) < br * 1.35)
  };
  let (bl, bri, bj) = (held(left_c), held(right_c), held(jump_c));
  let (kl, kr, kj) = ui.input(|i| {
    (
      i.key_down(egui::Key::ArrowLeft) || i.key_down(egui::Key::A),
      i.key_down(egui::Key::ArrowRight) || i.key_down(egui::Key::D),
      i.key_down(egui::Key::Space) || i.key_down(egui::Key::ArrowUp) || i.key_down(egui::Key::W),
    )
  });

  // quick tap on an arrow = keep running (latch), tap again to stop
  let hdir = bri as i32 - bl as i32;
  let kdir = kr as i32 - kl as i32;
  let dir = if kdir != 0 { kdir } else { hdir };
  let jump = bj || kj;

  let pressed = jump && !g.jump_prev;
  g.jump_prev = jump;
  if pressed {
    g.jump_buf = 0.12;
  }

  // ---- Update (fixed timestep) ----
  if g.won {
    g.acc = 0.0;
    g.end_t += frame_dt;
    if g.end_t > 0.8 && resp.clicked() {
      *g = Game::default();
    }
  } else {
    g.acc += frame_dt;
    while g.acc >= STEP {
      g.acc -= STEP;
      g.px = g.x;
      g.py = g.y;
      g.time += STEP;

      g.coyote = if g.on_ground { 0.1 } else { g.coyote - STEP };
      g.jump_buf -= STEP;
      if g.jump_buf > 0.0 && g.coyote > 0.0 {
        g.vy = -15.0;
        g.jump_buf = 0.0;
        g.coyote = 0.0;
      }
      if !jump && g.vy < -6.0 {
        g.vy = -6.0; // short hop when released early
      }
      if dir != 0 {
        g.face = dir as f32;
      }

      // Crisp platformer horizontal movement (no car drift or auto-latch)
      let max_speed = 6.8;
      let target_vx = dir as f32 * max_speed;
      let accel = if g.on_ground {
        if dir != 0 { 85.0 } else { 110.0 } // fast start, even faster stop
      } else if dir != 0 {
        55.0 // responsive mid-air steering
      } else {
        35.0 // gentle air drag when released
      };
      let dv = target_vx - g.vx;
      let max_step = accel * STEP;
      g.vx = if dv.abs() <= max_step {
        target_vx
      } else {
        g.vx + dv.signum() * max_step
      };

      g.vy = (g.vy + 42.0 * STEP).min(20.0);

      let mut nx = g.x + g.vx * STEP;
      if hits(nx, g.y) {
        nx = if g.vx > 0.0 {
          (nx + PW).floor() - PW - 0.001
        } else {
          nx.floor() + 1.001
        };
        g.vx = 0.0;
      }
      g.x = nx;
      let mut ny = g.y + g.vy * STEP;
      g.on_ground = false;
      if hits(g.x, ny) {
        if g.vy > 0.0 {
          ny = (ny + PH).floor() - PH - 0.001;
          g.on_ground = true;
        } else {
          ny = ny.floor() + 1.001;
        }
        g.vy = 0.0;
      }
      g.y = ny;

      let (px, py) = (g.x, g.y);
      let mut dead = py > H as f32 + 2.0;
      for ty in py.floor() as i32..=(py + PH).floor() as i32 {
        for tx in px.floor() as i32..=(px + PW).floor() as i32 {
          match tile(tx, ty) {
            b'o' => {
              g.coins.insert((tx, ty));
            }
            b'^' => {
              let (fx, fy) = (tx as f32, ty as f32);
              if px + PW > fx + 0.2 && px < fx + 0.8 && py + PH > fy + 0.55 {
                dead = true;
              }
            }
            b'F' => g.won = true,
            _ => {}
          }
        }
      }

      let pvy = g.vy;
      let mut stomp = false;
      for e in g.enemies.iter_mut().filter(|e| e.alive) {
        let nx = e.x + e.dir * 2.0 * STEP;
        let front = if e.dir > 0.0 { nx + 0.8 } else { nx };
        let wall = tile(front.floor() as i32, (e.y + 0.4).floor() as i32) == b'#';
        let ledge = tile(front.floor() as i32, (e.y + 0.9).floor() as i32) != b'#';
        if wall || ledge {
          e.dir = -e.dir;
        } else {
          e.x = nx;
        }
        if px < e.x + 0.8 && px + PW > e.x && py < e.y + 0.8 && py + PH > e.y {
          if pvy > 0.0 && py + PH < e.y + 0.6 {
            e.alive = false;
            stomp = true;
          } else {
            dead = true;
          }
        }
      }
      if stomp {
        g.vy = -11.0;
      }

      if dead && !g.won {
        g.x = START.0;
        g.y = START.1;
        g.px = g.x;
        g.py = g.y;
        g.vx = 0.0;
        g.vy = 0.0;
        g.deaths += 1;
      }
      if g.won {
        break;
      }
    }
  }

  // ---- Render ----
  let a = (g.acc / STEP).clamp(0.0, 1.0);
  let rx = g.px + (g.x - g.px) * a; // smooth between steps
  let ry = g.py + (g.y - g.py) * a;
  let cam_px = (((rx - view_w * 0.4).clamp(0.0, (W as f32 - view_w).max(0.0))) * ts).round();
  let sx = |wx: f32| r.left() + wx * ts - cam_px;
  let sy = |wy: f32| oy + wy * ts;

  painter.rect_filled(r, 0.0, Color32::from_rgb(120, 190, 255));
  for i in 0..8 {
    let wx = (i as f32 * 10.0 * ts - cam_px * 0.4).rem_euclid(80.0 * ts) - 8.0 * ts;
    painter.circle_filled(
      Pos2::new(r.left() + wx, sy(10.0)),
      ts * (3.0 + (i % 3) as f32),
      Color32::from_rgb(110, 190, 140),
    );
  }

  let first = (cam_px / ts).floor() as i32;
  let last = first + view_w.ceil() as i32 + 1;
  for ty in 0..H {
    for tx in first..=last {
      let (x, y) = (sx(tx as f32), sy(ty as f32));
      match tile(tx, ty) {
        b'#' => {
          painter.rect_filled(
            Rect::from_min_size(Pos2::new(x, y), Vec2::splat(ts)),
            0.0,
            Color32::from_rgb(150, 100, 60),
          );
          if tile(tx, ty - 1) != b'#' {
            painter.rect_filled(
              Rect::from_min_size(Pos2::new(x, y), Vec2::new(ts, ts * 0.25)),
              0.0,
              Color32::from_rgb(80, 180, 80),
            );
          }
        }
        b'^' => {
          let pts = vec![
            Pos2::new(x, y + ts),
            Pos2::new(x + ts * 0.5, y + ts * 0.5),
            Pos2::new(x + ts, y + ts),
          ];
          painter.add(Shape::convex_polygon(
            pts,
            Color32::LIGHT_GRAY,
            Stroke::NONE,
          ));
        }
        b'o' if !g.coins.contains(&(tx, ty)) => {
          let bob = (g.time * 4.0 + tx as f32).sin() * ts * 0.06;
          let c = Pos2::new(x + ts * 0.5, y + ts * 0.5 + bob);
          painter.circle_filled(c, ts * 0.24, Color32::from_rgb(255, 205, 40));
          painter.circle_filled(c, ts * 0.11, Color32::from_rgb(255, 240, 150));
        }
        b'F' => {
          painter.rect_filled(
            Rect::from_min_size(Pos2::new(x + ts * 0.45, y), Vec2::new(ts * 0.1, ts)),
            0.0,
            Color32::from_gray(235),
          );
          if tile(tx, ty - 1) != b'F' {
            let pts = vec![
              Pos2::new(x + ts * 0.55, y + ts * 0.05),
              Pos2::new(x + ts * 1.3, y + ts * 0.35),
              Pos2::new(x + ts * 0.55, y + ts * 0.65),
            ];
            painter.add(Shape::convex_polygon(
              pts,
              Color32::from_rgb(230, 60, 70),
              Stroke::NONE,
            ));
          }
        }
        _ => {}
      }
    }
  }

  for e in g.enemies.iter().filter(|e| e.alive) {
    let body = Rect::from_min_size(Pos2::new(sx(e.x), sy(e.y)), Vec2::splat(ts * 0.8));
    painter.rect_filled(body, ts * 0.2, Color32::from_rgb(140, 70, 200));
    for kx in [0.28, 0.72] {
      let eye = Pos2::new(
        body.left() + body.width() * kx,
        body.top() + body.height() * 0.38,
      );
      painter.circle_filled(eye, ts * 0.09, Color32::WHITE);
      painter.circle_filled(
        eye + Vec2::new(e.dir * ts * 0.03, 0.0),
        ts * 0.04,
        Color32::BLACK,
      );
    }
  }

  let body = Rect::from_min_size(Pos2::new(sx(rx), sy(ry)), Vec2::new(PW * ts, PH * ts));
  painter.rect_filled(body, ts * 0.2, Color32::from_rgb(235, 70, 70));
  for kx in [0.3, 0.7] {
    let eye = Pos2::new(
      body.left() + body.width() * kx + g.face * ts * 0.05,
      body.top() + body.height() * 0.3,
    );
    painter.circle_filled(eye, ts * 0.1, Color32::WHITE);
    painter.circle_filled(
      eye + Vec2::new(g.face * ts * 0.04, 0.0),
      ts * 0.05,
      Color32::BLACK,
    );
  }

  painter.text(
    r.left_top() + Vec2::new(14.0, 10.0),
    Align2::LEFT_TOP,
    format!(
      "Coins {}   Deaths {}   {:.1}s",
      g.coins.len(),
      g.deaths,
      g.time
    ),
    FontId::proportional(unit * 0.05),
    Color32::from_rgb(20, 30, 60),
  );

  // touch buttons
  let (lon, ron) = (dir < 0, dir > 0);
  let tri = |c: Pos2, d: Vec2, on: bool| {
    painter.circle_filled(c, br, Color32::from_black_alpha(if on { 120 } else { 60 }));
    let s = br * 0.5;
    let perp = Vec2::new(-d.y, d.x);
    let pts = vec![
      c + d * s,
      c - d * s * 0.6 + perp * s * 0.8,
      c - d * s * 0.6 - perp * s * 0.8,
    ];
    painter.add(Shape::convex_polygon(
      pts,
      Color32::from_white_alpha(220),
      Stroke::NONE,
    ));
  };
  tri(left_c, Vec2::new(-1.0, 0.0), lon);
  tri(right_c, Vec2::new(1.0, 0.0), ron);
  tri(jump_c, Vec2::new(0.0, -1.0), jump);

  if g.won {
    painter.rect_filled(r, 0.0, Color32::from_black_alpha(150));
    painter.text(
      r.center() - Vec2::new(0.0, unit * 0.06),
      Align2::CENTER_CENTER,
      "You Win!",
      FontId::proportional(unit * 0.1),
      Color32::WHITE,
    );
    painter.text(
      r.center() + Vec2::new(0.0, unit * 0.05),
      Align2::CENTER_CENTER,
      format!(
        "{} coins, {} deaths, {:.1}s - tap to replay",
        g.coins.len(),
        g.deaths,
        g.time
      ),
      FontId::proportional(unit * 0.05),
      Color32::LIGHT_GRAY,
    );
  }

  ui.ctx().request_repaint();
}

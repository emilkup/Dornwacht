mod hud;
use crate::{
    Action, App, Menu,
    art::{ACCENTS, Art, rgb},
    game::*,
};
use macroquad::prelude::*;

const W: f32 = 1280.;
const H: f32 = 880.;
const ORIGIN: Vec2 = vec2(80., 80.);
const CELL: f32 = 80.;
const BOARD: Rect = Rect {
    x: 80.,
    y: 80.,
    w: 1120.,
    h: 720.,
};
const BG: u32 = 0x1b1529;
const PANEL: u32 = 0x2d2337;
const TILE: u32 = 0x493245;
const EDGE: u32 = 0x955745;
const BONE: u32 = 0xffefcb;
const DIM: u32 = 0xe6c6a9;
const GOLD: u32 = 0xffcd6f;
const MINT: u32 = 0x89e2be;
const RED: u32 = 0xff807b;
const NAMES: [&str; 4] = ["Pfeilturm", "Kanone", "Frostturm", "Blitzturm"];
const DESC: [&str; 4] = [
    "Schnelle Einzeltreffer",
    "Flächenschaden",
    "Halbiert das Tempo",
    "Trifft bis zu 3 Gegner",
];

fn viewport() -> Vec2 {
    let screen = vec2(screen_width().max(1.), screen_height().max(1.));
    view_size(screen)
}

fn view_size(screen: Vec2) -> Vec2 {
    screen / (screen.x / W).min(screen.y / H)
}

pub fn camera() -> Camera2D {
    game_camera(viewport())
}

fn game_camera(view: Vec2) -> Camera2D {
    Camera2D {
        target: vec2(W, H) / 2.,
        zoom: vec2(2., 2.) / view,
        ..Default::default()
    }
}

#[test]
fn camera_keeps_the_board_square_and_clickable() {
    for screen in [
        vec2(1120., 770.),
        vec2(3024., 1964.),
        vec2(3440., 1440.),
        vec2(768., 1024.),
    ] {
        let camera = game_camera(view_size(screen));
        let matrix = camera.matrix();
        let step = screen * camera.zoom * (CELL / 2.);
        assert!((step.x - step.y).abs() < 0.001);
        for corner in [Vec2::ZERO, vec2(W, H)] {
            let clip = matrix.transform_point3(corner.extend(0.));
            assert!(clip.abs().max_element() < 1.0001);
        }
        for x in 0..COLS {
            for y in 0..ROWS {
                let expected = (pos(center((x, y))) - vec2(W, H) * 0.5) * step / CELL;
                let clip = expected * vec2(2., -2.) / screen;
                let world = matrix
                    .inverse()
                    .transform_point3(clip.extend(0.))
                    .truncate();
                assert_eq!(mouse_tile(world), (x, y));
            }
        }
    }
}

pub struct Assets {
    sky: Texture2D,
    art: Art,
    title: Font,
}
impl Assets {
    pub fn new(book: &Book) -> Self {
        Self {
            sky: crate::sky::panorama(),
            art: Art::new(book),
            title: load_ttf_font_from_bytes(include_bytes!("../assets/Jersey10-Regular.ttf"))
                .unwrap(),
        }
    }
}
fn rect(x: f32, y: f32, w: f32, h: f32, col: u32) {
    draw_rectangle(x, y, w, h, rgb(col));
}
fn fade(n: u32, a: f32) -> Color {
    Color { a, ..rgb(n) }
}
fn inset(r: Rect, n: f32) -> Rect {
    Rect::new(r.x + n, r.y + n, r.w - 2. * n, r.h - 2. * n)
}
fn patch(r: Rect, col: u32) {
    let Rect { x, y, w, h } = r;
    rect(x + 7., y, w - 14., h, col);
    rect(x, y + 7., w, h - 14., col);
    rect(x + 3., y + 3., w - 6., h - 6., col);
}
fn panel(r: Rect, fill: u32, stroke: u32) {
    patch(Rect::new(r.x, r.y + 4., r.w, r.h), 0x110e1a);
    patch(r, 0x1b1120);
    patch(inset(r, 3.), stroke);
    patch(inset(r, 5.), BG);
    patch(inset(r, 7.), fill);
    rect(
        r.x + 11.,
        r.y + 3.,
        r.w - 22.,
        2.,
        if stroke == GOLD { 0xffedb5 } else { 0xd39360 },
    );
    for x in [r.x + 7., r.x + r.w - 10.] {
        for y in [r.y + 7., r.y + r.h - 10.] {
            rect(x, y, 3., 3., stroke);
        }
    }
}
fn gem(x: f32, y: f32, s: f32, col: u32) {
    draw_poly(x, y, 4, s, 0., rgb(col));
}
fn sprite(tex: &Texture2D, x: f32, y: f32, w: f32, h: f32, tint: Color) {
    draw_texture_ex(
        tex,
        (x - w / 2.).round(),
        (y - h / 2.).round(),
        tint,
        DrawTextureParams {
            dest_size: Some(vec2(w, h)),
            ..Default::default()
        },
    );
}
fn coin(x: f32, y: f32) {
    for (dx, dy, w, h, c) in [
        (-8., -5., 16., 12., 0x9d5524),
        (-6., -7., 12., 16., 0xb56a2b),
        (-8., -4., 16., 9., 0xffb837),
        (-5., -7., 10., 14., 0xffc64a),
        (-4., -4., 8., 9., 0xe68c24),
        (-5., -7., 10., 2., 0xffec94),
        (-8., -4., 2., 6., 0xffea95),
        (-2., -3., 3., 7., 0xffda62),
    ] {
        rect(x + dx, y + dy, w, h, c);
    }
}
fn heart(x: f32, y: f32) {
    for (i, w) in [4., 5., 5., 5., 4., 3., 2., 1.].iter().enumerate() {
        rect(x - w * 2., y - 7. + 2. * i as f32, w * 4., 2., 0xe4575d);
    }
    rect(x - 2., y - 7., 4., 2., BG);
    rect(x - 6., y - 5., 4., 2., 0xffb092);
}
fn flag(x: f32, y: f32, color: u32) {
    rect(x - 6., y - 10., 2., 22., 0xe2be7e);
    for j in 0..6 {
        rect(
            x - 4.,
            y - 9. + j as f32 * 2.,
            13. - (j as f32 - 2.5).abs() * 1.8,
            2.,
            color,
        );
    }
    gem(x - 5., y - 11., 2.8, GOLD);
}
// Flat recessed readouts, stitched map standards, and raised controls use
// different silhouettes, even when the map behind them is very bright.
fn plaque(r: Rect) {
    patch(r, 0x150f20);
    patch(inset(r, 2.), 0x614152);
    patch(inset(r, 4.), 0x231b30);
    rect(r.x + 10., r.y + 3., r.w - 20., 1., 0xa67051);
}
fn banner(x: f32, y: f32, w: f32, h: f32, level: usize) {
    let (base, shadow) = [
        (0x802741, 0x541e39),
        (0x99422f, 0x6a2b31),
        (0x265b8a, 0x203863),
        (0x26515b, 0x192f4c),
        (0x9b2b2c, 0x631c31),
        (0x513782, 0x342763),
    ][level];
    for side in [-1., 1.] {
        for j in 0..22 {
            let notch = (j as f32 - 10.5).abs() * 1.7;
            let u = x + side * (w / 2. + 18.);
            rect(
                if side > 0. { u - 23. } else { u - 12. - notch },
                y + h - 65. + j as f32 * 2.,
                35. + notch,
                2.,
                if j == 1 || j == 20 { 0xe3aa6c } else { shadow },
            );
        }
    }
    for (dy, dx, color) in [
        (6., 4., 0x190f25),
        (2., 2., 0xf7b457),
        (0., 0., shadow),
        (-4., -4., base),
    ] {
        let half = w / 2. + dx;
        rect(x - half, y, half * 2., h + dy, color);
        for i in 0..5 {
            rect(
                x - half + i as f32 * 7.,
                y + h + dy + i as f32 * 2.,
                half * 2. - i as f32 * 14.,
                2.,
                color,
            );
        }
    }
    for sign in [-1., 1.] {
        let u = x + sign * (w / 2. - 9.);
        for i in 0..(h / 8.) as i32 {
            rect(u, y + i as f32 * 8., 2., 5., 0xce905a);
        }
        gem(u, y + h - 5., 4., GOLD);
    }
}
fn brackets(p: Vec2, s: f32, c: u32) {
    for h in [-1., 1.] {
        for v in [-1., 1.] {
            let pt = p + vec2(h, v) * s;
            for (w, col) in [(7., BG), (3., c)] {
                draw_line(pt.x, pt.y, pt.x - h * 16., pt.y, w, rgb(col));
                draw_line(pt.x, pt.y, pt.x, pt.y - v * 16., w, rgb(col));
            }
        }
    }
}
fn star(x: f32, y: f32, size: f32, col: u32) {
    let unit = size / 7.;
    for (j, half) in [0, 0, 1, 1, 2, 7, 6, 5, 4, 3, 4, 4, 5].iter().enumerate() {
        let h = *half as f32;
        let v = y + (j as f32 - 6.) * unit;
        let gap = if j < 11 {
            0.
        } else {
            (j as f32 - 10.) * 2. - 1.
        };
        let tone = if col == GOLD && j < 6 {
            0xffeea8
        } else if col == GOLD && j >= 10 {
            0xdc8342
        } else {
            col
        };
        for side in [-1., 1.] {
            rect(
                x + if side < 0. {
                    -(h + 0.5) * unit
                } else {
                    gap * unit
                },
                v,
                (h + 0.5 - gap) * unit,
                unit + 0.2,
                tone,
            );
        }
    }
}
fn pos(p: Vec2) -> Vec2 {
    ORIGIN + p * CELL
}
pub fn to_board(p: Vec2) -> Vec2 {
    (p - ORIGIN) / CELL
}
fn mouse_tile(p: Vec2) -> Tile {
    let v = to_board(p);
    (v.x.floor() as i32, v.y.floor() as i32)
}

struct Ui<'a> {
    a: &'a Assets,
    mouse: Vec2,
    click: Option<Action>,
    down: bool,
}
impl Ui<'_> {
    fn text(&self, s: &str, x: f32, y: f32, size: f32, col: u32) {
        self.write(s, vec2(x, y), (size * 1.35).round(), rgb(col), false);
    }
    fn center(&self, s: &str, x: f32, y: f32, size: f32, col: u32) {
        self.write(s, vec2(x, y), (size * 1.35).round(), rgb(col), true);
    }
    fn write(&self, s: &str, at: Vec2, size: f32, color: Color, centered: bool) {
        let font = &self.a.title;
        let fs = size as u16;
        let x = if centered {
            at.x - measure_text(s, Some(font), fs, 1.).width / 2.
        } else {
            at.x
        };
        draw_text_ex(
            s,
            x.round(),
            at.y.round(),
            TextParams {
                font: Some(font),
                font_size: fs,
                color,
                ..Default::default()
            },
        );
    }
    fn hit(&mut self, r: Rect, a: Action) -> bool {
        if !r.contains(self.mouse) {
            return false;
        }
        if self.down {
            self.click = Some(a);
        }
        true
    }
    fn label(&self, s: &str, x: f32, y: f32, size: f32, col: u32) {
        self.write(s, vec2(x, y + 2.), size, rgb(0x211023), true);
        self.write(s, vec2(x, y), size, rgb(col), true);
    }
    fn button(&mut self, r: Rect, text: &str, act: Action, primary: bool) {
        let over = self.hit(r, act);
        let y = if over { r.y - 3. } else { r.y };
        let r = Rect { y, ..r };
        let color = match (primary, over) {
            (true, true) => 0xe97534,
            (true, false) => 0xc14b2d,
            (false, true) => 0x684554,
            (false, false) => TILE,
        };
        panel(r, color, if primary || over { GOLD } else { EDGE });
        rect(
            r.x + 11.,
            y + 7.,
            r.w - 22.,
            3.,
            if primary { 0xff9951 } else { 0x885463 },
        );
        rect(
            r.x + 11.,
            y + r.h - 11.,
            r.w - 22.,
            4.,
            if primary { 0x892f2c } else { 0x322338 },
        );
        self.label(
            text,
            r.x + r.w * 0.5,
            y + r.h * 0.5 + r.h * 0.16,
            r.h * 0.56,
            BONE,
        );
    }
    fn weather(&self, level: usize, t: f32) {
        if level == 1 {
            for (i, (x, y)) in crate::art::MILLS.iter().enumerate() {
                let at = vec2(*x as f32, (*y - 42) as f32) * 2.5;
                draw_texture_ex(
                    &self.a.art.sails,
                    at.x - 97.5,
                    at.y - 97.5,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(195., 195.)),
                        rotation: t * 0.52 + i as f32 * 0.4,
                        ..Default::default()
                    },
                );
            }
        }
        if level == 4 {
            for (x, y, w) in crate::art::VENTS {
                let base = vec2(x as f32, (y - w) as f32) * 2.5;
                for i in 0..16 {
                    let f = i as f32;
                    let age = (t * 0.8 + f * 0.39).fract();
                    let at = base + vec2((f * 76.).sin() * age * 65., -age * (1. - age) * 280.);
                    draw_rectangle(at.x, at.y, 5., 5., fade(0xffcb49, 1. - age));
                }
            }
        } else {
            for i in 0..if level == 2 { 138 } else { 46 } {
                let f = i as f32;
                let x = (f * 177.43 + t * 8. + (t + f).cos() * 6.).rem_euclid(W);
                let y =
                    (f * 73.9 + t * if level == 2 { 38. + f % 22. } else { -12. }).rem_euclid(H);
                let color = [0xffdc56, 0xffcb55, 0xffffff, 0xafffa5, 0xffce73, 0xebe2ff][level];
                let alpha = 0.46 + 0.44 * (t * 2. + f).sin();
                let side = if i % 3 == 0 { 5. } else { 3. };
                if level == 3 {
                    draw_circle(x, y, 10., fade(color, alpha * 0.15));
                }
                draw_rectangle(x, y, side, side, fade(color, alpha));
                if level == 5 && i % 3 == 0 {
                    draw_rectangle(x - 4., y + 1., 12., 2., fade(color, alpha));
                    draw_rectangle(x + 1., y - 4., 2., 12., fade(color, alpha));
                }
            }
        }
    }
    fn field(&mut self, app: &App, book: &Book) {
        let g = &app.game;
        let m = &book.levels[g.level];
        let time = app.clock;
        let a = &self.a.art;
        sprite(&a.maps[g.level], 640., 440., 1280., 880., WHITE);
        for j in 0..15 {
            let d = j as f32 * 8.;
            let color = fade(0x110b24, 0.42 * (1. - d / 120.).powi(2));
            draw_rectangle(0., d, W, 8., color);
            draw_rectangle(0., H - 8. - d, W, 8., color);
            draw_rectangle(d, 0., 8., H, color);
            draw_rectangle(W - 8. - d, 0., 8., H, color);
        }
        self.weather(g.level, time);
        let start = pos(center(m.path[0]));
        let end = pos(center(*m.path.last().unwrap()));
        // Entry standard and keep.
        let dir = if m.path[0].0 == COLS - 1 { -1. } else { 1. };
        let pole = start.x - 13. * dir;
        draw_ellipse(pole, start.y + 8., 17., 7., 0., fade(0x291822, 0.42));
        rect(pole - 3., start.y - 51., 6., 61., 0x562e2e);
        rect(pole - 2., start.y - 51., 2., 57., 0xffcd6b);
        for i in 0..15 {
            let shift = ((time * 3. + i as f32 * 0.15).sin() * 3.).round();
            let width = 37. - (i as f32 - 6.).abs() * 2. + shift;
            rect(
                if dir > 0. {
                    pole + 3.
                } else {
                    pole - width - 3.
                },
                start.y - 46. + i as f32 * 2.,
                width,
                2.,
                if i < 2 { 0xffb060 } else { 0xd64b3a },
            );
        }
        gem(pole, start.y - 52., 6., GOLD);
        let keep_x = end.x;
        draw_ellipse(keep_x, end.y + 18., 50., 14., 0., fade(0x221b32, 0.46));
        sprite(&a.castle, keep_x, end.y - 27., 104., 130., WHITE);
        flag(keep_x + 6., end.y - 99., MINT);
        if g.phase == Phase::Ready {
            for i in (1..m.path.len() - 1).step_by(4) {
                let mid = pos(center(m.path[i]));
                let dir = (center(m.path[i + 1]) - center(m.path[i])).normalize();
                let perp = vec2(-dir.y, dir.x);
                let mut top = mid + dir * (4. + (time * 2.).sin() * 3.);
                if i == m.path.len() - 2 {
                    top -= dir * 6.;
                }
                for sign in [-1., 1.] {
                    let from = top - dir * 7. + perp * sign * 7.;
                    draw_line(from.x, from.y, top.x, top.y, 4., fade(0x67452b, 0.6));
                }
            }
        }
        let hud = hud::over_controls(app, self.mouse);
        let hover = BOARD.contains(self.mouse) && !hud;
        let tile = mouse_tile(self.mouse);
        let selected = g.tower_at(tile);
        if hover && self.down {
            self.click = Some(if app.route.is_some() {
                Action::Trace(to_board(self.mouse))
            } else if app.casting {
                Action::Cast(to_board(self.mouse))
            } else {
                Action::Board(tile)
            });
        }
        let mut ghost = None;
        if let Some(route) = &app.route {
            if route.started() {
                frost_path(route, route.length(), true);
                range(
                    pos(route.at(route.length())),
                    flight::RADIUS * CELL,
                    0x83fcff,
                );
            } else if hover {
                range(self.mouse, flight::RADIUS * CELL, 0x83fcff);
            }
        } else if app.casting && hover {
            range(self.mouse, METEOR_RADIUS * CELL, 0xff7840);
            draw_circle_lines(self.mouse.x, self.mouse.y, 25., 3., rgb(0xffcc53));
            for i in 0..4 {
                let ray = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_2 + time * 0.7);
                let a = self.mouse + ray * 14.;
                let z = self.mouse + ray * 34.;
                draw_line(a.x, a.y, z.x, z.y, 4., rgb(0xffce73));
            }
        } else if let Some(i) = app.inspected {
            let t = &g.towers[i];
            range(
                pos(center(t.tile)),
                t.range(&book.weapons[t.kind]) * CELL,
                ACCENTS[t.kind],
            );
        } else if let Some(k) = app.selected
            && hover
            && selected.is_none()
        {
            let w = &book.weapons[k];
            let point = pos(center(tile));
            let can = m.buildable(tile) && g.gold >= w.cost;
            let col = if can { 0xb9ffae } else { RED };
            range(point, w.range_tiles * CELL, col);
            for x in 1..COLS {
                for y in 1..ROWS {
                    let p = pos(vec2(x as f32, y as f32));
                    if p.distance(point) < w.range_tiles * CELL {
                        draw_rectangle(p.x - 2., p.y - 2., 4., 4., fade(0xffffcd, 0.50));
                    }
                }
            }
            brackets(point, 34., col);
            if can {
                ghost = Some((k, point));
            }
        }
        for (i, t) in g.towers.iter().enumerate() {
            let p = pos(center(t.tile));
            draw_ellipse(p.x, p.y + 23., 36., 13., 0., fade(0x14222a, 0.54));
            for (dy, w, c) in [
                (20., 32., 0x211c35),
                (17., 33., 0x46415b),
                (13., 31., 0x979498),
                (11., 27., 0x545168),
            ] {
                draw_ellipse(p.x, p.y + dy, w, 8., 0., rgb(c));
            }
            if app.inspected == Some(i) || selected == Some(i) && hover {
                brackets(p, 35., GOLD);
            }
            let pulse = (t.cooldown * t.rate(&book.weapons[t.kind]) - 0.82).max(0.) * 32.;
            sprite(
                a.tower(t.kind, t.rank),
                p.x,
                p.y - 10. + pulse * 0.5,
                72.,
                80. - pulse,
                WHITE,
            );
            for j in 0..t.rank {
                let x = p.x + (j as f32 - (t.rank - 1) as f32 * 0.5) * 10.;
                gem(x, p.y + 25., 6., BG);
                gem(x, p.y + 25., 4., GOLD);
            }
        }
        if let Some((k, p)) = ghost {
            sprite(&a.towers[k], p.x, p.y - 10., 72., 80., fade(0xffffff, 0.70));
        }
        let fraction = app.elapsed / DT;
        if let Some(dragon) = &g.flight {
            frost_path(&dragon.route, dragon.visual_distance(fraction), false);
        }
        // Offset runners slightly on the road so they can be seen passing
        // the heavy units. Sort by ground contact for consistent occlusion.
        let mut actors: Vec<_> = g
            .enemies
            .iter()
            .map(|e| {
                let d = e.previous_distance + (e.distance - e.previous_distance) * fraction;
                let (at, dir) = m.travel(d);
                let p = pos(at) + dir.perp() * [0., -9., 5., 3.][e.kind];
                let feet = p + vec2(0., [15., 14., 21., 27.][e.kind]);
                (feet, e, dir, e.gait(d))
            })
            .collect();
        actors.sort_unstable_by(|a, b| a.0.y.total_cmp(&b.0.y));
        for (feet, e, dir, stride) in actors {
            let size = [42., 45., 53., 68.][e.kind];
            let y = feet.y - [58., 53., 69., 94.][e.kind];
            let frozen = e.frozen > 0.;
            let cold = frozen || e.slow_time > 0.;
            let land = if e.kind == 1 {
                (stride - 0.1).rem_euclid(1.)
            } else {
                stride
            };
            let contact = (land * 2.).fract();
            let shade = 0.9 + 0.1 * (std::f32::consts::TAU * contact).cos();
            draw_ellipse(
                feet.x,
                feet.y,
                size * 0.46 * shade,
                5. + size * 0.035,
                0.,
                fade(0x2a1320, 0.48 * shade),
            );
            if cold {
                draw_ellipse(feet.x, feet.y, size * 0.49, 7., 0., fade(0x81edff, 0.66));
            }
            if !frozen && contact < 0.7 {
                let t = contact / 0.7;
                let dust = [0xf9cd89, 0xffd489, 0xeaffff, 0xc0ebe1, 0xff8840, 0xffdcff][g.level];
                let side = if land >= 0.5 { 1. } else { -1. };
                for j in -1..=1 {
                    let step = j as f32;
                    let at = feet - dir * (size * (0.12 + t * 0.39))
                        + vec2(side * 6. + step * 10. * t, -t * (10. + 5. * step));
                    let w = (1. - t) * (if e.kind >= 2 { 7. } else { 5. });
                    draw_rectangle(at.x, at.y, w, w, fade(dust, 0.8 * (1. - t)));
                }
            }
            let knock = e.flash * 28.;
            a.motion
                .draw(e.kind, feet - dir * knock, dir, stride, frozen);
            if frozen {
                for j in -2..=2 {
                    let i = j as f32;
                    let root = feet + vec2(i * size * 0.17, 2.);
                    let h = (11. + i.abs() * 6. + (i * 9.).sin() * 4.) * (e.frozen * 4.).min(1.);
                    let tip = root + vec2(i * 3., -h);
                    draw_triangle(
                        root - vec2(7., 0.),
                        tip,
                        root + vec2(7., 0.),
                        fade(0x40b8f5, 0.88),
                    );
                    draw_triangle(root - vec2(6., 0.), tip, root, fade(0xd8ffff, 0.95));
                }
            }
            if e.flash > 0. {
                let hit = feet - vec2(0., size * 0.5);
                draw_circle(hit.x, hit.y, 10., fade(0xffffcc, 0.4 * e.flash * 10.));
            }
            if e.kind == 3
                || e.hp < e.max_hp
                || self.mouse.distance(feet - vec2(0., size * 0.45)) < size * 0.65
            {
                let w = size * 0.92;
                rect(feet.x - w / 2. - 1.5, y - 1.5, w + 3., 7., 0x211c29);
                rect(feet.x - w / 2., y, w, 4., 0x733642);
                rect(
                    feet.x - w / 2.,
                    y,
                    w * e.hp / e.max_hp,
                    4.,
                    if cold {
                        0x80eaff
                    } else if e.kind == 3 {
                        0xffac49
                    } else {
                        0x9bec65
                    },
                );
            }
        }
        for sh in &g.shots {
            let p = pos(sh.pos);
            let d = (sh.dest - sh.pos).normalize_or_zero();
            let cross = vec2(d.y, -d.x);
            let tail = p - d * 18.;
            match sh.kind {
                0 => {
                    draw_line(p.x, p.y, tail.x, tail.y, 5., rgb(0x392937));
                    draw_line(p.x, p.y, tail.x, tail.y, 2., rgb(0xffdf8d));
                    draw_triangle(
                        p + d * 7.,
                        p - d * 4. + cross * 5.,
                        p - d * 4. - cross * 5.,
                        rgb(0xfff6d2),
                    );
                    for side in [-1., 1.] {
                        let tip = tail - d * 4. + cross * 4. * side;
                        draw_line(tail.x, tail.y, tip.x, tip.y, 4., rgb(0x8ede69));
                    }
                }
                1 => {
                    for i in 1..5 {
                        let v = p - d * i as f32 * 6.;
                        draw_circle(
                            v.x,
                            v.y,
                            8. - i as f32,
                            fade(0xff9035, 0.64 - i as f32 * 0.12),
                        );
                    }
                    draw_circle(p.x, p.y, 9., rgb(BG));
                    draw_circle(p.x - 1., p.y - 1., 6., rgb(0x555068));
                    rect(p.x - 5., p.y - 5., 5., 4., 0xffdfb8);
                }
                _ => {
                    draw_line(p.x, p.y, tail.x, tail.y, 6., rgb(ACCENTS[sh.kind]));
                    draw_circle(p.x, p.y, 13., fade(ACCENTS[sh.kind], 0.32));
                    gem(p.x, p.y, 9., ACCENTS[sh.kind]);
                    gem(p.x, p.y, 5., BONE);
                }
            }
        }
        for (fx, age) in &app.fx {
            let t = *age;
            match *fx {
                Effect::Hit(p, k) if t < 0.24 => {
                    let at = pos(p);
                    let radius = if k == 1 { 100. } else { 24. };
                    burst(at, t, ACCENTS[k], radius * 0.7);
                    draw_circle_lines(
                        at.x,
                        at.y,
                        4. + radius * t / 0.24,
                        3.,
                        fade(ACCENTS[k], 1. - t / 0.24),
                    );
                }
                Effect::Bolt(a, b) if t < 0.2 => {
                    let (p, q) = (pos(a), pos(b));
                    let m = p.lerp(q, 0.5) + vec2(7., -9.);
                    for (a, b) in [(p, m), (m, q)] {
                        draw_line(a.x, a.y, b.x, b.y, 6., rgb(0xb171fa));
                        draw_line(a.x, a.y, b.x, b.y, 2., WHITE);
                    }
                }
                Effect::Kill(p, n) | Effect::Leak(p, n) => {
                    let kill = matches!(fx, Effect::Kill(..));
                    let at = pos(p) - vec2(10., 10. + t * 52.);
                    let s = if kill {
                        format!("+{n}")
                    } else {
                        format!("-{n}")
                    };
                    self.text(&s, at.x + 1., at.y + 2., 18., BG);
                    self.text(&s, at.x, at.y, 18., if kill { GOLD } else { RED });
                    if t < 0.24 {
                        burst(pos(p), t, GOLD, 44.);
                    }
                }
                _ => {}
            }
        }
        if let Some(flight) = &g.flight {
            let d = flight.visual_distance(fraction);
            let line = &flight.route;
            let ground = pos(line.at(d));
            let tangent = line.at(d + 0.38) - line.at(d - 0.38);
            let alpha = ((d + 0.9) / 0.8)
                .min((line.length() + 1.8 - d) / 1.8)
                .clamp(0., 1.);
            if (0.0..=line.length()).contains(&d) {
                let jet = ground + tangent.normalize_or_zero() * 57. - vec2(0., 39.);
                for i in 0..15 {
                    let u = i as f32 / 14.;
                    let at = jet.lerp(ground, u);
                    draw_circle(at.x, at.y, 3. + u * 18., fade(0x56faff, 0.42 - 0.3 * u));
                    draw_circle(at.x, at.y, 2. + u * 6., fade(0xeaffff, 0.8 - 0.48 * u));
                }
            }
            a.dragon.draw(ground, tangent, d * 0.52, alpha);
        }
        if let Some((p, t)) = app.meteor {
            let pt = pos(p);
            let d = (1. - t * 5.).max(0.);
            let ball = pt + vec2(390., -600.) * d;
            if t < 0.25 {
                for i in 0..20 {
                    let a = i as f32;
                    let v = ball + vec2(4., -6.) * a;
                    draw_circle(v.x, v.y, 27. - a, fade(0xff673a, (1. - a / 20.) * 0.8));
                }
                draw_circle(ball.x, ball.y, 20., rgb(0xffdf6d));
            }
            if t >= 0.15 {
                let u = (t - 0.15) / 0.57;
                let r = METEOR_RADIUS * CELL;
                draw_circle(pt.x, pt.y, r * u.sqrt(), fade(0xff9a31, 0.6 * (1. - u)));
                draw_circle_lines(
                    pt.x,
                    pt.y,
                    r * u.sqrt(),
                    12. * (1. - u),
                    fade(0xffdb63, 1. - u),
                );
                burst(pt, u * 0.24, GOLD, r);
                burst(pt, u * 0.24, 0xff6a32, r * 0.75);
            }
        }
    }
}
fn frost_path(route: &flight::Route, head: f32, preview: bool) {
    let end = head.min(route.length());
    if end < 0. {
        return;
    }
    let mut last = pos(route.at(0.));
    for i in 0..=(end * 8.).ceil() as i32 {
        let d = (i as f32 / 8.).min(end);
        let point = pos(route.at(d));
        let age = head - d;
        let opacity = if preview {
            0.82
        } else {
            (1. - age / 2.5).clamp(0., 1.)
        };
        if opacity > 0. {
            draw_line(
                last.x,
                last.y,
                point.x,
                point.y,
                if preview { 9. } else { 30. },
                fade(0x17538e, 0.40 * opacity),
            );
            draw_line(
                last.x,
                last.y,
                point.x,
                point.y,
                if preview { 4. } else { 14. },
                fade(0x6cf8ff, opacity),
            );
            if preview {
                if i % 4 == 0 {
                    gem(point.x, point.y, 5., 0xceffff);
                }
            } else {
                let dir = Vec2::from_angle(i as f32 * 2.4);
                let pt = point + dir * (14. + age * 25.);
                draw_rectangle(pt.x, pt.y - age * 14., 6., 6., fade(0xdfffff, opacity));
                if i % 2 == 0 {
                    draw_circle(
                        point.x,
                        point.y,
                        26. * opacity,
                        fade(0x89faff, 0.31 * opacity),
                    );
                }
            }
        }
        last = point;
    }
    if preview {
        gem(last.x, last.y, 11., 0x224c6d);
        gem(last.x, last.y, 8., 0xbffffb);
    }
}
fn burst(p: Vec2, t: f32, color: u32, r: f32) {
    let a = (t / 0.24).clamp(0., 1.);
    for i in 0..14 {
        let at = p + Vec2::from_angle(i as f32 * 2.4) * r * a.sqrt() * (0.5 + 0.2 * (i % 4) as f32);
        draw_rectangle(at.x, at.y, 8. - a * 5., 8. - a * 5., fade(color, 1. - a));
    }
}
fn range(p: Vec2, r: f32, col: u32) {
    let mut last = None;
    for i in 0..=96 {
        let angle = i as f32 * std::f32::consts::TAU / 96.;
        let end = p + Vec2::from_angle(angle) * r;
        let inside = BOARD.contains(end);
        let clamped = end.clamp(ORIGIN, ORIGIN + vec2(1120., 720.));
        if let Some((prev, ok)) = last {
            draw_triangle(p, clamped, prev, fade(col, 0.12));
            if inside && ok {
                draw_line(prev.x, prev.y, clamped.x, clamped.y, 2., fade(col, 0.85));
            }
        }
        last = Some((clamped, inside));
    }
}
fn decimal(n: f32) -> String {
    format!("{n:.2}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .replace('.', ",")
}
fn stats(dmg: f32, range: f32) -> String {
    format!(
        "{} Schaden    ·    {} Felder Reichweite",
        decimal(dmg),
        decimal(range)
    )
}

impl Ui<'_> {
    fn title_screen(&mut self, app: &App) {
        crate::sky::draw(&self.a.sky, app.clock);
        let x = 388.;
        for (dy, col) in [
            (12., 0x19142b),
            (6., 0x793342),
            (0., 0xffca69),
            (-4., 0xffefb5),
        ] {
            if dy == 12. {
                for dx in [-5., 5.] {
                    for y in [275., 289.] {
                        self.write("DORNWACHT", vec2(x + dx, y), 154., rgb(col), true);
                    }
                }
            }
            self.write("DORNWACHT", vec2(x, 281. + dy), 154., rgb(col), true);
        }
        for d in [-1., 1.] {
            rect(
                if d < 0. { x - 228. } else { x + 24. },
                318.,
                204.,
                4.,
                0x712f42,
            );
            rect(
                if d < 0. { x - 228. } else { x + 24. },
                316.,
                204.,
                2.,
                GOLD,
            );
            gem(x + 228. * d, 317., 5., GOLD);
        }
        gem(x, 317., 17., 0x5d273e);
        gem(x, 317., 12., GOLD);
        gem(x, 317., 7., 0xe33d35);
        let resume = app.game.wave > 0 || !app.game.towers.is_empty();
        self.button(
            Rect::new(237., 382., 302., 74.),
            if resume { "Fortsetzen" } else { "Spielen" },
            Action::Enter,
            true,
        );
        self.button(
            Rect::new(237., 474., 302., 64.),
            "Kartenwahl",
            Action::Maps,
            false,
        );
        self.icon_button(
            1216.,
            816.,
            Action::Audio,
            if app.sound { 1 } else { 2 },
            "Effekte  [M]",
        );
        self.icon_button(
            1144.,
            816.,
            Action::Music,
            if app.music { 4 } else { 5 },
            "Musik  [N]",
        );
        self.fullscreen_button(1072., 816., app);
        for i in 0..55 {
            let f = i as f32;
            let phase = (f * 74.2 + app.clock * (18. + f % 16.)).rem_euclid(400.);
            let px = (f * 182.7 + phase * 0.42 + (phase * 0.023 + f).sin() * 12.) % 1280.;
            draw_rectangle(px, 888. - phase, 4., 4., fade(0xffbf55, 1. - phase / 410.));
        }
    }
    fn fullscreen_button(&mut self, x: f32, y: f32, app: &App) {
        let (icon, hint) = if app.fullscreen {
            (7, "Fenster  [F]")
        } else {
            (6, "Vollbild  [F]")
        };
        self.icon_button(x, y, Action::Fullscreen, icon, hint);
    }
    fn icon_button(&mut self, x: f32, y: f32, action: Action, icon: u8, hint: &str) {
        let r = Rect::new(x - 29., y - 29., 58., 58.);
        let hot = self.hit(r, action);
        panel(
            r,
            if hot { 0x704250 } else { PANEL },
            if hot { GOLD } else { EDGE },
        );
        match icon {
            0 => {
                for dx in [-10., 3.] {
                    rect(x + dx, y - 12., 7., 24., BONE);
                }
            }
            1 | 2 => {
                rect(x - 13., y - 5., 7., 11., BONE);
                for i in 0..4 {
                    let n = i as f32 * 2.;
                    rect(x - 7. + n, y - 6. - n, 2., 12. + n * 2., BONE);
                }
                if icon == 1 {
                    for j in -2i32..=2 {
                        rect(
                            x + 10. - j.abs() as f32 * 2.,
                            y + 4. * j as f32 - 2.,
                            3.,
                            5.,
                            GOLD,
                        );
                    }
                } else {
                    for i in -2..=2 {
                        let d = i as f32 * 2.;
                        for s in [-1., 1.] {
                            rect(x + 8. + d, y + s * d, 3., 3., RED);
                        }
                    }
                }
            }
            3 => {
                for i in 0..3 {
                    let dx = x - 15. + 10. * i as f32;
                    let dy = y - 11. + (i % 2) as f32 * 3.;
                    rect(dx, dy, 10., 22., if i == 1 { 0xc58b53 } else { 0xffda82 });
                    rect(dx + 3., dy + 7. + (i % 2) as f32 * 4., 5., 3., 0x905837);
                }
                gem(x + 8., y - 5., 5., 0xce3a32);
            }
            4 | 5 => {
                let col = if icon == 4 { GOLD } else { DIM };
                rect(x - 6., y - 10., 3., 21., col);
                rect(x + 10., y - 13., 3., 21., col);
                for i in 0..6 {
                    rect(
                        x - 6. + i as f32 * 3.,
                        y - 10. - (i / 2) as f32,
                        4.,
                        5.,
                        col,
                    );
                }
                for (u, v) in [(-9., 10.), (7., 7.)] {
                    rect(x + u - 5., y + v - 3., 10., 7., col);
                }
                if icon == 5 {
                    for i in -5..=5 {
                        let d = i as f32 * 2.5;
                        rect(x + d - 2., y + d - 2., 5., 5., RED);
                    }
                }
            }
            6 | 7 => {
                for sx in [-1., 1.] {
                    for sy in [-1., 1.] {
                        let corner = if icon == 6 { 13. } else { 5. };
                        let sign = if icon == 6 { -1. } else { 1. };
                        let p = vec2(x + sx * corner, y + sy * corner);
                        for j in 0..5 {
                            let d = j as f32 * 2. * sign;
                            rect(p.x + sx * d - 2., p.y - 2., 4., 4., BONE);
                            rect(p.x - 2., p.y + sy * d - 2., 4., 4., BONE);
                        }
                    }
                }
            }
            _ => {}
        }
        if hot {
            let at = x.clamp(105., 1175.);
            let dy = if y < 440. { 54. } else { -54. };
            self.hint(hint, at, y + dy);
        }
    }
    fn hint(&self, s: &str, x: f32, y: f32) {
        let w = measure_text(s, Some(&self.a.title), 24, 1.).width + 32.;
        plaque(Rect::new(x - w * 0.5, y - 19., w, 38.));
        self.label(s, x, y + 7., 24., BONE);
    }
    fn key(&self, label: &str, x: f32, y: f32, width: f32) {
        let r = Rect::new(x - width / 2., y - 13., width, 26.);
        patch(r, 0x130e20);
        patch(inset(r, 2.), 0x90614e);
        patch(inset(r, 3.), 0x352438);
        self.label(label, x, y + 6., 21., BONE);
    }
    fn maps(&mut self, app: &App, b: &Book) {
        let i = app.browsing;
        let level = &b.levels[i];
        let count = b.levels.len();
        sprite(&self.a.art.maps[i], 640., 440., 1280., 880., WHITE);
        self.weather(i, app.clock);
        for (x, y) in [level.path[0], *level.path.last().unwrap()] {
            let at = pos(center((x, y)));
            if (x, y) == level.path[0] {
                flag(at.x, at.y, RED);
            } else {
                sprite(&self.a.art.castle, at.x, at.y - 27., 104., 130., WHITE);
            }
        }
        for y in 0..50 {
            let v = y as f32;
            for dy in [v * 4., H - 4. - v * 4.] {
                draw_rectangle(0., dy, W, 4., fade(BG, 0.84 * (1. - v / 50.)));
            }
        }
        self.button(
            Rect::new(25., 22., 155., 56.),
            "Zurück",
            Action::Back,
            false,
        );
        self.fullscreen_button(1228., 46., app);
        banner(640., -8., 444., 119., i);
        self.label(
            &format!("{:02}   {}", i + 1, level.name),
            640.,
            56.,
            58.,
            BONE,
        );
        self.label(
            &format!("{} Wellen", level.waves.len()),
            533.,
            94.,
            27.,
            GOLD,
        );
        heart(628., 85.);
        self.label(&level.lives.to_string(), 661., 94., 29., BONE);
        coin(715., 85.);
        self.label(&level.gold.to_string(), 759., 94., 29., GOLD);
        // Link the landmarks along an illuminated trail, with names visible
        // before selecting a world. Only the active one rises off its plinth.
        for j in 0..56 {
            let v = j as f32;
            draw_rectangle(
                0.,
                H - 5. - v * 5.,
                W,
                5.,
                fade(0x100e23, (1.28 - v / 44.).clamp(0., 0.88)),
            );
        }
        let x = 640. - (count - 1) as f32 * 84.;
        for j in 0..(count - 1) * 14 {
            let px = x + 12. * j as f32;
            rect(px, 701., 7., 4., 0x21152b);
            rect(px, 701., 7., 2., 0xdeac65);
        }
        for (j, &best) in app.stars.iter().enumerate() {
            let px = x + 168. * j as f32;
            let over = self.hit(Rect::new(px - 78., 607., 156., 162.), Action::Browse(j));
            let sel = i == j;
            let light = if sel || over { GOLD } else { 0x956356 };
            let y = if sel {
                676.
            } else if over {
                681.
            } else {
                687.
            };
            draw_ellipse(px, 701., 51., 12., 0., rgb(BG));
            draw_ellipse(px, 698., 48., 10., 0., rgb(light));
            draw_ellipse(px, 696., 45., 9., 0., rgb(PANEL));
            if sel || over {
                for k in 0..8 {
                    draw_circle(px, 669., 54. - k as f32 * 5., fade(0xffbf55, 0.065));
                }
            }
            let size = if sel || over { 104. } else { 85. };
            sprite(&self.a.art.landmarks[j], px, y - 16., size, size, WHITE);
            self.label(
                &b.levels[j].name,
                px,
                736.,
                if sel { 32. } else { 28. },
                if sel || over { GOLD } else { BONE },
            );
            for s in 0..3 {
                let dx = px + (s as f32 - 1.) * 23.;
                star(dx, 752., 11., BG);
                star(dx, 752., 9., if best > s { GOLD } else { 0x75647d });
            }
        }
        for (x, sign, next) in [
            (25., -1., (i + count - 1) % count),
            (1183., 1., (i + 1) % count),
        ] {
            let r = Rect::new(x, 403., 72., 74.);
            let hot = self.hit(r, Action::Browse(next));
            let col = if hot { GOLD } else { BONE };
            for (inset, c) in [(0., BG), (3., col)] {
                for j in -5i32..=5 {
                    let dx = sign * (7. - j.abs() as f32 * 4. + if hot { 4. } else { 0. });
                    rect(
                        x + dx + 28. + inset,
                        435. + j as f32 * 4. + inset,
                        17. - 2. * inset,
                        11. - 2. * inset,
                        c,
                    );
                }
            }
        }
        self.button(
            Rect::new(495., 790., 290., 66.),
            "Karte spielen",
            Action::Load(i),
            true,
        );
    }
    fn modal(&mut self, app: &App, b: &Book) {
        use Action::*;
        let g = &app.game;
        draw_rectangle(0., 0., W, H, fade(0x100b21, 0.72));
        let win = g.phase == Phase::Victory;
        let title = match app.menu {
            Menu::Pause => "Pause",
            Menu::Confirm(i) if i == g.level => "Neu starten?",
            Menu::Confirm(_) => "Karte wechseln?",
            _ if win => "Burg verteidigt!",
            _ => "Burg gefallen",
        };
        let short = matches!(app.menu, Menu::Confirm(_))
            || app.menu == Menu::Result && (!win || g.level + 1 == b.levels.len());
        let pause = app.menu == Menu::Pause;
        let y = if pause {
            130.
        } else if short {
            223.
        } else {
            178.
        };
        let height = if pause {
            608.
        } else if short {
            419.
        } else {
            513.
        };
        panel(Rect::new(389., y, 502., height), PANEL, GOLD);
        banner(640., y - 13., 439., 85., g.level);
        self.label(title, 640., y + 44., 51., BONE);
        let btn = |i: f32| {
            Rect::new(
                477.,
                y + if pause { 278. } else { 232. } + i * 80.,
                326.,
                64.,
            )
        };
        match app.menu {
            Menu::Confirm(i) => {
                self.label(&b.levels[i].name, 640., y + 142., 38., BONE);
                self.center(
                    "Der aktuelle Durchlauf geht verloren.",
                    640.,
                    y + 182.,
                    18.,
                    DIM,
                );
                self.button(btn(0.), "Neu beginnen", Confirm, true);
                self.button(btn(1.), "Weiterspielen", Back, false);
            }
            Menu::Pause => {
                for (j, (key, text)) in [
                    ("Leertaste", "Welle / Pause"),
                    ("Tab", "Tempo"),
                    ("1–4", "Turm wählen"),
                    ("U", "Ausbauen"),
                    ("Q", "Meteor"),
                    ("E", "Eisdrache"),
                    ("L", "Karten"),
                    ("Esc", "Abbrechen"),
                ]
                .iter()
                .enumerate()
                {
                    let x = 468. + (j % 2) as f32 * 228.;
                    let py = y + 120. + (j / 2) as f32 * 37.;
                    self.key(key, x, py, if j == 0 { 92. } else { 52. });
                    self.write(
                        text,
                        vec2(x + if j == 0 { 54. } else { 36. }, py + 8.),
                        24.,
                        rgb(BONE),
                        false,
                    );
                }
                self.button(btn(0.), "Weiterspielen", Pause, true);
                self.button(btn(1.), "Neu starten", Load(g.level), false);
                self.button(btn(2.), "Hauptmenü", Title, false);
                self.fullscreen_button(556., y + 552., app);
                self.icon_button(
                    640.,
                    y + 552.,
                    Music,
                    if app.music { 4 } else { 5 },
                    "Musik  [N]",
                );
                self.icon_button(
                    724.,
                    y + 552.,
                    Audio,
                    if app.sound { 1 } else { 2 },
                    "Effekte  [M]",
                );
            }
            _ => {
                if win {
                    for j in 0..3 {
                        star(
                            578. + j as f32 * 62.,
                            y + 136.,
                            27.,
                            if j < g.stars(b) { GOLD } else { EDGE },
                        );
                    }
                } else {
                    self.label(
                        &format!("Welle {} erreicht", g.wave),
                        640.,
                        y + 139.,
                        36.,
                        RED,
                    );
                }
                self.center(
                    &format!("{} Gegner besiegt    ·    {} Leben übrig", g.kills, g.lives),
                    640.,
                    y + 193.,
                    18.,
                    DIM,
                );
                if win && g.level + 1 < b.levels.len() {
                    self.button(btn(0.), "Nächste Karte", Load(g.level + 1), true);
                    self.button(btn(1.), "Noch einmal", Load(g.level), false);
                    self.button(btn(2.), "Karten", Maps, false);
                } else {
                    self.button(btn(0.), "Noch einmal", Load(g.level), true);
                    self.button(btn(1.), "Karten", Maps, false);
                }
            }
        }
    }
}

// Continue just the scenery outside the playfield, never the units or controls.
fn draw_margins(a: &Assets, app: &App) {
    let board = vec2(W, H);
    let gaps = (viewport() - board) * 0.5;
    let extent = gaps.max_element();
    if extent < 0.5 {
        return;
    }
    let wide = gaps.x > gaps.y;
    let texture = match app.menu {
        Menu::Title => &a.sky,
        Menu::Maps => &a.art.maps[app.browsing],
        _ => &a.art.maps[app.game.level],
    };
    let axis = if wide { Vec2::X } else { Vec2::Y };
    let dim = match app.menu {
        Menu::Title => 0.04,
        Menu::Play | Menu::Maps => 0.43,
        _ => 0.85,
    };
    for side in [-1., 1.] {
        let offset = axis * board * side;
        draw_texture_ex(
            texture,
            offset.x,
            offset.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(board),
                flip_x: wide,
                flip_y: !wide,
                ..Default::default()
            },
        );
        let depth = extent.clamp(90., 320.);
        let width = depth / 40.;
        let edge = offset.max(Vec2::ZERO);
        let strip = board * (Vec2::ONE - axis) + axis * width;
        for i in 0..40 {
            let t = i as f32 / 40.;
            let p = edge + axis * (side * depth * t + side.min(0.) * width);
            draw_rectangle(
                p.x,
                p.y,
                strip.x,
                strip.y,
                fade(0x0b121a, dim + (1. - dim) * t.sqrt()),
            );
        }
        if extent > depth {
            let p = edge + axis * if side < 0. { -extent } else { depth };
            let size = board * (Vec2::ONE - axis) + axis * (extent - depth);
            rect(p.x, p.y, size.x, size.y, 0x0b121a);
        }
    }
}

pub fn draw(a: &Assets, b: &Book, app: &App, mouse: Vec2) -> Option<Action> {
    draw_margins(a, app);
    let down = is_mouse_button_pressed(MouseButton::Left);
    let mut u = Ui {
        a,
        mouse,
        click: None,
        down,
    };
    match app.menu {
        Menu::Title => u.title_screen(app),
        Menu::Maps => u.maps(app, b),
        _ => {
            if app.menu != Menu::Play {
                u.mouse = vec2(-1., -1.);
            }
            u.field(app, b);
            u.hud(app, b);
            if app.menu != Menu::Play {
                u.mouse = mouse;
                u.modal(app, b);
            }
            if let Some((msg, _)) = &app.notice {
                plaque(Rect::new(430., 106., 420., 47.));
                u.label(msg, 640., 138., 25., BONE);
            }
        }
    }
    u.click
}

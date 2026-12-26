//! A top-down ice wyvern. The wrist leads the wing tips through the downstroke.
use super::{Canvas, INK, inked};
use macroquad::prelude::*;
use std::f32::consts::TAU;

const SCALE: [u32; 7] = [
    0x193055, 0x214471, 0x2d67a8, 0x329bce, 0x45deec, 0xa0fffa, 0xf5ffff,
];

fn triangle(c: &mut Canvas, a: Vec2, b: Vec2, d: Vec2, col: u32) {
    let lo = a.min(b).min(d).as_ivec2();
    let hi = a.max(b).max(d).as_ivec2();
    for x in lo.x..=hi.x {
        for y in lo.y..=hi.y {
            let at = vec2(x as f32, y as f32);
            let u = (at - a).perp_dot(b - a);
            let v = (at - b).perp_dot(d - b);
            let w = (at - d).perp_dot(a - d);
            if u.min(v).min(w) >= 0. || u.max(v).max(w) <= 0. {
                c.dot(x, y, col);
            }
        }
    }
}

fn wyvern(t: f32) -> Canvas {
    let mut c = Canvas::new(80, 80);
    let p = SCALE;
    let a = t * TAU;
    for side in [-1., 1.] {
        let span = 0.76 + 0.24 * (a - 0.8).cos();
        let point = |x: f32, y: f32| vec2(x, 40. + side * y * span).round();
        let wrist = point(49. + a.sin() * 4., 21. + a.cos() * 3.);
        let tips = [
            point(34., 37.),
            point(22., 31.),
            point(17., 21.),
            point(22., 11.),
            point(30., 4.),
        ];
        for (i, pair) in tips.windows(2).enumerate() {
            let (b, d) = (pair[0], pair[1]);
            let notch = (b.lerp(d, 0.5) + vec2(4., -side * 2.)).round();
            triangle(&mut c, wrist, b, notch, p[3]);
            triangle(&mut c, wrist, notch, d, p[2]);
            triangle(&mut c, wrist, b, (b.lerp(notch, 0.32)).round(), p[4]);
            triangle(&mut c, wrist, notch, (d.lerp(notch, 0.5)).round(), p[1]);
            let glint = (b.lerp(wrist, 0.22)).round();
            triangle(&mut c, b, glint, glint + vec2(-2., side), p[5]);
            if i == 0 {
                triangle(&mut c, wrist, b, wrist + vec2(2., 0.), p[5]);
            }
        }
        let root = point(44., 2.);
        triangle(&mut c, wrist, root, tips[4], p[2]);
        triangle(&mut c, wrist, root, point(39., 8.), p[4]);
        triangle(&mut c, wrist, root, root + vec2(2., 0.), p[5]);
        triangle(
            &mut c,
            wrist + vec2(-3., 0.),
            wrist + vec2(2., 0.),
            wrist + vec2(5., side * 4.),
            0xffe6a3,
        );
        triangle(&mut c, point(36., 2.), point(29., 9.), point(24., 9.), p[1]);
        triangle(&mut c, point(36., 2.), point(29., 9.), point(31., 3.), p[4]);
    }
    for i in 0..38 {
        let x = i + 6;
        let y = 40 + (((38 - i) as f32 * 0.17) * (a - i as f32 * 0.18).sin()).round() as i32;
        let width = 1 + i / 11;
        c.oval(x, y, width, width, p[1]);
        c.oval(x, y - 1, width - 1, width - 1, p[3]);
        if i % 4 == 0 {
            c.rect(x, y - 1, 2, 2, p[5]);
        }
        if i == 0 {
            c.oval(x, y, 4, 2, p[4]);
            c.rect(x - 4, y, 6, 1, p[6]);
        }
    }
    c.oval(40, 40, 11, 6, p[1]);
    c.oval(41, 39, 10, 5, p[3]);
    c.oval(50, 40, 11, 4, p[2]);
    for x in (34..=55).step_by(4) {
        let x = x as f32;
        for side in [-1., 1.] {
            triangle(
                &mut c,
                vec2(x - 4., 40.),
                vec2(x + 2., 40.),
                vec2(x, 40. + side * 4.),
                p[if side < 0. { 4 } else { 2 }],
            );
        }
        c.rect(x as i32 - 1, 39, 3, 2, p[5]);
    }
    c.oval(59, 40, 7, 5, p[3]);
    c.oval(65, 40, 5, 3, p[4]);
    for side in [-1., 1.] {
        let pt = |x: f32, y: f32| vec2(x, 40. + side * y);
        triangle(&mut c, pt(61., 3.), pt(55., 6.), pt(46., 10.), p[4]);
        triangle(&mut c, pt(61., 2.), pt(55., 5.), pt(48., 8.), p[6]);
        triangle(&mut c, pt(60., 1.), pt(58., 5.), pt(50., 5.), 0xe79046);
        triangle(&mut c, pt(60., 2.), pt(57., 4.), pt(50., 5.), 0xffecad);
        triangle(&mut c, pt(60., 4.), pt(64., 4.), pt(63., 1.), INK);
        c.dot(62, 40 + (side * 3.) as i32, 0xffd859);
        c.dot(68, 40 + (side * 2.) as i32, p[1]);
    }
    c.rect(57, 39, 9, 2, p[5]);
    c.rect(61, 39, 4, 1, p[6]);
    inked(c)
}

pub struct Dragon {
    wings: Texture2D,
    pub crest: Texture2D,
}
impl Dragon {
    pub fn new() -> Self {
        let mut sheet = Canvas::new(1280, 80);
        for f in 0..16 {
            let tile = wyvern(f as f32 / 16.).0;
            for y in 0..80 {
                let dst = (1280 * y + f * 80) * 4;
                sheet.0.bytes[dst..dst + 320].copy_from_slice(&tile.bytes[y * 320..y * 320 + 320]);
            }
        }
        Self {
            wings: sheet.texture(),
            crest: crest().texture(),
        }
    }
    pub fn draw(&self, ground: Vec2, dir: Vec2, phase: f32, opacity: f32) {
        let frame = (phase.rem_euclid(1.) * 16.).floor();
        for shadow in [true, false] {
            let size = if shadow { 155. } else { 204. };
            let y = if shadow {
                7.
            } else {
                -42. - (phase * TAU).cos() * 6.
            };
            let tint = if shadow {
                Color::new(0.03, 0.05, 0.12, 0.32 * opacity)
            } else {
                Color::new(1., 1., 1., opacity)
            };
            draw_texture_ex(
                &self.wings,
                ground.x - size / 2.,
                ground.y + y - size / 2.,
                tint,
                DrawTextureParams {
                    dest_size: Some(Vec2::splat(size)),
                    source: Some(Rect::new(frame * 80., 0., 80., 80.)),
                    rotation: dir.to_angle(),
                    ..Default::default()
                },
            );
        }
    }
}

fn crest() -> Canvas {
    let mut c = Canvas::new(32, 32);
    let rows = [
        "..6........................",
        "...65......65..............",
        "...6554.....654............",
        "....655543...6543..........",
        ".....6555544355543.........",
        ".44...644555555443.........",
        "..455444445555444443.......",
        "...455555554444433343......",
        "....444444456660001343.....",
        ".....3334433000g6013444....",
        "...34554433210000034445554.",
        "..344432233333333445555065.",
        ".3443321112344445566665554.",
        "..33221343222333322222221..",
        "..321134455433221.6...6....",
        "...1123456554332...........",
        "....12355655433221112333...",
        "....13456554323344444433...",
        "....1346554321123333322....",
        "....1355543321.............",
        "....134443221..............",
        ".....133221................",
        "......111..................",
    ];
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.bytes().enumerate() {
            let col = match ch {
                b'0'..=b'6' => SCALE[(ch - b'0') as usize],
                b'g' => 0xffc447,
                _ => continue,
            };
            c.dot(x as i32 + 3, y as i32 + 4, col);
        }
    }
    inked(c)
}

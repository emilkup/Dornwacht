//! Low-resolution, deterministic landscape and sprite artwork, baked once at startup.
mod dragon;
mod emblems;
mod motion;
use crate::game::{Book, Level};
use macroquad::prelude::*;

pub const WIDTH: i32 = 448;
pub const BLEED: i32 = 32;
pub const HEIGHT: i32 = 288;
const INK: u32 = 0x1b2234;
const LIGHT: u32 = 0xffefb4;
const STONE: [u32; 5] = [0x39394c, 0x53546b, 0x818497, 0xb7bdc1, 0xe2dfcc];
const WOOD: [u32; 5] = [0x41273a, 0x6a3933, 0x9a5140, 0xd78a4c, 0xffcb70];
pub const ACCENTS: [u32; 4] = [0x8ddf89, 0xff9666, 0x70dbff, 0xd8a0ff];
const ROOFS: [[u32; 5]; 4] = [
    [0x142c33, 0x175247, 0x218160, 0x51b975, 0xb4e769],
    [0x492236, 0x8c3640, 0xc64e38, 0xf38743, 0xffcc66],
    [0x173656, 0x275383, 0x328dc4, 0x70d8eb, 0xe1ffff],
    [0x392753, 0x603e85, 0x8b55c6, 0xd38afb, 0xffdfef],
];

pub fn rgb(n: u32) -> Color {
    Color::from_hex(n)
}
struct Rand(u32);
impl Rand {
    fn n(&mut self, limit: i32) -> i32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 % limit as u32) as i32
    }
}
struct Canvas(Image);
impl Canvas {
    fn new(w: u16, h: u16) -> Self {
        Self(Image::gen_image_color(w, h, BLANK))
    }
    fn dot(&mut self, x: i32, y: i32, col: u32) {
        if x >= 0 && y >= 0 && x < i32::from(self.0.width) && y < i32::from(self.0.height) {
            let i = (x as usize + y as usize * self.0.width as usize) * 4;
            let [_, r, g, b] = col.to_be_bytes();
            self.0.bytes[i..i + 4].copy_from_slice(&[r, g, b, 255]);
        }
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        for v in y..y + h {
            for u in x..x + w {
                self.dot(u, v, c);
            }
        }
    }
    fn oval(&mut self, x: i32, y: i32, rx: i32, ry: i32, col: u32) {
        for j in -ry..=ry {
            let w =
                (rx as f32 * (1. - (j as f32 / (ry as f32 + 0.2)).powi(2)).sqrt()).round() as i32;
            self.rect(x - w, y + j, 2 * w + 1, 1, col);
        }
    }
    fn texture(&self) -> Texture2D {
        let t = Texture2D::from_image(&self.0);
        t.set_filter(FilterMode::Nearest);
        t
    }
}

struct Palette {
    grass: [u32; 5],
    pine: [u32; 5],
    water: [u32; 4],
    trail: [u32; 5],
    river: i32,
}
const DIRT: [u32; 5] = [0x78553a, 0xb78050, 0xdca15e, 0xebbc79, 0xffdb94];
const BLUE: [u32; 4] = [0x215874, 0x288398, 0x50bec1, 0x9af0dc];
const PALETTES: [Palette; 6] = [
    Palette {
        grass: [0x224b3f, 0x406937, 0x648f42, 0x79a64a, 0x99be56],
        pine: [0x12363a, 0x195044, 0x207055, 0x43995c, 0x85bc59],
        water: BLUE,
        trail: DIRT,
        river: 212,
    },
    Palette {
        grass: [0x694330, 0x8c552f, 0xba7a38, 0xcf9441, 0xe9b95b],
        pine: [0x512737, 0x833135, 0xb6442e, 0xe36829, 0xffaf3c],
        water: BLUE,
        trail: [0x6b3930, 0x995435, 0xe1a765, 0xf4cb86, 0xffe6a3],
        river: 157,
    },
    Palette {
        grass: [0x3e6080, 0x799ab2, 0xa0bccb, 0xbad5de, 0xe4f6ed],
        pine: [0x192f52, 0x244662, 0x376b8a, 0x83aebc, 0xf4ffff],
        water: [0x2c4d83, 0x4077b4, 0x70c8e5, 0xd8fffa],
        trail: [0x48556a, 0x796f71, 0xab9690, 0xcebba8, 0xe1d6bc],
        river: 150,
    },
    Palette {
        grass: [0x173349, 0x1c4b50, 0x246459, 0x2c7f64, 0x509877],
        pine: [0x10213a, 0x1e3551, 0x245478, 0x327e83, 0x64cca0],
        water: [0x1d254e, 0x333e73, 0x5968a5, 0xa5dccd],
        trail: [0x443746, 0x76565a, 0xac806c, 0xc39975, 0xe3bb87],
        river: 128,
    },
    Palette {
        grass: [0x271d34, 0x422845, 0x56374b, 0x67414a, 0x885149],
        pine: [0x221b36, 0x39223f, 0x6a3147, 0xa3433e, 0xe46c43],
        water: [0xb03124, 0xf65022, 0xff9a27, 0xffdf60],
        trail: [0x391b29, 0x593035, 0x974736, 0xbc6c43, 0xe29650],
        river: 190,
    },
    Palette {
        grass: [0x191934, 0x292b54, 0x373979, 0x504887, 0x65579c],
        pine: [0x11152e, 0x221e47, 0x383172, 0x58419a, 0xaa72d0],
        water: [0x192d5a, 0x274ba1, 0x3c96c9, 0x91f0fd],
        trail: [0x312341, 0x55395b, 0x86648a, 0xaf81a0, 0xd7b0b4],
        river: 264,
    },
];

// Plan the whole forest before painting it. This lets crowns and their long
// afternoon shadows overlap without obscuring the road or the shallows.
struct Tree {
    x: i32,
    y: i32,
    h: i32,
    round: bool,
}

fn mix(a: u32, b: u32, k: u32) -> u32 {
    let channel =
        |shift: u32| (((a >> shift & 255) * (256 - k) + (b >> shift & 255) * k) >> 8) << shift;
    channel(0) | channel(8) | channel(16)
}

fn canopy(c: &mut Canvas, r: &mut Rand, x: i32, y: i32, w: i32, p: &[u32; 5]) {
    for (dx, dy, size) in [(1, 0, 9), (-5, 0, 5), (5, -1, 5), (-1, -5, 7)] {
        let px = x + dx * w / 10;
        let py = y + dy * w / 10;
        let s = (size * w / 10).max(3);
        c.oval(px, py, s, s * 3 / 4, p[0]);
        c.oval(px - 1, py - 2, s - 1, s * 2 / 3, p[1]);
    }
    for _ in 0..(w * 2) {
        let dx = r.n(2 * w) - w;
        let dy = r.n(w) - w * 4 / 5;
        if dx * dx + dy * dy > w * w {
            continue;
        }
        let tone = if dx + dy * 2 < -w / 3 { 3 } else { 2 };
        let radius = 1 + r.n((w / 4).max(2));
        c.oval(x + dx, y + dy, radius, radius / 2 + 1, p[tone - 1]);
        c.oval(x + dx - 1, y + dy - 1, radius, radius / 2 + 1, p[tone]);
        if r.n(2) == 0 {
            c.rect(x + dx - radius, y + dy - radius / 2 - 2, 2, 1, p[tone + 1]);
        }
    }
}
fn tree(c: &mut Canvas, r: &mut Rand, t: &Tree, p: &Palette) {
    let Tree { x, y, h, round } = *t;
    let mut leaves = p.pine;
    // Occasional lighter or cooler trees break up the canopy.
    let temperature = if r.n(3) == 0 { 0x11223a } else { p.grass[4] };
    let variation = r.n(54) as u32;
    for tone in &mut leaves {
        *tone = mix(*tone, temperature, variation);
    }
    c.oval(x + 3, y, h / 4, 3, p.grass[0]);
    c.rect(x - 3, y - h / 2, 7, h / 2 + 1, WOOD[0]);
    c.rect(x - 2, y - h / 2, 3, h / 2, WOOD[2]);
    c.rect(x - 2, y - 6, 1, 5, WOOD[3]);
    if round {
        canopy(c, r, x, y - h / 2, h * 2 / 5, &leaves);
        return;
    }
    // Uneven hanging boughs, darkest beneath each overlapping tier.
    for i in 0..4 {
        let w = (h / 3 - 2 * i).max(3);
        let base = y - 7 - i * (h - 5) / 5;
        let height = (h * 2 / 5 - i).max(7);
        let shift = r.n(3) - 1;
        for dx in -w..=w {
            let z = dx.abs();
            let top = base - height + height * z / w;
            let bottom = base + 3 - z / 3 + (dx + w) % 4 / 2 + r.n(2);
            let u = x + dx + shift;
            c.rect(u, top, 1, (bottom - top).max(2), leaves[0]);
            c.rect(u, top + 1, 1, bottom - top - 3, leaves[1]);
            if dx < w - 1 {
                c.rect(u, top + 1, 1, bottom - top - 5, leaves[2]);
                if dx <= 1 {
                    c.rect(u, top + 1, 1, (bottom - top) / 2, leaves[3]);
                    if dx <= 0 && r.n(3) > 0 {
                        c.rect(u, top, 1, 2, leaves[4]);
                    }
                }
            }
        }
    }
}

fn stone(c: &mut Canvas, x: i32, y: i32, s: i32, p: &Palette) {
    let shade = |i: usize| mix(STONE[i], p.grass[1], 68);
    c.oval(x + 2, y, s + 1, 2, p.grass[0]);
    c.oval(x, y - s / 2, s, s * 2 / 3, shade(0));
    c.oval(x - 1, y - s / 2 - 1, s - 1, s / 2, shade(2));
    c.oval(x - 2, y - s + 1, s / 2, 1, shade(3));
    if s >= 6 {
        c.rect(x + 1, y - s + 3, 2, 2, shade(1));
        c.rect(x + 2, y - s + 5, 2, 2, shade(1));
        c.rect(x - 4, y - s + 1, 4, 1, shade(4));
        c.rect(x - 5, y - 1, 4, 2, p.grass[2]);
    }
}
fn cluster(c: &mut Canvas, r: &mut Rand, x: i32, y: i32, index: usize) {
    let p = &PALETTES[index];
    let crystal = [0xea4d3b, 0xf98b32, 0x93f8ff, 0x65efbd, 0xff863b, 0xe590ff][index];
    if index < 2 || index == 3 {
        for (u, v, h) in [(x - 3, y, 6), (x + 3, y + 1, 4)] {
            c.oval(u + 1, v, 4, 1, p.grass[1]);
            c.rect(u - 1, v - h, 3, h, WOOD[1]);
            c.rect(u - 1, v - h, 2, h, LIGHT);
            c.oval(u, v - h, h - 1, h / 2, p.grass[0]);
            c.oval(u, v - h - 1, h - 2, h / 2, crystal);
            c.rect(u - 2, v - h - 3, 2, 2, 0xfffaca);
            c.dot(u + 2, v - h - 1, 0xfffaca);
        }
    } else {
        c.oval(x, y, 10, 3, p.grass[0]);
        for dx in [0i32, -5, 5] {
            let h = 14 + r.n(6) - dx.abs();
            for i in 0..h {
                let u = x + dx + dx * i / 18;
                let w = 3.min(h - i);
                c.rect(u - w, y - i, 2 * w, 1, mix(crystal, p.grass[0], 110));
                c.rect(u - w, y - i, w, 1, crystal);
                c.dot(u - w, y - i, 0xfffddc);
            }
        }
    }
}
fn lamp(c: &mut Canvas, x: i32, y: i32) {
    c.rect(x - 2, y - 9, 5, 10, WOOD[0]);
    c.rect(x - 1, y - 9, 2, 9, WOOD[2]);
    c.rect(x - 3, y - 14, 7, 8, INK);
    c.rect(x - 2, y - 14, 5, 7, WOOD[3]);
    c.rect(x - 1, y - 13, 3, 5, 0xffea73);
    c.rect(x - 1, y - 13, 2, 3, 0xfffee4);
    c.rect(x - 4, y - 15, 9, 2, INK);
    c.rect(x - 2, y - 17, 5, 2, WOOD[1]);
    c.rect(x - 2, y - 17, 3, 1, WOOD[4]);
}

fn bridge(c: &mut Canvas, r: &mut Rand, cx: i32, cy: i32, p: &Palette) {
    c.rect(cx - 24, cy - 14, 49, 32, INK);
    c.rect(cx - 23, cy - 12, 47, 29, WOOD[1]);
    for i in -5i32..=5 {
        let x = cx + i * 4 - 1;
        let y = cy - 13 + i.abs() / 2;
        c.rect(x, y, 4, 25, WOOD[2]);
        c.rect(x, y, 3, 23, WOOD[3]);
        c.rect(x, y, 1, 22, WOOD[4]);
        c.rect(x + 2, y + r.n(9) + 6, 1, 5, WOOD[2]);
        c.dot(x + 1, y + 3, INK);
        c.dot(x + 1, y + 20, INK);
    }
    for y in [cy - 13, cy + 11] {
        for x in -24i32..=24 {
            let j = y + x.abs() / 9;
            c.rect(cx + x, j, 1, 4, WOOD[0]);
            c.dot(cx + x, j, WOOD[4]);
            c.dot(cx + x, j + 1, WOOD[2]);
        }
        for x in [cx - 23, cx, cx + 23] {
            c.rect(x - 2, y - 2, 5, 8, INK);
            c.rect(x - 1, y - 1, 3, 6, WOOD[2]);
            c.rect(x - 2, y - 2, 5, 2, WOOD[4]);
            c.dot(x, y - 2, WOOD[2]);
            c.rect(x - 1, y + 2, 3, 1, p.trail[2]);
        }
    }
    for x in [cx - 23, cx + 23] {
        lamp(c, x, cy - 11);
    }
}

const W: i32 = WIDTH + 2 * BLEED;
const H: i32 = HEIGHT + 2 * BLEED;

fn at(x: i32, y: i32) -> usize {
    (y.clamp(0, H - 1) * W + x.clamp(0, W - 1)) as usize
}
fn border(x: i32, y: i32) -> i32 {
    x.min(y).min(W - x).min(H - y) - BLEED
}
fn noise(x: i32, y: i32) -> f32 {
    let (x, y) = (x as f32, y as f32);
    (x * 0.056 + y * 0.018).sin()
        + (y * 0.062 - x * 0.036).sin() * 0.8
        + (x * 0.17 + y * 0.22).sin() * 0.28
}

// Distance to the closest point of the route, including the approach from offscreen.
fn distance_field(level: &Level) -> Vec<f32> {
    let mut out = vec![99f32; (W * H) as usize];
    let (sx, sy) = level.path[0];
    let mut last = if sy == 0 {
        (BLEED + sx * 32 + 16, 0)
    } else {
        (if sx == 0 { 0 } else { W }, BLEED + sy * 32 + 16)
    };
    for &(col, row) in &level.path {
        let (px, py) = (BLEED + col * 32 + 16, BLEED + row * 32 + 16);
        let (x0, y0) = (px.min(last.0), py.min(last.1));
        let (x1, y1) = (px.max(last.0), py.max(last.1));
        for y in (y0 - 80).max(0)..(y1 + 80).min(H) {
            let dy = y - y.clamp(y0, y1);
            for x in (x0 - 80).max(0)..(x1 + 80).min(W) {
                let dx = x - x.clamp(x0, x1);
                let d = &mut out[at(x, y)];
                *d = d.min(((dx * dx + dy * dy) as f32).sqrt());
            }
        }
        last = (px, py);
    }
    out
}

fn windmill(c: &mut Canvas, x: i32, y: i32) {
    c.oval(x + 7, y, 27, 6, 0x985434);
    for j in 0..45 {
        let w = 18 - j / 7;
        c.rect(x - w, y - j, w * 2, 1, WOOD[0]);
        c.rect(x - w + 2, y - j, 2 * w - 4, 1, 0xc48554);
        c.rect(x - w + 2, y - j, w + 4, 1, 0xffdb94);
        if j % 14 == 1 {
            c.rect(x - w, y - j, w * 2, 3, WOOD[1]);
        }
    }
    c.oval(x, y - 11, 6, 6, WOOD[0]);
    c.rect(x - 6, y - 11, 13, 12, WOOD[0]);
    c.rect(x - 4, y - 10, 9, 10, WOOD[2]);
    for i in [3, 0, -3] {
        c.rect(x + i, y - 10, 1, 10, WOOD[1]);
    }
    c.rect(x + 2, y - 7, 2, 2, LIGHT);
    for i in 0..19 {
        let w = i + 1;
        c.rect(x - w, y - 61 + i, 2 * w, 2, WOOD[0]);
        c.rect(x - w + 2, y - 61 + i, w * 2 - 4, 1, 0xa13d28);
        c.rect(x - w + 2, y - 61 + i, w, 1, 0xe15436);
        c.rect(x - w + 1, y - 61 + i, 2, 1, 0xffaf4f);
    }
}
// One transparent texture for the sails, so the two mills can turn independently.
fn sails() -> Canvas {
    let mut image = Canvas::new(78, 78);
    let c = &mut image;
    let (x, y) = (39, 39);
    for dx in -37i32..=37 {
        for dy in -37i32..=37 {
            let u = (dx * 2 + dy).abs();
            let v = (dy * 2 - dx).abs();
            let r = u.max(v);
            let b = u.min(v);
            if r > 78 {
                continue;
            }
            let color = if r >= 22 && b <= 10 {
                if b > 7 || r % 14 < 3 || r == 78 || r == 22 {
                    WOOD[1]
                } else if b < 5 {
                    0xffefb4
                } else {
                    0xdb9958
                }
            } else if b < 4 {
                WOOD[0]
            } else {
                continue;
            };
            c.dot(x + dx, y + dy, color);
        }
    }
    c.oval(x, y, 6, 6, WOOD[0]);
    c.oval(x - 1, y - 1, 4, 4, WOOD[3]);
    c.oval(x - 2, y - 2, 2, 2, LIGHT);
    image
}
fn wheat(c: &mut Canvas, r: &mut Rand, x: i32, y: i32, w: i32, h: i32) {
    c.rect(x - 1, y - 1, w + 2, h + 2, 0xa35f33);
    c.rect(x, y, w, h, 0xc5813e);
    for v in (y..y + h - 2).step_by(5) {
        c.rect(x, v + 3, w, 2, 0xa25934);
        for u in x..x + w {
            let b = v + r.n(3);
            c.rect(u, b - 3, 1, 5, 0xf5b64a);
            c.rect(
                u,
                b - 4,
                1,
                2,
                if r.n(3) == 0 { 0xffec8d } else { 0xffcf5a },
            );
        }
    }
    for v in [y - 3, y + h] {
        c.rect(x, v - 3, w, 3, WOOD[1]);
        c.rect(x, v - 3, w, 1, WOOD[4]);
        for u in (x..=x + w).step_by(16) {
            c.rect(u - 1, v - 7, 4, 10, WOOD[0]);
            c.rect(u, v - 6, 2, 8, WOOD[2]);
            c.rect(u, v - 6, 2, 2, LIGHT);
        }
    }
}
pub const MILLS: [(i32, i32); 2] = [(86, 186), (349, 95)];
fn farm(c: &mut Canvas, r: &mut Rand, dist: &[f32]) {
    for (x, y, w, h) in [
        (12, 35, 112, 64),
        (6, 108, 48, 70),
        (182, 20, 144, 42),
        (164, 158, 80, 54),
        (308, 126, 64, 48),
        (408, 214, 96, 98),
        (202, 250, 112, 56),
        (28, 276, 96, 56),
    ] {
        wheat(c, r, x, y, w, h);
    }
    for (x, y) in MILLS {
        windmill(c, x, y);
    }
    for _ in 0..22 {
        let x = r.n(W);
        let y = r.n(H);
        if dist[at(x, y)] < 27.
            || ((x - 86).abs() < 50 && (y - 145).abs() < 48)
            || ((x - 349).abs() < 46 && (y - 55).abs() < 44)
        {
            continue;
        }
        c.oval(x + 2, y, 12, 3, 0x944e30);
        c.rect(x - 10, y - 12, 20, 12, 0xb0602b);
        c.rect(x - 9, y - 12, 17, 9, 0xe39c30);
        c.rect(x - 9, y - 12, 17, 3, 0xffe98d);
        for i in [x - 6, x + 4] {
            c.rect(i, y - 12, 2, 12, WOOD[1]);
        }
    }
}

// Split planes of blue ice, lit on the left. Jagged fracture lines follow the
// snow line rather than the road, so each massif has its own silhouette.
fn peak(c: &mut Canvas, r: &mut Rand, x: i32, y: i32, h: i32) {
    let w = h * 3 / 5;
    c.oval(x + 6, y, w, 4, 0x6292b1);
    for j in 0..=h {
        let right = w * j / h + r.n(3);
        let left = w * j / h + r.n(3);
        for i in -left..=right {
            let snow = j < h / 3 + (i.abs() * 3 % 11) + (i * 2 / 3).abs() / 3;
            let col = match i {
                _ if i < -left + 2 => 0xc4e4e9,
                _ if i < -j / 4 => {
                    if snow {
                        0xf6ffff
                    } else {
                        0x9ec5de
                    }
                }
                _ if i < j / 12 => {
                    if snow {
                        0xd7f1f8
                    } else {
                        0x6da2cb
                    }
                }
                _ if i < j / 3 => {
                    if snow {
                        0x9cc8e7
                    } else {
                        0x385d8f
                    }
                }
                _ => {
                    if snow {
                        0x729fc7
                    } else {
                        0x273c68
                    }
                }
            };
            c.dot(x + i, y - h + j - (i.abs() / 6), col);
        }
    }
    for _ in 0..12 {
        c.oval(x + r.n(2 * w) - w, y - r.n(5), r.n(7) + 3, 2, 0xcbe5ee);
    }
}
fn glacier(c: &mut Canvas, r: &mut Rand, dist: &[f32]) {
    for (x, y, w, h) in [
        (71, 72, 86, 53),
        (220, 229, 64, 25),
        (418, 224, 59, 50),
        (66, 257, 50, 43),
    ] {
        for j in -h..=h {
            for i in -w..=w {
                let d = (i as f32 / w as f32).powi(2) + (j as f32 / h as f32).powi(2);
                let d = d + noise(i, j) * 0.13 + noise(i * 2, j * 2) * 0.05;
                if d > 1. || dist[at(x + i, y + j)] < 21. {
                    continue;
                }
                let hue = if d > 0.94 {
                    0xf2ffff
                } else if d > 0.85 {
                    0x98e7ec
                } else if d > 0.7 {
                    0x58c4de
                } else if (i + j * 2).rem_euclid(43) < 5 {
                    0x53b0d1
                } else {
                    0x2887b6
                };
                c.dot(x + i, y + j, hue);
            }
        }
        for _ in 0..8 {
            let u = x + r.n(w) - w / 2;
            let v = y + r.n(h) - h / 2;
            if dist[at(u, v)] > 35. {
                let rad = r.n(9) + 3;
                c.oval(u, v, rad, rad / 2, 0x316e9e);
                c.oval(u, v - 2, rad, rad / 2, 0xb8edff);
                c.oval(u - 2, v - 3, rad - 2, rad / 2, 0xf3ffff);
            }
        }
    }
    for _ in 0..36 {
        let mut x = r.n(W);
        let mut y = r.n(H);
        for _ in 0..4 {
            let sx = if r.n(2) == 0 { -1 } else { 1 };
            let len = 4 + r.n(12);
            for _ in 0..len {
                x += sx;
                y += r.n(2);
                if dist[at(x, y)] > 23. {
                    c.rect(x, y, 1, 2, 0x6296bf);
                    c.dot(x, y + 2, 0xe5ffff);
                }
            }
        }
    }
    for (x, y, h) in [
        (25, 76, 71),
        (125, 74, 60),
        (165, 99, 94),
        (202, 67, 48),
        (390, 69, 72),
        (437, 93, 76),
        (475, 97, 51),
        (15, 228, 64),
        (60, 232, 54),
        (88, 261, 55),
        (371, 326, 59),
        (419, 324, 74),
        (457, 302, 48),
        (30, 353, 74),
        (78, 356, 63),
        (104, 347, 43),
    ] {
        peak(c, r, x, y, h);
    }
}

fn toadstool(c: &mut Canvas, r: &mut Rand, x: i32, y: i32, h: i32) {
    let w = h * 3 / 5;
    c.oval(x + 3, y, w, 4, 0x203146);
    for j in 0..h {
        let width = (h / 5 - j / 7).max(3);
        let x = x + j * j / h / 6;
        c.rect(x - width, y - j, width * 2, 1, 0x254058);
        c.rect(x - width + 1, y - j, width * 2 - 3, 1, 0x729ead);
        c.rect(x - width + 2, y - j, width / 2, 1, 0xafe4d3);
    }
    let y = y - h;
    let x = x + h / 7;
    c.oval(x, y + 3, w, w / 3, 0x451f4e);
    c.oval(x, y + 3, w - 3, w / 4, 0xefaf98);
    for i in -w..=w {
        let height = ((1. - (i as f32 / w as f32).powi(2)).sqrt() * w as f32 * 0.68) as i32;
        c.rect(x + i, y - height, 1, height + 2, 0x54294e);
        c.rect(
            x + i,
            y - height + 2,
            1,
            height - 2,
            if i > w / 3 { 0x9b4273 } else { 0xd9627d },
        );
        c.rect(
            x + i,
            y - height + 1,
            1,
            height / 3,
            if i < 2 { 0xffb278 } else { 0xec7c76 },
        );
    }
    for _ in 0..w / 3 {
        let i = r.n(w * 3 / 2) - w * 3 / 4;
        c.oval(x + i, y - r.n(w / 4) - 2, 1 + r.n(2), 1, 0xffddb4);
    }
}

fn marsh(c: &mut Canvas, r: &mut Rand, dist: &[f32]) {
    for y in 0..H {
        for x in 0..W {
            let shore = (dist[at(x, y)] - 26. + 6. * noise(x, y * 2))
                .min(5. + 22. * noise(x * 2 / 3, y) + 5. * noise(x * 3, y * 2));
            if shore < 0. || dist[at(x, y)] < 22. {
                continue;
            }
            let col = match shore as i32 {
                0..=1 => 0x61b07d,
                2..=4 => 0x183950,
                5 => 0x92cab5,
                6..=10 => 0x39888b,
                11..=16 => 0x30667f,
                _ => {
                    if (y + (x as f32 * 0.11).sin() as i32) % 13 == 0 {
                        0x295771
                    } else {
                        0x233d68
                    }
                }
            };
            c.dot(x, y, col);
            if shore > 9. && r.n(170) == 0 {
                c.rect(x - 4, y, 5, 1, 0x62aaba);
                if r.n(5) == 0 {
                    c.oval(x, y, 6, 3, 0x163652);
                    c.oval(x, y - 1, 5, 2, 0x599a67);
                    c.rect(x - 5, y - 2, 6, 1, 0x91ce7e);
                    if r.n(2) == 0 {
                        c.oval(x - 1, y - 4, 2, 2, 0xf392c9);
                        c.rect(x - 1, y - 5, 2, 2, LIGHT);
                    }
                }
            }
            if shore < 3. && r.n(22) == 0 {
                for dx in 0..3 {
                    let h = r.n(6) + 5;
                    c.rect(x + dx * 2, y - h, 1, h, 0x183841);
                    c.rect(x + dx * 2, y - h - 2, 1, 3, 0xe5bc6b);
                }
            }
        }
    }
    for (x, y, h) in [
        (56, 95, 41),
        (94, 83, 22),
        (77, 115, 23),
        (294, 78, 32),
        (270, 77, 17),
        (421, 147, 50),
        (452, 137, 19),
        (408, 169, 26),
        (45, 235, 37),
        (70, 247, 22),
        (192, 188, 28),
        (171, 191, 16),
        (348, 303, 38),
        (375, 315, 19),
    ] {
        c.oval(x, y, h * 3 / 4, h / 3, 0x172b4e);
        c.oval(x, y - 3, h * 3 / 4, h / 3, 0x25806b);
        c.oval(x - 3, y - 6, h / 2, h / 4, 0x409769);
        toadstool(c, r, x, y, h);
    }
}

fn basalt(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32) {
    for j in -w..=w {
        let top = y - h + j.abs() / 3;
        let base = y - j.abs() / 3;
        let col = if j < -w / 3 {
            0x6c3a43
        } else if j < w / 3 {
            0x442941
        } else {
            0x261d34
        };
        c.rect(x + j, top, 1, base - top, 0x1f172e);
        if j.abs() < w {
            c.rect(x + j, top + 1, 1, base - top - 2, col);
            c.rect(x + j, top + 1, 1, w - 2 * j.abs() / 3, 0x80505a);
            c.dot(x + j, top + 1, 0xc77251);
            c.dot(x + j, base - 1, 0xf14a29);
        }
    }
}
fn volcano(c: &mut Canvas, r: &mut Rand, x: i32, y: i32, w: i32) {
    c.oval(x, y, w, 8, 0x342136);
    for i in 0..w {
        let half = w - i * 2 / 3;
        for dx in -half..half {
            let u = (dx * 27 / half + i / 9).abs();
            let col = [0x302138, 0x47273c, 0x5c3041, 0x713641][(u / 3 % 4) as usize];
            c.dot(x + dx, y - i, col);
        }
    }
    c.oval(x, y - w, w / 3 + 1, w / 6, 0x241527);
    c.oval(x, y - w + 2, w / 3, w / 7, 0xff4220);
    c.oval(x - 1, y - w, w / 4, w / 10, 0xffb329);
    for offset in [-1, 1] {
        let mut dx = offset * w / 6;
        for j in 0..w {
            dx += r.n(3) - 1 + if j % 4 == 0 { offset } else { 0 };
            c.rect(x + dx - 3, y - w + j, 6, 1, 0xcc3121);
            c.rect(x + dx - 2, y - w + j, 3, 1, 0xf9631e);
            c.dot(x + dx - 1, y - w + j, 0xffda49);
        }
    }
    for _ in 0..14 {
        c.rect(x + r.n(28) - 14, y - w - r.n(20) - 6, 2, 2, 0xff9a27);
    }
}

pub const VENTS: [(i32, i32, i32); 5] = [
    (75, 118, 46),
    (402, 151, 53),
    (372, 175, 27),
    (104, 305, 39),
    (251, 310, 23),
];
fn caldera(c: &mut Canvas, r: &mut Rand, dist: &[f32]) {
    for y in 0..H {
        for x in 0..W {
            let v = noise(x, y) + 0.4 * noise(x * 2, y * 2);
            let shore =
                (dist[at(x, y)] - 28. + v * 10.).min(12. + 32. * noise(x / 2, y / 2) + v * 12.);
            if shore < 0. || dist[at(x, y)] < 22. {
                continue;
            }
            let col = match shore as i32 {
                0..=5 => 0x2d1a31,
                6..=9 => 0x491d29,
                10 => 0xff7c1d,
                11..=12 => 0xffda44,
                13..=15 => 0xff921b,
                _ => {
                    if v > 1.3 {
                        0xff7c1d
                    } else if v > 0.3 {
                        0xf34a1f
                    } else {
                        0xc62622
                    }
                }
            };
            c.dot(x, y, col);
            if shore > 15. && r.n(100) == 0 {
                c.rect(x - 4, y, 5, 1, 0xffc42d);
            }
        }
    }
    for (x, y, w) in VENTS {
        volcano(c, r, x, y, w);
    }
    for (x, y) in [
        (58, 182),
        (150, 55),
        (240, 55),
        (447, 172),
        (190, 173),
        (292, 244),
        (340, 334),
        (449, 325),
        (32, 283),
        (235, 329),
    ] {
        for i in 0..9 {
            let u = x + (i % 3) * 16 - 16 + r.n(7);
            let v = y + (i / 3) * 8;
            let h = 8 + r.n(25);
            if dist[at(u, v)] > 26. && dist[at(u, v - h)] > 26. {
                basalt(c, u, v, 8 + r.n(4), h);
            }
        }
    }
}
fn column(c: &mut Canvas, x: i32, y: i32, h: i32) {
    let stone = [0x231e49, 0x473d78, 0x7062a0, 0x9e91cd, 0xe0d4ff];
    c.oval(x + 5, y + 2, 14, 4, stone[0]);
    c.rect(x - 8, y - h, 17, h, stone[0]);
    for dx in -7i32..=7 {
        let i = if dx > 4 {
            1
        } else if dx % 4 == 0 {
            2
        } else if dx <= -3 {
            4
        } else {
            3
        };
        c.rect(x + dx, y - h, 1, h - 2, stone[i]);
    }
    for top in [y - h, y - 7] {
        c.rect(x - 11, top, 23, 8, stone[0]);
        c.rect(x - 10, top + 1, 21, 5, stone[2]);
        c.rect(x - 10, top + 1, 21, 2, stone[4]);
        c.rect(x - 9, top + 4, 18, 1, 0xf5c976);
    }
}

fn citadel(c: &mut Canvas, r: &mut Rand, dist: &[f32]) {
    for y in 0..H {
        for x in 0..W {
            let u = x - 272;
            let v = y - 176;
            let radius = ((u * u + v * v) as f32).sqrt();
            let garden = (x - 272).abs().max((y - 176).abs() * 2) as f32;
            let gap = dist[at(x, y)] - 33.;
            let space = gap.min(garden - 130.).min(radius - 73.);
            let col = if space > 0. {
                let nebula = ((noise(x / 2, y) + 2.) * 36.) as u32;
                let sky = mix(0x101333, 0x68368a, nebula);
                if dist[at(x, y - 8)] <= 33. {
                    0x211d47
                } else if r.n(124) == 0 {
                    0xc6deff
                } else {
                    sky
                }
            } else {
                let shift = x + (y / 11 % 2) * 11;
                let seam = shift % 22 == 0 || y % 11 == 0;
                let mut slab = if seam {
                    0x382e65
                } else if y % 11 == 1 {
                    0x8476b0
                } else if (shift / 22 + y / 11) % 3 == 0 {
                    0x655893
                } else {
                    0x574985
                };
                if space > -2. {
                    slab = 0xd4aa6d;
                }
                if space > -6. && space < -4. {
                    slab = 0xac91bf;
                }
                if (radius - 56.).abs() < 1. || (radius - 50.).abs() < 1. {
                    slab = 0xf0cd85;
                }
                slab
            };
            c.dot(x, y, col);
        }
    }
    for _ in 0..38 {
        let x = r.n(W);
        let y = r.n(H);
        if dist[at(x, y)] > 45. && (!(120..415).contains(&x) || !(100..255).contains(&y)) {
            c.rect(x - 2, y, 5, 1, 0xb7d2ef);
            c.rect(x, y - 3, 1, 7, 0xb7d2ef);
            c.dot(x, y, 0xffffff);
        }
    }
    for (x, y, h) in [
        (88, 56, 40),
        (165, 56, 23),
        (335, 56, 49),
        (410, 56, 23),
        (155, 137, 34),
        (193, 137, 45),
        (351, 137, 45),
        (389, 137, 34),
        (152, 248, 33),
        (200, 248, 24),
        (328, 248, 38),
        (390, 248, 30),
        (407, 310, 16),
        (122, 310, 18),
    ] {
        column(c, x, y, h);
    }
    for x in [166, 366] {
        c.oval(x, 210, 15, 7, 0x372859);
        c.oval(x, 208, 14, 6, 0xb3a1db);
        c.oval(x, 208, 11, 4, 0x4d4290);
        cluster(c, r, x, 207, 5);
    }
}

// Hand-hewn planks across the swamp, a causeway over lava, inlaid stone in the citadel.
fn pave(c: &mut Canvas, dist: &[f32], index: usize) {
    let trail = match index {
        3 => [0x291937, 0x71443e, 0xb46848, 0xce875a, 0xffbc78],
        4 => [0x211428, 0x54283a, 0x99604e, 0xca8265, 0xffb05c],
        _ => [0x392952, 0x774e7e, 0x997ba2, 0xd1a9b5, 0xffdd9d],
    };
    for y in 0..H {
        for x in 0..W {
            let d = dist[at(x, y)] as i32;
            if d > 15 {
                continue;
            }
            let horizontal = dist[at(x + 19, y)] + dist[at(x - 19, y)]
                < dist[at(x, y + 19)] + dist[at(x, y - 19)];
            let (u, v) = if horizontal { (x, y) } else { (y, x) };
            let plank = u % 7;
            let seam = (u + v / 8 * 7) % 15;
            let col = match d {
                15 => 0,
                14 => 1,
                13 => 4,
                12 => 1,
                _ if index == 3 => match plank {
                    0 => 1,
                    1 => 4,
                    4 if d == 9 => 0,
                    _ if u / 7 % 4 == 0 => 2,
                    _ => 3,
                },
                _ if v % 8 == 0 || seam == 0 => 2,
                _ if index == 5 && d == 10 => 4,
                _ if index == 4 && seam == 1 => 4,
                _ => 3,
            };
            c.dot(x, y, trail[col]);
        }
    }
}

fn landscape(m: &Level, index: usize) -> Canvas {
    let mut r = Rand(81271 + index as u32 * 37);
    let p = &PALETTES[index];
    let mut c = Canvas::new(W as u16, H as u16);
    let dist = distance_field(m);
    if index == 5 {
        citadel(&mut c, &mut r, &dist);
        pave(&mut c, &dist, index);
        shade_edges(&mut c);
        return c;
    }
    let stream = |y: i32| {
        BLEED + p.river + ((y as f32 * 0.034).sin() * 8. + (y as f32 * 0.065).sin() * 4.) as i32
    };
    let water = |x: i32, y: i32| {
        if index == 0 {
            (x - stream(y)).abs() - 12 - ((y as f32 * 0.073).cos() * 3.) as i32
        } else {
            99
        }
    };
    let g = p.grass;
    let mut trees: Vec<Tree> = vec![];
    for _ in 0..[2200, 1400, 0, 0, 0, 0][index] {
        let x = r.n(W + 32) - 16;
        let y = r.n(H + 48);
        let h = 27 + r.n(22);
        let edge = border(x, y - h / 2);
        if index == 1 && (edge > 8 || ((x - 349).abs() < 47 && y > 20)) {
            continue;
        }
        // Keep small, sunny clearings even inside the woodland.
        if edge > 28 + (noise(x / 2, y / 2) * 17.) as i32 && noise(x, y) < 1.50 {
            continue;
        }
        if (0..=h)
            .step_by(3)
            .any(|k| dist[at(x, y - k)] < 25. || water(x, y - k) < 8)
        {
            continue;
        }
        if trees
            .iter()
            .any(|t| (t.x - x).abs() < 15 && (t.y - y).abs() < 14)
        {
            continue;
        }
        let round = index == 1 || r.n(10) < 5;
        trees.push(Tree { x, y, h, round });
    }
    trees.sort_by_key(|t| t.y);
    // Shadow masks overlap by maximum density, not multiplication.
    let mut shadows = vec![0u32; dist.len()];
    for t in &trees {
        for i in 0..=t.h / 2 {
            let w = t.h / 3 - i / 5;
            for k in -w..=w {
                let addr = at(t.x + k + i * 2 / 3, t.y + i / 2);
                shadows[addr] = shadows[addr].max(95 - 2 * i as u32 + r.n(14) as u32);
            }
        }
    }
    let t = p.trail;
    for y in 0..H {
        for x in 0..W {
            let d = dist[at(x, y)];
            let w = water(x, y);
            let light = (noise(x, y) * 0.45 + noise(x * 2, y * 2) * 0.10 + 0.12).clamp(-1., 1.);
            let shade = (light * 4.).round();
            let mut col = mix(
                g[3],
                g[if shade > 0. { 4 } else { 2 }],
                (shade.abs() * 58.) as u32,
            );
            let edge = (40 - border(x, y)).clamp(0, 55) as u32;
            col = mix(col, g[0], (edge * 4).max(shadows[at(x, y)]));
            if w < 7 {
                let cliff = if x < stream(y) { 2 } else { 0 };
                let shift = r.n(4) / 3;
                col = match w + shift - cliff {
                    5.. => g[3],
                    4 => g[4],
                    3 => p.grass[0],
                    2 => t[1],
                    1 => t[0],
                    0 => p.water[3],
                    -2..=-1 => p.water[2],
                    -6..=-3 => p.water[1],
                    _ => p.water[0],
                };
            }
            if d < 18. {
                let edge = d
                    + (noise(x * 2, y * 2) + noise(x * 4, y * 4) * 0.5) * 0.6
                    + r.n(3) as f32 * 0.3;
                let down = dist[at(x, y + 1)] > d;
                col = match edge as i32 {
                    16.. => col,
                    15 => g[2],
                    14 => g[1],
                    13 => {
                        if down {
                            g[3]
                        } else {
                            t[0]
                        }
                    }
                    12 => t[1],
                    10..=11 => t[2],
                    5..=6 => mix(t[2], t[3], 130),
                    _ => t[3],
                };
            }
            c.dot(x, y, col);
        }
    }
    for _ in 0..4900 {
        let (x, y) = (r.n(W), r.n(H));
        let d = dist[at(x, y)];
        let w = water(x, y);
        if d < 11. {
            let width = r.n(4) + 1;
            c.rect(x, y, width, 1, t[2]);
            if r.n(2) == 0 {
                c.rect(x, y - 1, width - 1, 1, t[4]);
            }
        } else if d > 14. && w > 4 {
            let b = if shadows[at(x, y)] > 0 || border(x, y) < 18 {
                1
            } else {
                2
            };
            if r.n(3) == 0 {
                c.rect(x, y, 1, 2, g[b - 1]);
                c.dot(x - 1, y, g[b]);
                c.dot(x + 1, y - 1, g[b + 2]);
            } else {
                c.rect(x, y, r.n(4) + 1, 1, g[b + r.n(3) as usize]);
            }
        }
    }
    if index == 0 {
        for _ in 0..200 {
            let y = r.n(H);
            let x = stream(y) + r.n(32) - 16;
            if dist[at(x, y)] < 18. {
                continue;
            }
            if water(x, y) < -2 {
                c.rect(x - 1, y, 2 + r.n(5), 1, p.water[2]);
                if r.n(3) == 0 {
                    c.rect(x + 1, y + 1, 2, 1, p.water[3]);
                }
            } else if r.n(3) == 0 {
                stone(&mut c, x, y, 3 + r.n(3), p);
                c.rect(x - 2, y + 2, 5, 1, p.water[3]);
            }
        }
        for &(x, y) in &m.path {
            let cy = BLEED + y * 32 + 16;
            let cx = stream(cy);
            if (BLEED + x * 32..BLEED + x * 32 + 32).contains(&cx) {
                bridge(&mut c, &mut r, cx, cy, p);
            }
        }
    }
    for _ in 0..[355, 230, 110, 130, 130, 0][index] {
        let x = r.n(W);
        let y = r.n(H);
        if dist[at(x, y)] < 23. || water(x, y) < 7 {
            continue;
        }
        match r.n(18) {
            0 | 1 => {
                stone(&mut c, x, y, 5 + r.n(5), p);
                stone(&mut c, x + 6, y + 1, 3, p);
            }
            2 => cluster(&mut c, &mut r, x, y, index),
            3..=6 if index < 2 => {
                let size = 4 + r.n(5);
                c.oval(x, y, size + 1, 3, g[0]);
                canopy(&mut c, &mut r, x, y - 1, size, &p.pine);
            }
            _ => {
                let col = [0xffcf57, 0xff9776, 0xfff5ba, 0xb4ed8c][r.n(4) as usize];
                for _ in 0..3 {
                    let u = x + r.n(9);
                    let v = y + r.n(6);
                    c.rect(u, v, 1, 3, g[1]);
                    c.rect(u - 1, v, 2, 1, col);
                }
            }
        }
    }
    match index {
        1 => farm(&mut c, &mut r, &dist),
        2 => glacier(&mut c, &mut r, &dist),
        3 => marsh(&mut c, &mut r, &dist),
        4 => caldera(&mut c, &mut r, &dist),

        _ => {}
    }
    if index >= 3 {
        pave(&mut c, &dist, index);
    }
    for trunk in &trees {
        tree(&mut c, &mut r, trunk, p);
    }
    shade_edges(&mut c);
    c
}

fn shade_edges(c: &mut Canvas) {
    for y in 0..H {
        for x in 0..W {
            let d = border(x, y);
            if d < 7 {
                let at = (y * W + x) as usize * 4;
                let pixel = &mut c.0.bytes[at..at + 3];
                let weight = ((7 - d) * 4) as u32;
                for (channel, base) in pixel.iter_mut().zip([10, 16, 34]) {
                    *channel = ((u32::from(*channel) * (256 - weight) + base * weight) >> 8) as u8;
                }
            }
        }
    }
}

fn roof(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, p: [u32; 5]) {
    for i in 0..=h {
        let r = (i * w / h + i * i * w / (h * h)) / 2;
        let edge = usize::from(i % 4 == 0);
        c.rect(x - r, y + i, 2 * r + 1, 2, INK);
        c.rect(x - r, y + i, 2 * r + 1, 1, p[1 - edge]);
        c.rect(x - r, y + i, r * 3 / 2 + 1, 1, p[2 - edge]);
        c.rect(x - r, y + i, r, 1, p[3 - edge]);
        c.rect(x - r + 1, y + i, 1, 1, p[4 - edge]);
        if i % 4 == 2 {
            c.dot(x + 1, y + i, p[3]);
        }
    }
    c.rect(x - 1, y - 2, 3, 3, WOOD[3]);
    c.rect(x - 1, y - 2, 2, 2, LIGHT);
}

const BRASS: [u32; 5] = [0x583241, 0x964934, 0xd78a37, 0xffcb65, 0xfff1a4];
fn band(c: &mut Canvas, x: i32, y: i32, w: i32, p: [u32; 5]) {
    c.rect(x - w, y, 2 * w + 1, 4, INK);
    c.rect(x - w, y, 2 * w + 1, 3, p[1]);
    c.rect(x - w + 1, y, w * 3 / 2, 2, p[2]);
    c.rect(x - w + 1, y, w, 1, p[4]);
    c.rect(x - w + 2, y + 2, 2 * w - 3, 1, p[0]);
}

fn masonry(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, p: [u32; 5]) {
    c.rect(x, y, w, h, p[1]);
    for v in 0..h {
        for u in 0..w {
            let col = if u * 4 >= w * 3 {
                1
            } else if u < 3 {
                4
            } else {
                3
            };
            let seam = usize::from(v % 4 == 0 || (u + (v / 4) * 3) % 7 == 0);
            c.dot(x + u, y + v, p[col - seam]);
        }
    }
    c.rect(x, y, w, 2, p[0]);
    c.rect(x, y + h - 1, w, 1, p[1]);
}

// Give all silhouettes a one-pixel keyline without muddying their internal highlights.
fn inked(mut c: Canvas) -> Canvas {
    let image = &c.0.clone();
    for y in 0..image.height as i32 {
        for x in 0..image.width as i32 {
            let solid = |x: i32, y: i32| {
                x >= 0
                    && y >= 0
                    && x < i32::from(image.width)
                    && y < i32::from(image.height)
                    && image.bytes[((x + y * i32::from(image.width)) * 4 + 3) as usize] > 0
            };
            if !solid(x, y)
                && (solid(x - 1, y) || solid(x + 1, y) || solid(x, y - 1) || solid(x, y + 1))
            {
                c.dot(x, y, INK);
            }
        }
    }
    c
}

fn crystal(c: &mut Canvas, x: i32, y: i32, r: i32, tilt: i32) {
    let p = ROOFS[2];
    for i in -2 * r..2 * r {
        let half = (2 * r - i.abs()) * 2 / 3;
        let u = x - i * tilt / 4;
        c.rect(u - half, y + i, 2 * half + 1, 1, p[1]);
        c.rect(u - half, y + i, half * 3 / 2 + 1, 1, p[2]);
        c.rect(u - half, y + i, half, 1, p[3]);
        c.dot(u - half, y + i, p[4]);
        if i.abs() < r {
            c.rect(u - 1, y + i, 2, 1, p[4]);
        }
    }
}

fn tower(k: usize, rank: i32) -> Canvas {
    let mut c = Canvas::new(36, 40);
    let p = ROOFS[k];
    let trim = if rank == 3 { BRASS } else { p };
    let wall = if k == 0 && rank == 1 { WOOD } else { STONE };
    let w = 7 + rank;
    band(&mut c, 17, 34, w + 4, STONE);
    masonry(&mut c, 17 - w, 19, 2 * w + 1, 15, wall);
    for side in [-1, 1] {
        let x = 17 + (w - 1) * side;
        c.rect(x - 2, 22, 5, 12, wall[0]);
        c.rect(x - 1, 22, 3, 12, wall[2]);
        c.rect(x - 1, 22, 1, 12, wall[4]);
        if rank >= 2 {
            c.rect(x - 2, 23, 5, 7, p[1]);
            c.rect(x - 2, 23, 3, 7, p[3]);
            c.rect(x - 1, 30, 3, 2, p[2]);
            c.rect(x, 25, 1, 4, LIGHT);
        }
        if rank == 3 {
            band(&mut c, x, 32, 3, trim);
        }
    }
    c.oval(17, 29, 4, 4, wall[1]);
    c.rect(13, 29, 9, 5, wall[1]);
    c.oval(17, 29, 3, 3, INK);
    c.rect(14, 29, 7, 5, INK);
    c.rect(16, 28, 3, 5, p[3]);
    c.rect(16, 29, 1, 3, LIGHT);
    band(&mut c, 17, 20, w + 4, trim);
    match k {
        0 => {
            c.rect(8, 12, 19, 8, WOOD[0]);
            for x in [8, 25] {
                c.rect(x, 12, 2, 8, WOOD[2]);
                c.rect(x, 15, 1, 5, WOOD[4]);
            }
            c.rect(12, 14, 11, 6, INK);
            c.rect(14, 16, 2, 2, LIGHT);
            c.rect(19, 16, 2, 2, LIGHT);
            if rank >= 2 {
                for x in [6, 28] {
                    c.rect(x - 2, 13, 5, 7, WOOD[1]);
                    roof(&mut c, x, 9, 4, 6, p);
                }
            }
            roof(&mut c, 17, 5 - rank, 12 + rank, 9 + rank, p);
            if rank == 3 {
                roof(&mut c, 17, 3, 8, 6, p);
                for x in [5, 29] {
                    c.rect(x, 16, 2, 9, BRASS[0]);
                    c.oval(x, 14, 2, 3, BRASS[3]);
                    c.rect(x, 12, 1, 4, LIGHT);
                }
            }
            for i in 0..5 {
                c.rect(14 + i, 19 + i, 2, 2, BRASS[3]);
                c.rect(20 - i, 19 + i, 2, 2, BRASS[3]);
            }
        }
        1 => {
            for x in [8, 25] {
                c.oval(x, 20, 5, 5, WOOD[0]);
                c.oval(x, 20, 4, 4, WOOD[2]);
                c.oval(x, 20, 3, 3, WOOD[0]);
                c.oval(x, 20, 1, 1, BRASS[3]);
            }
            c.oval(12, 13, 9, 8, INK);
            c.oval(12, 12, 8, 7, p[1]);
            c.oval(11, 10, 7, 5, p[2]);
            c.rect(7, 7, 5, 2, p[4]);
            for x in 8..=29 {
                for y in 1..=21 {
                    let u = (2 * (x - 12) - (y - 14)) * 2 / 5;
                    if !(0..16).contains(&u) {
                        continue;
                    }
                    let h = ((x - 12) + 2 * (y - 14)) * 2 / 5;
                    let metal = if u <= 1 || (rank > 1 && (6..=8).contains(&u)) {
                        BRASS
                    } else {
                        STONE
                    };
                    let col = match h {
                        -6 | 6 => INK,
                        -5..=-4 => metal[3],
                        -3..=-1 => metal[2],
                        0..=2 => metal[1],
                        3..=5 => metal[0],
                        _ => continue,
                    };
                    c.dot(x, y, col);
                }
            }
            c.oval(26, 8, 7, 7, INK);
            c.oval(26, 8, 6, 6, trim[3]);
            c.oval(27, 8, 5, 5, trim[1]);
            c.oval(28, 8, 4, 4, INK);
            c.rect(22, 4, 4, 1, LIGHT);
            if rank >= 2 {
                for (x, y) in [(7, 28), (14, 28), (10, 22)] {
                    c.oval(x, y, 4, 4, INK);
                    c.oval(x - 1, y - 1, 2, 2, STONE[1]);
                    c.rect(x - 2, y - 2, 2, 1, STONE[4]);
                }
            }
            if rank == 3 {
                for i in 0..4 {
                    c.rect(5 + i, 2 + i, 2, 3, p[4]);
                    c.rect(2 + i, 5 + i, 2, 3, p[3]);
                }
            }
        }
        2 => {
            for side in [-1, 1] {
                if rank >= 2 {
                    crystal(&mut c, 17 + 11 * side, 16, 3, side * 2);
                }
                crystal(&mut c, 17 + 6 * side, 13, 3, side);
            }
            crystal(&mut c, 17, 10, 4, 0);
            band(&mut c, 17, 19, 10, STONE);
            for x in 5..=29 {
                let icicle = (x * 19 % 5) + rank;
                c.rect(x, 19, 1, icicle, p[3]);
                c.rect(x, 19, 1, icicle / 2 + 1, p[4]);
            }
            if rank == 3 {
                for x in [5, 29] {
                    crystal(&mut c, x, 28, 3, 0);
                }
            }
        }
        _ => {
            // Copper windings and a plasma globe on a fork of two conductors.
            for side in [-1, 1] {
                let x = 17 + side * (9 + rank);
                c.rect(x - 1, 10, 3, 11, WOOD[0]);
                for i in 0..3 {
                    band(&mut c, x, 10 + 3 * i, 2, BRASS);
                }
                c.oval(x, 10, 2, 2, p[3]);
                c.dot(x, 9, p[4]);
                if rank >= 2 {
                    c.rect(x, 3, 1, 6, p[3]);
                    c.rect(x - 2, 5, 5, 1, p[4]);
                }
            }
            c.oval(17, 10, 6 + rank, 6 + rank, p[0]);
            c.oval(17, 10, 5 + rank, 5 + rank, p[2]);
            c.oval(15, 8, 3 + rank, 3 + rank, p[3]);
            c.oval(14, 6, 2, 1, p[4]);
            for i in 0..6 {
                c.rect(19 - i, 4 + i, 3, 1, 0xffffff);
                c.rect(19 - i, 10 + i, 3, 1, 0xffffff);
            }
            c.rect(15, 9, 7, 2, 0xffffff);
            for y in [17, 20] {
                band(&mut c, 17, y, 6, trim);
            }
            if rank == 3 {
                for side in [-1, 1] {
                    let x = 17 + 14 * side;
                    c.oval(x, 22, 3, 3, p[0]);
                    c.oval(x, 22, 2, 2, p[3]);
                    c.dot(x - 1, 21, p[4]);
                }
            }
        }
    }
    inked(c)
}
fn fortress() -> Canvas {
    let mut c = Canvas::new(44, 55);
    let p = ROOFS[2];
    masonry(&mut c, 12, 14, 20, 26, STONE);
    roof(&mut c, 22, 4, 12, 13, p);
    for x in [16, 21, 26] {
        c.rect(x, 20, 3, 6, INK);
        c.rect(x + 1, 21, 1, 4, LIGHT);
    }
    masonry(&mut c, 5, 29, 34, 19, STONE);
    for x in [6, 13, 19, 25, 31] {
        c.rect(x, 26, 5, 6, STONE[1]);
        c.rect(x + 1, 26, 4, 4, STONE[4]);
    }
    band(&mut c, 22, 30, 18, STONE);
    for x in [7, 36] {
        masonry(&mut c, x - 5, 24, 11, 24, STONE);
        band(&mut c, x, 25, 6, STONE);
        roof(&mut c, x, 13, 7, 11, p);
        c.rect(x - 3, 29, 7, 11, p[1]);
        c.rect(x - 3, 29, 5, 10, p[2]);
        c.rect(x - 2, 40, 5, 2, p[2]);
        c.rect(x - 1, 42, 3, 1, p[2]);
        c.rect(x, 31, 1, 7, BRASS[4]);
        c.rect(x - 2, 33, 5, 2, BRASS[3]);
        band(&mut c, x, 45, 6, STONE);
    }
    c.oval(22, 40, 8, 7, STONE[1]);
    c.oval(22, 40, 7, 6, BRASS[2]);
    c.oval(22, 40, 6, 5, INK);
    c.rect(16, 40, 13, 10, INK);
    for i in 0..5 {
        c.rect(17 + 2 * i, 36, 1, 4, WOOD[3]);
    }
    for x in [13, 31] {
        c.rect(x, 39, 2, 6, WOOD[0]);
        c.oval(x, 38, 2, 3, 0xff8024);
        c.rect(x, 36, 1, 4, LIGHT);
    }
    for i in 0..3 {
        c.rect(15 - i, 47 + i * 2, 15 + 2 * i, 2, STONE[1]);
        c.rect(15 - i, 47 + i * 2, 15 + 2 * i, 1, STONE[3]);
    }
    inked(c)
}
// Each silhouette has its own proportions. X is the shaded edge, * the glint.
fn pattern(k: usize) -> ([u32; 5], &'static [&'static str]) {
    match k {
        0 => (
            [0x66223a, 0xb73230, 0xed4934, 0xff8147, 0xffde60],
            &[
                "......22..........",
                "......13322.......",
                ".......1223222....",
                "......333333322...",
                ".....34433332221..",
                "....343322222221..",
                "...34332221111121.",
                "...33221XXXXXXX11.",
                "..33221XXXXXXXXX1.",
                "..3321XX**XXX**XX.",
                "..221XXX55XXX55XX.",
                "..221XXX55XXX55XX.",
                "..121XXXXXXXXXXXX.",
                "...12211XXXXXXX1..",
                ".322123333222221..",
                "3321.1112225551...",
                "11..22X11112211...",
                "...2332X22111122..",
                "...1551X11111X55..",
                "....XXX111111XXX..",
                "......XXX..XXX....",
                ".....111X..111X...",
            ],
        ),
        1 => (
            [0x854035, 0xba5a25, 0xf39425, 0xffc442, 0xffea95],
            &[
                ".................44.....34...",
                ".................434...344...",
                "................43224.4324...",
                ".....4..........4322333324...",
                "..44434.........3434444433...",
                "45443334.......43444333333...",
                ".5432234.......344334433334..",
                "..433234....444343333XXX333..",
                "...432334.34433332223355X344.",
                "....43334433333322225553335XX",
                ".....2223333322222555555555X.",
                ".......2332222221X55555555...",
                ".......22222222111X441.......",
                "......22211111...222.........",
                "....2222.11......222222......",
                "..2222....11.......112222....",
                ".111......111........1111....",
            ],
        ),
        2 => (
            [0x312c4a, 0x535475, 0x8789aa, 0xc0c7d7, 0xf6e2b2],
            &[
                "...........3333...........",
                "..5......33444433......5..",
                "..*5....3443333322....5*..",
                "..*55..344442333322..55*..",
                "...55534444322333322555...",
                "...55434433223222222455...",
                "....443422255552222244....",
                ".....3222555225552222.....",
                ".....22223XXXXXX32222.....",
                ".....2322XXXXXXXX2222.....",
                ".....2211X55XX55X1122.....",
                "..4442211XX5XX5XX1122444..",
                ".44333222XXX22XXX22233334.",
                "4432221X1223333221X1222334",
                "3222111.X12333321X.1112223",
                "221111X..XX2222XX..X111122",
                "XXX12XX.3321111223.XX21XXX",
                ".23121.333322223333.12132.",
                ".12121.555555555555.12121.",
                ".11111.211122221112.11111.",
                "..222...2111111112...222..",
                ".......1111....1111.......",
                "......33222....22223......",
                "......11111....11111......",
            ],
        ),
        _ => (
            [0x442944, 0x68435b, 0xbe3543, 0xff682e, 0xffce52],
            &[
                "....2.........4.........2....",
                "....32.......45.........32...",
                "....352.....45444......253...",
                "....3542...4543544....2453...",
                "....245322.34323.22223542....",
                ".....2453122222222134542.....",
                "......23211211121112322......",
                "......21111251521111112......",
                "...22.2111XX4*4XX111112.22...",
                "..2332221XXXXXXXXXXX1222332..",
                ".23543221X55XXXXX55X12234532.",
                ".25433221XX*5XXX5*XX12233452.",
                "2342111231XXXXXXXXX1321112432",
                "22112111331222222213311121122",
                "11124421123444444432112442111",
                "11235532212345*54321223553211",
                "12321233211245554211233212321",
                "21221122321124442112322112212",
                "11231111223112121132211113211",
                "11122111122421112422111122111",
                "212112211.223222322.112211212",
                "12331112..111333111..21113321",
                "11223322..211222112..22332211",
                ".122211..21111111112..112221.",
                "..1111...11122122111...1111..",
                "........12211...11221........",
                ".......211121...121112.......",
                "......2211221...1221122......",
                "......1111111...1111111......",
            ],
        ),
    }
}

fn pigment(k: usize, p: [u32; 5], j: usize, pixel: u8) -> Option<u32> {
    Some(match pixel {
        b'5' if k == 2 && (10..=11).contains(&j) => 0xff6343,
        b'1'..=b'5' => p[(pixel - b'1') as usize],
        b'X' => INK,
        b'*' => 0xffffe8,
        _ => return None,
    })
}

fn enemy(k: usize) -> Canvas {
    let (palette, rows) = pattern(k);
    let mut c = Canvas::new(32, 32);
    let x = (32 - rows[0].len() as i32) / 2;
    let y = 30 - rows.len() as i32;
    for (j, row) in rows.iter().enumerate() {
        for (i, pixel) in row.bytes().enumerate() {
            if let Some(col) = pigment(k, palette, j, pixel) {
                c.dot(x + i as i32, y + j as i32, col);
            }
        }
    }
    inked(c)
}

pub struct Art {
    pub maps: Vec<Texture2D>,
    pub towers: Vec<Texture2D>,
    pub foes: Vec<Texture2D>,
    pub motion: motion::Atlas,
    pub dragon: dragon::Dragon,
    pub castle: Texture2D,
    pub landmarks: Vec<Texture2D>,
    pub fireball: Texture2D,
    pub timber: Texture2D,
    pub sails: Texture2D,
    upgrades: [Vec<Texture2D>; 2],
}
impl Art {
    pub fn new(book: &Book) -> Self {
        let rank = |n| (0..4).map(|k| tower(k, n).texture()).collect();
        Self {
            maps: book
                .levels
                .iter()
                .enumerate()
                .map(|(i, m)| landscape(m, i).texture())
                .collect(),
            towers: rank(1),
            upgrades: [rank(2), rank(3)],
            foes: (0..4).map(|i| enemy(i).texture()).collect(),
            castle: fortress().texture(),
            landmarks: (0..book.levels.len()).map(emblems::landmark).collect(),
            fireball: emblems::fireball(),
            timber: emblems::timber(),
            motion: motion::Atlas::new(),
            dragon: dragon::Dragon::new(),
            sails: sails().texture(),
        }
    }
    pub fn tower(&self, kind: usize, rank: u32) -> &Texture2D {
        if rank <= 1 {
            &self.towers[kind]
        } else {
            &self.upgrades[rank as usize - 2][kind]
        }
    }
}

/// Native windows use the three small rasters. The signed macOS application
/// uses its full-resolution ICNS instead (see config in main.rs).
pub fn window_icon() -> macroquad::miniquad::conf::Icon {
    fn rgba<const N: usize>(png: &[u8]) -> [u8; N] {
        let image = Image::from_file_with_format(png, Some(ImageFormat::Png)).expect("window icon");
        assert_eq!(image.width, image.height);
        image.bytes.try_into().expect("icon dimensions")
    }
    macroquad::miniquad::conf::Icon {
        small: rgba(include_bytes!("../assets/icons/16.png")),
        medium: rgba(include_bytes!("../assets/icons/32.png")),
        big: rgba(include_bytes!("../assets/icons/64.png")),
    }
}

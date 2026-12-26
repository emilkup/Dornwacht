//! Pixel panorama for the title scene. The keep and the mountains are
//! painted once, with embers, birds, moving banners and stars on top.
use crate::art::rgb;
use macroquad::prelude::*;

struct Painter {
    image: Image,
    seed: u32,
}
impl Painter {
    fn random(&mut self, n: i32) -> i32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.seed >> 8) % n as u32) as i32
    }
    fn block(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        let col = rgb(color);
        for j in y.max(0)..(y + h).min(352) {
            for i in x.max(0)..(x + w).min(512) {
                self.image.set_pixel(i as u32, j as u32, col);
            }
        }
    }
    fn fir(&mut self, x: i32, y: i32, h: i32, c: u32) {
        self.block(x - 1, y - h, 2, h, c);
        for j in 0..h * 9 / 10 {
            let w = (j as f32 * 0.26 * (0.6 + 0.4 * ((j * 7 % h) as f32 / h as f32))) as i32;
            let l = self.random(w / 3 + 1);
            let r = self.random(w / 3 + 1);
            self.block(x - w + l, y - h + j, w * 2 + 1 - l - r, 2, c);
        }
    }
    fn spire(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.block(x - w, y, 2 * w, 248 - y, 0x201c39);
        self.block(x - w, y, w * 2 / 3, 245 - y, 0x50324c);
        self.block(x - w, y, 2, 245 - y, 0xee8a57);
        self.block(x - w - 2, y - 2, 2 * w + 4, 6, 0x2a1c37);
        self.block(x - w - 2, y, 2 * w / 3, 2, 0xa65047);
        for j in 0..h {
            let width = (j * j * (w + 4) / (h * h)).max(1);
            self.block(x - width, y + j - h, width * 2 + 1, 1, 0x251d3c);
            self.block(x - width, y + j - h, width * 2 / 3, 1, 0x743c50);
            self.block(x - width, y + j - h, 1, 1, 0xffac65);
        }
        self.block(x - 1, y - h - 5, 2, 7, 0x201c39);
        self.block(x - 1, y - h - 6, 2, 2, 0xffce73);
        for j in (y + 9..232).step_by(13) {
            for i in (x - w + 4..x + w - 1).step_by(6) {
                if self.random(6) < 3 {
                    self.block(i - 1, j - 1, 4, 7, 0x903d39);
                    self.block(i, j, 2, 4, 0xffd465);
                    self.block(i, j, 1, 2, 0xfff6af);
                } else {
                    self.block(i, j, 2, 4, 0x15132d);
                }
            }
        }
    }
}
fn mix(a: u32, b: u32, t: f32) -> u32 {
    let channel =
        |k: u32| (((a >> k) & 255) as f32 * (1. - t) + ((b >> k) & 255) as f32 * t) as u32;
    channel(16) << 16 | channel(8) << 8 | channel(0)
}
pub fn panorama() -> Texture2D {
    let mut p = Painter {
        image: Image::gen_image_color(512, 352, BLANK),
        seed: 127,
    };
    let bands = [
        (0, 0x151837),
        (58, 0x453769),
        (112, 0xad546a),
        (156, 0xff9154),
        (201, 0xffdc83),
        (240, 0x7f4a61),
        (352, 0x18152c),
    ];
    for band in bands.windows(2) {
        let [(a, c), (b, d)] = band else {
            unreachable!()
        };
        for y in *a..*b {
            p.block(
                0,
                y,
                512,
                1,
                mix(*c, *d, ((y - a) / 3 * 3) as f32 / (b - a) as f32),
            );
        }
    }
    for y in 62..206 {
        for x in 265..415 {
            let d = (((x - 345i32).pow(2) + (y - 144i32).pow(2)) as f32).sqrt();
            if d < 40. {
                p.block(x, y, 1, 1, if y < 146 { 0xfff5b0 } else { 0xffde7c });
            } else if d < 73. {
                let base = p.image.get_pixel(x as u32, y as u32);
                p.image.set_pixel(
                    x as u32,
                    y as u32,
                    Color::from_vec(base.to_vec().lerp(rgb(0xffbf57).to_vec(), (73. - d) / 58.)),
                );
            }
        }
    }
    for i in 0..33 {
        let (x, y) = (p.random(512), p.random(124) + 25);
        let shade = if y < 75 {
            0x543761
        } else if y < 120 {
            0x9e4964
        } else {
            0xed7150
        };
        let w = p.random(60) + 18;
        for _ in 0..10 {
            let dx = p.random(w);
            let h = p.random(7) + 1;
            p.block(x + dx, y - h, w / 2, h, shade);
        }
        let len = p.random(w) + 22;
        p.block(
            x + 6,
            y,
            len,
            1,
            if i % 3 == 0 { 0xffc475 } else { 0xfc8a69 },
        );
    }
    for (layer, shade) in [0xa55563, 0x743f60, 0x44325a, 0x292445]
        .into_iter()
        .enumerate()
    {
        let mut jitter = 0;
        for x in 0..512 {
            let f = x as f32;
            let t = layer as f32;
            jitter = (jitter + p.random(3) - 1).clamp(-4, 4);
            let ridge =
                (188. + t * 20. + (f * 0.032 + t * 2.).sin() * 17. + (f * 0.074 + t).cos() * 6.
                    - (f - 320.).abs() * 0.13) as i32
                    + jitter;
            p.block(x, ridge, 1, 290 - ridge, shade);
            if layer >= 2 && p.random(3) == 0 {
                let h = 4 + p.random(10);
                p.fir(x, ridge + 2, h, shade);
            }
        }
    }
    // Light reflected in the valley.
    for y in 252..352 {
        let w = (y - 252) * 2 + 20;
        let tint = mix(0xb4676e, 0x252044, (y - 252) as f32 / 100.);
        p.block(315 - w, y, w * 2, 1, tint);
        for _ in 0..4 {
            let x = p.random(w) - w / 2;
            let len = p.random(18) + 1;
            p.block(
                319 + x,
                y,
                len,
                1,
                if x.abs() < 16 { 0xffad6a } else { 0x945775 },
            );
        }
    }
    for (x, y, w, h) in [
        (457, 157, 8, 36),
        (413, 136, 11, 45),
        (382, 170, 7, 31),
        (430, 118, 12, 55),
        (402, 161, 9, 38),
        (443, 165, 10, 39),
    ] {
        p.spire(x, y, w, h);
    }
    p.block(373, 194, 88, 31, 0x241d37);
    for x in (375..461).step_by(7) {
        p.block(x, 190, 4, 5, 0x241d37);
        p.block(x, 190, 4, 1, 0xe26e44);
        p.block(x, 199, 2, 3, 0xffb54d);
    }
    for (x, w) in [(379, 9), (414, 12), (458, 8)] {
        p.spire(x, 183, w, 29);
    }
    let mut shift = 0;
    for x in 0..512 {
        shift = (shift + p.random(3) - 1).clamp(-6, 6);
        let base = if x < 325 {
            (269. + x as f32 * 0.29 + (x as f32 * 0.023).sin() * 12.) as i32
        } else if x < 375 {
            322 - (x - 325) * 2
        } else {
            217 + (x - 416i32).abs() / 6
        };
        let y = base + shift;
        p.block(x, y, 1, 352 - y, 0x17152b);
        if x > 322 && x < 462 && p.random(3) == 0 {
            let len = p.random(30) + 2;
            p.block(x, y, 2, len, 0x35213a);
        }
        if !(331..461).contains(&x) && p.random(4) == 0 {
            let h = p.random(35) + 15;
            p.fir(x, y + 5, h, 0x17152b);
        }
    }
    for i in 0..76 {
        let x = if i < 36 {
            p.random(125)
        } else {
            p.random(150) + 366
        };
        let h = if !(42..=480).contains(&x) {
            p.random(136) + 52
        } else {
            p.random(80) + 17
        };
        p.fir(x, 362, h, 0x0e1122);
    }
    let tex = Texture2D::from_image(&p.image);
    tex.set_filter(FilterMode::Nearest);
    tex
}
pub fn draw(tex: &Texture2D, t: f32) {
    draw_texture_ex(
        tex,
        0.,
        0.,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(1280., 880.)),
            ..Default::default()
        },
    );
    for i in 0..70 {
        let f = i as f32;
        let x = (f * 132.57) % 1280.;
        let y = (f * 73.35) % 217.;
        let a = 0.56 + 0.4 * (t * 2.35 + f * 72.).sin();
        let col = Color::new(1., 0.88, 0.65, a);
        draw_rectangle(x, y, 2.5, 2.5, col);
        if i % 7 == 0 && a > 0.67 {
            draw_rectangle(x - 3., y, 8.5, 2.5, col);
            draw_rectangle(x, y - 3., 2.5, 8.5, col);
        }
    }
    for (x, y) in [(1075., 149.), (1032., 219.), (1143., 293.)] {
        for j in 0..14 {
            let f = j as f32;
            let dy = 2.5 * (2. * (f * 0.35 - t * 4.).sin()).round();
            draw_rectangle(
                x + 2. + f * 2.5,
                y + dy,
                2.5,
                17.5 - (f - 7.).abs(),
                rgb(if j < 8 { 0xc2333c } else { 0xfb5649 }),
            );
        }
    }
    for i in 0..6 {
        let x = (t * 27. + i as f32 * 34.).rem_euclid(1600.) - 200.;
        let y = 340. + (i as f32 * 4.).cos() * 31. + (t * 1.3).sin() * 9.;
        for j in -3i32..=3 {
            let wing = (j.abs() as f32 * (t * 6. + i as f32).cos()).round();
            draw_rectangle(x + j as f32 * 2., y + 2. * wing, 2., 2., rgb(0x261731));
        }
    }
}

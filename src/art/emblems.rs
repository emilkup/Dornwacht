//! Small silhouettes cut from the same scenery as the maps.
use super::*;

pub(super) fn landmark(i: usize) -> Texture2D {
    let mut c = Canvas::new(96, 96);
    let mut r = Rand(4771);
    match i {
        0 => {
            for (x, y, h) in [(31, 76, 45), (66, 77, 51), (46, 84, 67)] {
                tree(
                    &mut c,
                    &mut r,
                    &Tree {
                        x,
                        y,
                        h,
                        round: false,
                    },
                    &PALETTES[0],
                );
            }
        }
        1 => {
            windmill(&mut c, 48, 85);
            let rotor = sails().0;
            for x in 0..78 {
                for y in 0..78 {
                    let col = rotor.get_pixel(x, y);
                    if col.a != 0. {
                        c.0.set_pixel(9 + x, 4 + y, col);
                    }
                }
            }
        }
        2 => {
            peak(&mut c, &mut r, 60, 74, 50);
            peak(&mut c, &mut r, 40, 80, 61);
        }
        3 => {
            toadstool(&mut c, &mut r, 50, 78, 43);
            toadstool(&mut c, &mut r, 26, 82, 28);
            for (x, y) in [(80, 50), (20, 37), (70, 74), (14, 26)] {
                c.rect(x - 1, y - 3, 3, 7, 0x88ffda);
                c.rect(x - 3, y - 1, 7, 3, 0x88ffda);
            }
        }
        4 => volcano(&mut c, &mut r, 48, 76, 42),
        _ => {
            c.oval(48, 34, 25, 25, 0xffda96);
            c.oval(55, 28, 21, 21, 0x3e376f);
            column(&mut c, 26, 77, 44);
            column(&mut c, 67, 77, 44);
            crystal(&mut c, 47, 63, 12, 0);
        }
    }
    inked(c).texture()
}

pub(super) fn fireball() -> Texture2D {
    let mut c = Canvas::new(32, 32);
    let mut r = Rand(573);
    for (x, y, w, h) in [
        (6, 19, 3, 11),
        (10, 18, 4, 10),
        (14, 18, 5, 16),
        (18, 19, 4, 12),
        (21, 20, 3, 7),
    ] {
        for j in 0..h {
            let u = x + j / 2;
            let d = w - j * w / h;
            c.rect(u - d, y - j, d * 2, 1, 0xb5332c);
            c.rect(u - d + 1, y - j, d * 2 - 1, 1, 0xf84a28);
            if j < h - 2 {
                c.rect(u - d + 1, y - j, d, 1, 0xff9132);
            }
        }
    }
    for _ in 0..13 {
        c.dot(6 + r.n(22), 3 + r.n(13), 0xffb334);
    }
    for (x, y, r, p) in [
        (13, 20, 9, 0xc13430),
        (13, 19, 8, 0xff6226),
        (14, 18, 7, 0xffb623),
        (14, 18, 5, 0xffed75),
        (15, 17, 3, 0xffffda),
    ] {
        c.oval(x, y, r, r, p);
    }
    c.rect(6, 23, 3, 2, 0xffb235);
    c.rect(8, 25, 4, 1, 0xffb235);
    inked(c).texture()
}

// A stepped timber sill. The tower sprites stand above the front rail.
pub(super) fn timber() -> Texture2D {
    let mut c = Canvas::new(244, 46);
    let mut rng = Rand(824);
    for y in 0..46 {
        let start = match y {
            0..=1 => 7,
            2..=3 => 4,
            4..=6 => 2,
            _ => 0,
        };
        c.rect(
            start,
            y,
            244 - 2 * start,
            1,
            match y {
                0 | 4 | 44.. => 0x150f22,
                1 => 0xe3aa6c,
                2 => 0x99533c,
                3 => 0x573040,
                5..=28 => 0x332333,
                29 => 0x996145,
                30 => 0x643a37,
                31 => 0x120f20,
                32..=42 => 0x211827,
                _ => 0x623743,
            },
        );
    }
    for _ in 0..105 {
        let x = 7 + rng.n(213);
        let y = 6 + rng.n(22);
        c.rect(
            x,
            y,
            3 + rng.n(17),
            1,
            if rng.n(3) == 0 { 0x3f2937 } else { 0x2d1f2e },
        );
    }
    for x in [2, 236] {
        c.rect(x, 5, 6, 39, 0x1a1224);
        c.rect(x + 1, 4, 4, 38, 0x7d4850);
        c.rect(x + 1, 4, 1, 38, 0xc58759);
        for y in [6, 33] {
            c.rect(x, y, 6, 6, 0x402538);
            c.rect(x + 1, y + 1, 4, 4, 0xba713c);
            c.rect(x + 1, y + 1, 3, 2, 0xffdf8f);
        }
    }
    c.texture()
}

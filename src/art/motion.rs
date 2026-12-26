//! Bake the directional poses into a single sheet. The soles meet the ground at
//! row 37, independently of head, shoulder, and tail movement.
use super::{Canvas, INK, inked, pattern, pigment};
use macroquad::prelude::*;
use std::f32::consts::TAU;

const SIDE: i32 = 44;
const FRAMES: i32 = 16;
const FOOT: i32 = 37;
const MID: i32 = SIDE / 2;
#[derive(Clone, Copy, PartialEq)]
enum View {
    Side,
    Front,
    Back,
}
const VIEWS: [View; 3] = [View::Side, View::Front, View::Back];

pub struct Atlas(Texture2D);
impl Atlas {
    pub fn new() -> Self {
        let mut sheet = Canvas::new((SIDE * FRAMES) as u16, (SIDE * 24) as u16);
        for k in 0..4 {
            for view in VIEWS {
                for f in 0..FRAMES {
                    let tile = pose(k, view, f).0;
                    let row = k as i32 * 3 + view as i32;
                    for y in 0..SIDE {
                        let src = (y * SIDE * 4) as usize;
                        let dst = (((row * SIDE + y) * FRAMES + f) * SIDE * 4) as usize;
                        let n = 4 * SIDE as usize;
                        sheet.0.bytes[dst..dst + n].copy_from_slice(&tile.bytes[src..src + n]);
                    }
                }
            }
        }
        // Preserve the silhouette and remap the entire value range to ice.
        // Multiplying warm fur by a blue tint would turn the fox green.
        let (normal, ice) = sheet
            .0
            .bytes
            .split_at_mut((SIDE * SIDE * FRAMES * 12 * 4) as usize);
        for (src, dst) in normal
            .as_chunks::<4>()
            .0
            .iter()
            .zip(ice.as_chunks_mut::<4>().0)
        {
            if src[3] == 0 {
                continue;
            }
            let value = (src[0] as u16 * 2 + src[1] as u16 * 3 + src[2] as u16) / 6;
            let col: u32 = match value {
                0..=39 => 0x182b50,
                40..=67 => 0x225f9a,
                68..=96 => 0x348cc9,
                97..=130 => 0x5bcdeb,
                131..=179 => 0x95edff,
                _ => 0xe9ffff,
            };
            dst.copy_from_slice(&((col << 8) | 255).to_be_bytes());
        }
        Self(sheet.texture())
    }
    pub fn draw(&self, k: usize, feet: Vec2, dir: Vec2, gait: f32, frozen: bool) {
        let view = if dir.x.abs() >= dir.y.abs() {
            View::Side
        } else if dir.y > 0. {
            View::Front
        } else {
            View::Back
        };
        let scale = [2., 1.94, 2.2, 2.64][k];
        let f = (gait * FRAMES as f32).floor();
        let size = SIDE as f32;
        let origin = feet - vec2(MID as f32, FOOT as f32) * scale;
        draw_texture_ex(
            &self.0,
            origin.x,
            origin.y,
            WHITE,
            DrawTextureParams {
                source: Some(Rect::new(
                    f * size,
                    (k * 3 + view as usize + usize::from(frozen) * 12) as f32 * size,
                    size,
                    size,
                )),
                dest_size: Some(Vec2::splat(size * scale)),
                flip_x: view == View::Side && dir.x < 0.,
                ..Default::default()
            },
        );
    }
}

// Pixel-wide rows, including diagonals, without subpixel gaps.
fn limb(c: &mut Canvas, a: (i32, i32), b: (i32, i32), width: i32, col: u32) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let steps = dx.abs().max(dy.abs()).max(1);
    for i in 0..=steps {
        c.rect(
            a.0 + dx * i / steps - width / 2,
            a.1 + dy * i / steps,
            width,
            2,
            col,
        );
    }
}

fn pose(k: usize, view: View, f: i32) -> Canvas {
    let mut c = Canvas::new(SIDE as u16, SIDE as u16);
    let t = f as f32 / FRAMES as f32;
    if k == 1 {
        fox(&mut c, view, t);
    } else {
        walker(&mut c, k, view, t);
    }
    inked(c)
}

fn walker(c: &mut Canvas, k: usize, view: View, t: f32) {
    let (p, rows) = pattern(k);
    let side = view == View::Side;
    let back = view == View::Back;
    let (leg, arm, arm_width, span, boot) = match k {
        0 => (20, 16, 7, 3, 4),
        2 => (21, 11, 7, 4, 5),
        _ => (25, 9, 9, 5, 7),
    };
    let a = TAU * t;
    let sway = (a.sin() * if k == 3 { 2. } else { 1. }).round() as i32;
    let bob = match k {
        0 => [0, 1, 1, 0, -1, -2, -2, -1],
        2 => [0, 1, 1, 1, 0, 0, -1, -1],
        _ => [1, 2, 2, 1, 0, -1, -1, 0],
    }[(t * 16.) as usize % 8];
    let x = MID - rows[0].len() as i32 / 2 + if side { 0 } else { sway };
    let y = FOOT - rows.len() as i32 - 1 + bob;
    // The stance foot travels backwards at road speed. The other foot folds
    // under the body, clears the ground, then reaches ahead for heel strike.
    for sign in [1, -1] {
        let u = (t + if sign > 0 { 0.5 } else { 0. }).fract();
        let swing = ((u - 0.5) * 2.).max(0.);
        let reach = if u < 0.5 {
            6. - 24. * u
        } else {
            -6. * (swing * TAU * 0.5).cos()
        };
        let lift = ((swing * TAU * 0.5).sin() * if k == 3 { 3. } else { 4. }).round() as i32;
        let hip = MID + sign * if side { span / 2 } else { span };
        let foot_x = hip + if side { reach.round() as i32 } else { 0 };
        let foot_y = FOOT - lift
            + if side {
                -i32::from(sign > 0)
            } else {
                (reach / 3.).round() as i32 * if back { -1 } else { 1 }
            };
        let knee = (
            (hip + foot_x) / 2 + if side { 1 + lift / 2 } else { 0 },
            foot_y - 3,
        );
        let shade = if sign > 0 && side { INK } else { p[0] };
        limb(c, (hip, y + leg - 2), knee, boot - 1, shade);
        limb(c, knee, (foot_x, foot_y - 1), boot - 2, shade);
        let toe = foot_x - boot / 2 + i32::from(side);
        c.rect(toe, foot_y - 1, boot, 2, shade);
        c.rect(toe, foot_y - 2, boot - 1, 2, p[1]);
        c.rect(toe + 1, foot_y - 2, 2, 1, if k == 3 { p[3] } else { p[2] });
    }
    // Draw the far arm, body and near arm in that order. The hands swing
    // counter to the boots, with more drag in the heavy gauntlets.
    for layer in [1, 0, -1] {
        for (j, row) in rows.iter().enumerate().take(leg as usize) {
            for (i, pixel) in row.bytes().enumerate() {
                let Some(mut color) = pigment(k, p, j, pixel) else {
                    continue;
                };
                let (i, j) = (i as i32, j as i32);
                let mut dx = 0;
                let mut dy = 0;
                let part = if j < arm {
                    0
                } else if i < arm_width && !(k == 0 && i < 3) {
                    -1
                } else if i >= row.len() as i32 - arm_width && (k != 0 || i >= 14) {
                    1
                } else {
                    0
                };
                if layer != part {
                    continue;
                }
                if part != 0 {
                    let progress = (j - arm + 1) as f32 / (leg - arm) as f32;
                    let swing = (a - 0.32).cos() * part as f32;
                    dx = if side {
                        (swing * progress * if k == 3 { 3. } else { 5. }).round() as i32 - part * 2
                    } else {
                        (progress * swing.abs() * part as f32).round() as i32
                    };
                    dy = if side {
                        -(progress * swing.abs() * 2.).round() as i32
                    } else {
                        (progress * swing * 2.).round() as i32
                    };
                } else if k == 0 && j >= 14 && i < 5 {
                    // Scarf, fixed at the neck.
                    dx = if side { -2 } else { 0 };
                    dy =
                        (((4 - i) as f32 * 0.56) * (a * 2. - i as f32 * 0.48).sin()).round() as i32;
                } else if side && j < arm {
                    dx = if k == 0 { 1 } else { 2 };
                }
                if back {
                    // Folded cloth, steel plates or basalt in place of the face.
                    match k {
                        0 if (6..=13).contains(&j) && i >= 5 => {
                            color = p[if i + j < 18 {
                                2
                            } else if i + j < 24 {
                                1
                            } else {
                                0
                            }]
                        }
                        2 if (7..=13).contains(&j) && (8..=17).contains(&i) => {
                            color = p[if j == 11 || i == 13 {
                                0
                            } else if i < 13 {
                                2
                            } else {
                                1
                            }]
                        }
                        3 if (7..=17).contains(&j) && (9..=19).contains(&i) => {
                            color = if (i - 14).abs() == (j % 5) / 2 {
                                p[3]
                            } else {
                                p[((i + j) / 4 % 2) as usize]
                            }
                        }
                        _ => {}
                    }
                }
                c.dot(x + i + dx, y + j + dy, color);
            }
        }
    }
}

fn fox(c: &mut Canvas, view: View, t: f32) {
    let (p, rows) = pattern(1);
    let a = t * TAU;
    let side = view == View::Side;
    let y = FOOT - 20 - (a.cos() * 1.5).round() as i32;
    // Two pairs of paws with staggered landings and a suspended extension.
    for far in [true, false] {
        for fore in [false, true] {
            let u = (t + if fore { 0. } else { 0.62 } + if far { 0.10 } else { 0. }).fract();
            let swing = ((u - 0.1) / 0.28).clamp(0., 1.);
            let follow = (u - 0.38).rem_euclid(1.) / 0.72;
            let (dx, lift) = if (0.1..0.38).contains(&u) {
                (6. - 12. * swing, 0.)
            } else {
                (
                    -6. * (follow * TAU * 0.5).cos(),
                    (follow * TAU * 0.5).sin() * 5.,
                )
            };
            let hip = if side {
                MID + if fore { 4 } else { -6 }
            } else {
                MID + if far { -4 } else { 4 }
            };
            let paw = hip + if side { dx.round() as i32 } else { 0 };
            let sole = FOOT
                - (lift * 0.78).round() as i32
                - if side {
                    i32::from(far)
                } else {
                    i32::from(fore == (view == View::Back)) * 4 - (dx / 4.).round() as i32
                };
            let knee = (
                (hip + paw) / 2
                    + if !side {
                        0
                    } else if fore {
                        -1
                    } else {
                        2
                    },
                y + 14,
            );
            let col = if far { p[0] } else { p[1] };
            limb(c, (hip, y + 11), knee, 3, col);
            limb(c, knee, (paw, sole - 1), 2, col);
            c.rect(paw - 1, sole - 1, 3, 2, p[0]);
        }
    }
    if side {
        for (j, row) in rows.iter().enumerate().take(13) {
            for (i, chip) in row.bytes().enumerate() {
                let Some(color) = pigment(1, p, j, chip) else {
                    continue;
                };
                let mut dy = 0;
                if i < 10 {
                    dy = ((10 - i) as f32 * 0.33 * (a + i as f32 * 0.19).sin()).round() as i32;
                } else if i >= 16 {
                    dy = (a - 0.6).cos().round() as i32;
                }
                let ear = if j < 4 && i > 15 {
                    ((4 - j) as f32 * 0.55 * (1. - a.cos())).round() as i32
                } else {
                    0
                };
                c.dot(MID - 14 + i as i32 - ear, y + j as i32 + dy, color);
            }
        }
    } else {
        c.oval(MID, y + 10, 6, 6, p[1]);
        c.oval(MID, y + 11, 5, 4, p[3]);
        for s in [-1, 1] {
            for j in 0..6 {
                c.rect(MID + s * (6 - j / 2) - j / 2, y + j - 2, 1 + j, 2, p[2]);
                if j >= 2 {
                    c.dot(MID + s * (6 - j / 2), y + j - 1, p[0]);
                }
            }
        }
        c.oval(MID, y + 6, 7, 5, p[2]);
        c.oval(MID, y + 4, 4, 2, p[3]);
        if view == View::Front {
            c.oval(MID, y + 9, 6, 3, p[4]);
            for s in [-1, 1] {
                c.rect(MID + s * 4 - 1, y + 5, 2, 3, INK);
                c.dot(MID + s * 4 - 1, y + 5, 0xffffff);
            }
            c.rect(MID - 1, y + 8, 3, 2, INK);
        } else {
            for j in 0..11 {
                let x = MID + ((a.sin() * 0.72 + 0.38) * j as f32).round() as i32;
                c.oval(
                    x,
                    y + 13 - j,
                    if j < 9 { 3 } else { 2 },
                    2,
                    if j >= 8 { p[4] } else { p[1] },
                );
                c.dot(x - 2, y + 13 - j, p[3]);
            }
        }
    }
}

#[test]
fn poses_are_complete_and_stay_inside_the_sheet() {
    let debug = std::env::var("DORNWACHT_POSES").ok();
    let mut sheet = Canvas::new((8 * SIDE) as u16, (12 * SIDE) as u16);
    for k in 0..4 {
        for view in VIEWS {
            let mut frames = std::collections::HashSet::new();
            for f in 0..FRAMES {
                let tile = pose(k, view, f).0;
                for x in 0..SIDE {
                    for edge in [0, SIDE - 1] {
                        assert_eq!(tile.get_pixel(x as u32, edge as u32).a, 0.);
                        assert_eq!(tile.get_pixel(edge as u32, x as u32).a, 0.);
                    }
                }
                if debug.is_some() && f % 2 == 0 {
                    for y in 0..SIDE {
                        for x in 0..SIDE {
                            sheet.0.set_pixel(
                                (f / 2 * SIDE + x) as u32,
                                (12 * SIDE - 1 - ((k as i32 * 3 + view as i32) * SIDE + y)) as u32,
                                tile.get_pixel(x as u32, y as u32),
                            );
                        }
                    }
                }
                frames.insert(tile.bytes);
            }
            assert!(frames.len() >= 8);
        }
    }
    if let Some(path) = debug {
        sheet.0.export_png(&path);
    }
}

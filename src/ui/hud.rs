use super::*;

pub(super) fn over_controls(app: &App, p: Vec2) -> bool {
    p.y >= 766.
        && (p.x <= 223.
            || p.x >= 1003.
            || if app.inspected.is_some() {
                (232.0..=999.).contains(&p.x)
            } else {
                (374.0..=906.).contains(&p.x)
            })
}

fn medallion(x: f32, y: f32, edge: u32, fill: u32) {
    for (r, dy, col) in [
        (47, 4, 0x140e1e),
        (47, 0, BG),
        (44, 0, edge),
        (41, 0, 0x592f36),
        (39, 0, BG),
        (36, 0, fill),
    ] {
        for j in -r / 2..=r / 2 {
            let w = ((r * r - j * j * 4) as f32).sqrt().round();
            rect(x - w, y + (j * 2 + dy) as f32, 2. * w, 2., col);
        }
    }
    for dx in [-42., 42.] {
        gem(x + dx, y, 4., GOLD);
    }
}

impl Ui<'_> {
    pub(super) fn hud(&mut self, app: &App, b: &Book) {
        let g = &app.game;
        let m = &b.levels[g.level];
        let width = if g.gold >= 1000 { 246. } else { 220. };
        // Flat readouts don't share the raised bevel of the controls.
        plaque(Rect::new(22., 20., width, 54.));
        heart(48., 46.);
        self.label(&g.lives.to_string(), 86., 58., 39., BONE);
        rect(120., 31., 2., 32., 0x60404c);
        coin(148., 47.);
        self.label(&g.gold.to_string(), width * 0.5 + 84., 58., 39., GOLD);
        banner(640., -14., 252., 89., g.level);
        self.label(&m.name, 640., 30., 37., BONE);
        let wave = g.wave + usize::from(g.phase == Phase::Ready);
        self.label(
            &format!("Welle  {wave} / {}", m.waves.len()),
            640.,
            57.,
            26.,
            GOLD,
        );
        let n = m.waves[wave - 1].len();
        let remaining = g.queue.len() + g.enemies.len();
        let progress = if g.phase == Phase::Ready {
            0.
        } else {
            1. - remaining as f32 / n as f32
        };
        rect(533., 63., 214., 9., BG);
        rect(535., 65., 210. * progress, 5., MINT);
        for x in [532., 748.] {
            gem(x, 67., 4., GOLD);
        }
        self.icon_button(1012., 46., Action::Maps, 3, "Karten  [L]");
        self.fullscreen_button(1084., 46., app);
        let speed = Rect::new(1127., 17., 58., 58.);
        let hot = self.hit(speed, Action::Speed);
        panel(speed, PANEL, if hot { GOLD } else { EDGE });
        self.label(
            &format!("{}x", app.speed),
            1156.,
            57.,
            34.,
            if app.speed == 1 { BONE } else { GOLD },
        );
        if hot {
            self.hint("Tempo  [Tab]", 1156., 102.);
        }
        self.icon_button(1228., 46., Action::Pause, 0, "Pause  [P]");
        for i in 0..31 {
            draw_rectangle(
                0.,
                H - 4. - i as f32 * 4.,
                W,
                4.,
                fade(0x100c21, 0.65 * (1. - i as f32 / 31.).powi(2)),
            );
        }
        if let Some(i) = app.inspected {
            self.upgrades(app, b, i);
        } else {
            self.belt(app, b);
        }
        self.spells(app);
        if matches!(g.phase, Phase::Ready | Phase::Running) {
            let ready = g.phase == Phase::Ready;
            let mut count = [0; 4];
            if ready {
                for s in &m.waves[g.wave] {
                    count[s.kind] += 1;
                }
            } else {
                for s in &g.queue {
                    count[s.kind] += 1;
                }
                for e in &g.enemies {
                    count[e.kind] += 1;
                }
            }
            // Show the composition before the first click and during the wave.
            let groups = count.iter().filter(|&&n| n > 0).count();
            let y = if ready { 785. } else { 801. };
            let mut x = 1130. - (groups as f32 - 1.) * 30.;
            plaque(Rect::new(x - 35., y - 20., groups as f32 * 60. + 10., 40.));
            for (k, &n) in count.iter().enumerate() {
                if n == 0 {
                    continue;
                }
                sprite(&self.a.art.foes[k], x - 12., y - 3., 34., 34., WHITE);
                self.label(
                    &n.to_string(),
                    x + 14.,
                    y + 7.,
                    25.,
                    if k == 3 { GOLD } else { BONE },
                );
                x += 60.;
            }
            if ready {
                self.button(
                    Rect::new(1008., 808., 248., 55.),
                    "Welle starten",
                    Action::Start,
                    true,
                );
            } else {
                self.label(&format!("{remaining} Gegner"), 1130., 853., 32., BONE);
            }
        }
    }

    fn belt(&mut self, app: &App, b: &Book) {
        sprite(&self.a.art.timber, 640., 828., 530., 100., WHITE);
        let mut tip = None;
        for i in 0..4 {
            let x = 640. + (i as f32 - 1.5) * 122.;
            let over = self.hit(Rect::new(x - 60., 766., 120., 108.), Action::Pick(i));
            let active = app.selected == Some(i);
            let cost = b.weapons[i].cost;
            let rich = cost <= app.game.gold;
            if i > 0 {
                rect(x - 62., 790., 3., 79., BG);
                rect(x - 59., 790., 2., 79., 0x614051);
            }
            if over {
                tip = Some((i, x));
            }
            let y = if active {
                790.
            } else if over {
                795.
            } else {
                807.
            };
            if active || over {
                for j in 0..20 {
                    let v = j as f32;
                    let half = 57. - v * 0.8;
                    draw_rectangle(
                        x - half,
                        841. - v * 4.,
                        2. * half,
                        4.,
                        fade(ACCENTS[i], 0.40 * (1. - v / 20.)),
                    );
                }
                rect(x - 57., 841., 114., 4., ACCENTS[i]);
                for dx in [-55., 55.] {
                    gem(x + dx, 843., 5., GOLD);
                }
            }
            draw_ellipse(x, 837., 40., 7., 0., fade(0x0d0a19, 0.65));
            let paint = if rich || over { WHITE } else { rgb(0x968193) };
            sprite(&self.a.art.towers[i], x, y, 80., 89., paint);
            self.key(&(i + 1).to_string(), x - 43., 808., 24.);
            coin(x - 21., 859.);
            self.label(
                &cost.to_string(),
                x + 11.,
                868.,
                28.,
                if rich { GOLD } else { RED },
            );
            if active {
                let top = y - 52. + (app.clock * 4.).sin() * 2.;
                for k in 0..5 {
                    rect(
                        x - 9. + k as f32 * 2.,
                        top + k as f32 * 2.,
                        18. - k as f32 * 4.,
                        2.,
                        GOLD,
                    );
                }
            }
        }
        if let Some((i, x)) = tip {
            let w = &b.weapons[i];
            plaque(Rect::new(x - 175., 606., 350., 116.));
            self.label(NAMES[i], x, 645., 35., ACCENTS[i]);
            self.label(DESC[i], x, 675., 25., BONE);
            self.label(&stats(w.damage, w.range_tiles), x, 702., 22., DIM);
        }
    }
    fn upgrades(&mut self, app: &App, b: &Book, i: usize) {
        let tower = &app.game.towers[i];
        let w = &b.weapons[tower.kind];
        let primary = ACCENTS[tower.kind];
        plaque(Rect::new(237., 769., 755., 103.));
        sprite(
            self.a.art.tower(tower.kind, tower.rank),
            278.,
            811.,
            80.,
            90.,
            WHITE,
        );
        for j in 0..tower.rank {
            gem(
                278. + (j as f32 - (tower.rank - 1) as f32 / 2.) * 13.,
                855.,
                5.,
                GOLD,
            );
        }
        self.label(NAMES[tower.kind], 398., 806., 32., primary);
        self.label(
            &format!("{} Schaden", decimal(tower.damage(w))),
            398.,
            832.,
            23.,
            BONE,
        );
        self.label(
            &format!("{} Felder", decimal(tower.range(w))),
            398.,
            855.,
            23.,
            DIM,
        );
        let aim = match tower.aim {
            Aim::First => "Vorderster",
            Aim::Closest => "Nächster",
            Aim::Strongest => "Stärkster",
        };
        self.label("Ziel", 562., 803., 24., DIM);
        self.button(Rect::new(484., 811., 156., 46.), aim, Action::Aim, false);
        if let Some(cost) = tower.upgrade_cost(w) {
            self.label("Ausbau  [U]", 715., 803., 24., DIM);
            self.button(
                Rect::new(650., 811., 130., 46.),
                &format!("{cost} Gold"),
                Action::Upgrade,
                app.game.gold >= cost,
            );
        } else {
            self.label("Max. Stufe", 715., 835., 26., GOLD);
        }
        self.label("Verkauf", 856., 803., 24., DIM);
        self.button(
            Rect::new(790., 811., 132., 46.),
            &format!("+{} Gold", tower.refund()),
            Action::Sell,
            false,
        );
        self.button(
            Rect::new(935., 795., 44., 48.),
            "×",
            Action::Deselect,
            false,
        );
    }

    fn spells(&mut self, app: &App) {
        let g = &app.game;
        let during = g.phase == Phase::Running;
        let used = during && g.flight_used;
        for (x, action, active, ready, key, col, icon) in [
            (
                72.,
                Action::Fire,
                app.casting,
                during && g.meteor_cooldown <= 0.,
                "Q",
                0xff8a36,
                &self.a.art.fireball,
            ),
            (
                176.,
                Action::Dragon,
                app.route.is_some(),
                during && !used,
                "E",
                0x6aeafa,
                &self.a.art.dragon.crest,
            ),
        ] {
            let hot = self.hit(Rect::new(x - 48., 768., 96., 101.), action);
            let y = if active || hot { 808. } else { 816. };
            medallion(
                x,
                y,
                if active || hot {
                    GOLD
                } else if ready {
                    col
                } else {
                    0x806064
                },
                if ready { 0x322338 } else { 0x211c30 },
            );
            let tint = if ready || hot {
                WHITE
            } else if during {
                rgb(0x625472)
            } else {
                rgb(0xb9a99f)
            };
            sprite(icon, x, y, 76., 76., tint);
            self.key(key, x - 33., y + 30., 26.);
            if matches!(action, Action::Fire) && g.meteor_cooldown > 0. {
                self.label(
                    &format!("{}", g.meteor_cooldown.ceil()),
                    x,
                    y + 12.,
                    42.,
                    BONE,
                );
                let n = ((1. - g.meteor_cooldown / METEOR_COOLDOWN) * 48.) as usize;
                for i in 0..n {
                    let p = Vec2::from_angle(
                        std::f32::consts::TAU * i as f32 / 48. - std::f32::consts::FRAC_PI_2,
                    ) * 42.;
                    rect(x + p.x - 2., y + p.y - 2., 5., 5., col);
                }
            }
            if matches!(action, Action::Dragon) && used {
                self.label("0/1", x, y + 16., 30., BONE);
            }
            if hot {
                let fire = matches!(action, Action::Fire);
                plaque(Rect::new(21., 663., 336., 84.));
                self.label(
                    if fire { "Meteor" } else { "Eisdrache" },
                    189.,
                    698.,
                    33.,
                    col,
                );
                self.label(
                    if fire {
                        "Mitte trifft stärker  ·  22 s Ladezeit"
                    } else if used {
                        "Ab der nächsten Welle bereit"
                    } else {
                        "Flugbahn ziehen  ·  1× pro Welle"
                    },
                    189.,
                    729.,
                    23.,
                    BONE,
                );
            }
        }
        if let Some(route) = &app.route {
            plaque(Rect::new(232., 786., 140., 76.));
            self.label(
                if route.started() {
                    "Loslassen"
                } else {
                    "Flugbahn"
                },
                302.,
                811.,
                25.,
                0xc3ffff,
            );
            self.label(
                if route.started() {
                    "zum Starten"
                } else {
                    "ziehen"
                },
                302.,
                835.,
                23.,
                BONE,
            );
            rect(245., 844., 114., 6., BG);
            rect(
                246.,
                845.,
                112. * (1. - route.length() / flight::REACH),
                4.,
                0x79f8ff,
            );
        } else if app.casting {
            self.hint("Ziel wählen", 301., 824.);
        }
    }
}

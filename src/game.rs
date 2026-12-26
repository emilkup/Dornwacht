//! Fixed-step simulation. Coordinates and distances are in tiles, time in seconds.
pub mod flight;
use flight::{Flight, Route};
use macroquad::math::{Vec2, vec2};
use serde::Deserialize;
use std::collections::VecDeque;

pub const COLS: i32 = 14;
pub const ROWS: i32 = 9;
pub const DT: f32 = 1.0 / 60.0;
pub const METEOR_COOLDOWN: f32 = 22.;
pub const METEOR_RADIUS: f32 = 1.9;
pub type Tile = (i32, i32);
pub fn center((x, y): Tile) -> Vec2 {
    vec2(x as f32 + 0.5, y as f32 + 0.5)
}

#[derive(Clone, Copy, PartialEq, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Aim {
    First,
    Strongest,
    Closest,
}
impl Aim {
    pub fn next(self) -> Self {
        match self {
            Self::First => Self::Strongest,
            Self::Strongest => Self::Closest,
            Self::Closest => Self::First,
        }
    }
}

#[derive(Deserialize)]
pub struct Weapon {
    pub id: String,
    pub cost: u32,
    pub range_tiles: f32,
    pub damage: f32,
    pub fire_rate: f32,
    projectile_speed: f32,
    splash_radius: f32,
    slow_factor: f32,
    slow_duration: f32,
    pub targeting: Aim,
}
#[derive(Deserialize)]
pub struct Species {
    id: String,
    max_hp: f32,
    speed_tiles_per_sec: f32,
    reward: u32,
    life_cost: u32,
}
// Campaign groups use [enemy_id, count, interval_in_seconds].
#[derive(Deserialize)]
struct Group {
    enemy_id: String,
    count: usize,
    interval: f32,
}
#[derive(Deserialize)]
struct Wave {
    health: f32,
    groups: Vec<Group>,
}
#[derive(Deserialize)]
struct Map {
    name: String,
    starting_gold: u32,
    starting_lives: u32,
    waypoints: Vec<Tile>,
    waves: Vec<Wave>,
}
#[derive(Deserialize)]
struct Campaign {
    weapons: Vec<Weapon>,
    species: Vec<Species>,
    maps: Vec<Map>,
}

#[derive(Clone, Copy)]
pub struct Spawn {
    pub kind: usize,
    time: f32,
}
pub struct Level {
    pub name: String,
    pub gold: u32,
    pub lives: u32,
    pub path: Vec<Tile>,
    pub waves: Vec<Vec<Spawn>>,
    health: Vec<f32>,
}
impl Level {
    fn new(map: Map, species: &[Species]) -> Self {
        let mut path = vec![map.waypoints[0]];
        for dest in &map.waypoints[1..] {
            let (mut x, mut y) = *path.last().unwrap();
            assert!((x == dest.0) ^ (y == dest.1));
            while (x, y) != *dest {
                x += (dest.0 - x).signum();
                y += (dest.1 - y).signum();
                assert!((0..COLS).contains(&x) && (0..ROWS).contains(&y));
                path.push((x, y));
            }
        }
        let mut waves = Vec::new();
        let mut health = Vec::new();
        for wave in map.waves {
            let mut queue = Vec::new();
            let mut time = 0.0;
            for g in wave.groups {
                let kind = species
                    .iter()
                    .position(|s| s.id == g.enemy_id)
                    .expect("unknown enemy");
                for _ in 0..g.count {
                    queue.push(Spawn { kind, time });
                    time += g.interval;
                }
            }
            assert!(!queue.is_empty() && wave.health > 0.);
            waves.push(queue);
            health.push(wave.health);
        }
        Self {
            name: map.name,
            gold: map.starting_gold,
            lives: map.starting_lives,
            path,
            waves,
            health,
        }
    }
    /// Small quadratic bends keep travel time and wave spacing intact.
    /// The tangent drives sprite orientation and matches the actual hitbox path.
    pub fn travel(&self, distance: f32) -> (Vec2, Vec2) {
        const R: f32 = 0.36;
        let i = (distance as usize).min(self.path.len() - 2);
        let a = center(self.path[i]);
        let b = center(self.path[i + 1]);
        let near = distance.round() as usize;
        let offset = distance - near as f32;
        if offset.abs() < R && near > 0 && near + 1 < self.path.len() {
            let at = center(self.path[near]);
            let entry = at - center(self.path[near - 1]);
            let exit = center(self.path[near + 1]) - at;
            let u = (offset + R) / (2. * R);
            let p = at - entry * (R * (1. - u).powi(2)) + exit * (R * u * u);
            return (p, entry.lerp(exit, u).normalize());
        }
        (a.lerp(b, distance - i as f32), b - a)
    }
    pub fn buildable(&self, tile: Tile) -> bool {
        (0..COLS).contains(&tile.0) && (0..ROWS).contains(&tile.1) && !self.path.contains(&tile)
    }
}

pub struct Book {
    pub levels: Vec<Level>,
    pub weapons: Vec<Weapon>,
    pub species: Vec<Species>,
}
impl Book {
    pub fn load() -> Self {
        let Campaign {
            mut weapons,
            mut species,
            maps,
        } = serde_json::from_str(include_str!("../config/campaign.json")).unwrap();
        // Keep sprite indices independent of the order in the JSON files.
        let tower_ids = ["arrow", "cannon", "frost", "storm"];
        let enemy_ids = ["scout", "runner", "tank", "golem"];
        weapons.sort_by_key(|t| tower_ids.iter().position(|&id| t.id == id).unwrap());
        species.sort_by_key(|s| enemy_ids.iter().position(|&id| s.id == id).unwrap());
        let levels = maps.into_iter().map(|m| Level::new(m, &species)).collect();
        Self {
            levels,
            weapons,
            species,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Ready,
    Running,
    Victory,
    Defeat,
}
pub struct Tower {
    pub tile: Tile,
    pub kind: usize,
    pub rank: u32,
    pub aim: Aim,
    pub spent: u32,
    pub cooldown: f32,
}
impl Tower {
    pub fn range(&self, w: &Weapon) -> f32 {
        w.range_tiles + 0.32 * (self.rank - 1) as f32
    }
    pub fn damage(&self, w: &Weapon) -> f32 {
        (w.damage * [1., 1.8, 3.15][self.rank as usize - 1]).round()
    }
    pub fn rate(&self, w: &Weapon) -> f32 {
        w.fire_rate * (1. + 0.15 * (self.rank - 1) as f32)
    }
    pub fn upgrade_cost(&self, w: &Weapon) -> Option<u32> {
        (self.rank < 3).then_some(w.cost * self.rank)
    }
    pub fn refund(&self) -> u32 {
        self.spent * 3 / 4
    }
}
pub struct Enemy {
    id: u32,
    pub kind: usize,
    pub pos: Vec2,
    pub distance: f32,
    pub previous_distance: f32,
    pub hp: f32,
    pub max_hp: f32,
    slow: f32,
    pub slow_time: f32,
    pub flash: f32,
    pub frozen: f32,
    iced: bool,
}
impl Enemy {
    pub fn gait(&self, distance: f32) -> f32 {
        // Offset individuals so close groups do not march in lockstep.
        (distance / [0.60, 1.12, 0.66, 0.80][self.kind] + (self.id % 17) as f32 * 0.382).fract()
    }
}
pub struct Shot {
    pub kind: usize,
    pub pos: Vec2,
    pub dest: Vec2,
    target: u32,
    damage: f32,
}
pub enum Effect {
    Hit(Vec2, usize),
    Kill(Vec2, u32),
    Leak(Vec2, u32),
    Bolt(Vec2, Vec2),
}

pub struct Game {
    pub level: usize,
    pub gold: u32,
    pub lives: u32,
    pub phase: Phase,
    pub wave: usize,
    pub kills: u32,
    pub towers: Vec<Tower>,
    pub enemies: Vec<Enemy>,
    pub shots: Vec<Shot>,
    pub meteor_cooldown: f32,
    pub flight: Option<Flight>,
    pub flight_used: bool,
    pub effects: Vec<Effect>,
    pub queue: VecDeque<Spawn>,
    time: f32,
    next_id: u32,
}
impl Game {
    pub fn new(book: &Book, level: usize) -> Self {
        let map = &book.levels[level];
        Self {
            level,
            gold: map.gold,
            lives: map.lives,
            phase: Phase::Ready,
            wave: 0,
            kills: 0,
            meteor_cooldown: 0.,
            flight: None,
            flight_used: false,
            towers: vec![],
            enemies: vec![],
            shots: vec![],
            effects: vec![],
            queue: VecDeque::new(),
            time: 0.,
            next_id: 0,
        }
    }
    pub fn finished(&self) -> bool {
        matches!(self.phase, Phase::Victory | Phase::Defeat)
    }
    pub fn tower_at(&self, tile: Tile) -> Option<usize> {
        self.towers.iter().position(|t| t.tile == tile)
    }
    pub fn build(&mut self, book: &Book, tile: Tile, kind: usize) -> bool {
        let w = &book.weapons[kind];
        if self.finished()
            || self.gold < w.cost
            || !book.levels[self.level].buildable(tile)
            || self.tower_at(tile).is_some()
        {
            return false;
        }
        self.towers.push(Tower {
            tile,
            kind,
            rank: 1,
            aim: w.targeting,
            spent: w.cost,
            cooldown: 0.,
        });
        self.gold -= w.cost;
        true
    }
    pub fn upgrade(&mut self, book: &Book, i: usize) -> bool {
        if self.finished() {
            return false;
        }
        let Some(t) = self.towers.get_mut(i) else {
            return false;
        };
        let Some(cost) = t.upgrade_cost(&book.weapons[t.kind]) else {
            return false;
        };
        if self.gold < cost {
            return false;
        }
        self.gold -= cost;
        t.spent += cost;
        t.rank += 1;
        true
    }
    pub fn sell(&mut self, i: usize) {
        if !self.finished() && i < self.towers.len() {
            self.gold += self.towers.remove(i).refund();
        }
    }
    pub fn start(&mut self, book: &Book) {
        if self.phase != Phase::Ready {
            return;
        }
        self.queue = book.levels[self.level].waves[self.wave].clone().into();
        self.wave += 1;
        self.time = 0.;
        self.flight_used = false;
        self.phase = Phase::Running;
    }
    pub fn stars(&self, book: &Book) -> u8 {
        if self.phase != Phase::Victory {
            0
        } else if self.lives == book.levels[self.level].lives {
            3
        } else if self.lives * 2 >= book.levels[self.level].lives {
            2
        } else {
            1
        }
    }
    /// Damage scales with the wave so the same spell stays useful on every map.
    /// Empty casts are free. Only combat time recharges the spell.
    pub fn meteor(&mut self, book: &Book, target: Vec2) -> bool {
        if self.phase != Phase::Running
            || self.meteor_cooldown > 0.
            || !(0.0..COLS as f32).contains(&target.x)
            || !(0.0..ROWS as f32).contains(&target.y)
        {
            return false;
        }
        let damage = (110. * book.levels[self.level].health[self.wave - 1]).round();
        let mut struck = false;
        for i in 0..self.enemies.len() {
            let distance = self.enemies[i].pos.distance(target);
            if distance <= METEOR_RADIUS {
                let falloff = 1. - 0.85 * (distance / METEOR_RADIUS).powf(1.3);
                self.damage(book, i, damage * falloff);
                struck = true;
            }
        }
        if struck {
            self.enemies.retain(|e| e.hp > 0.);
            self.meteor_cooldown = METEOR_COOLDOWN;
        }
        struck
    }
    pub fn launch(&mut self, route: Route) -> bool {
        if self.phase != Phase::Running || self.flight_used || !route.valid() {
            return false;
        }
        self.flight = Some(Flight::new(route));
        self.flight_used = true;
        true
    }
    pub fn tick(&mut self, book: &Book) {
        if self.phase != Phase::Running {
            return;
        }
        let level = &book.levels[self.level];
        self.time += DT;
        self.meteor_cooldown = (self.meteor_cooldown - DT).max(0.);
        while self.queue.front().is_some_and(|s| s.time <= self.time) {
            let k = self.queue.pop_front().unwrap().kind;
            let hp = (book.species[k].max_hp * level.health[self.wave - 1]).round();
            self.next_id += 1;
            self.enemies.push(Enemy {
                id: self.next_id,
                kind: k,
                pos: center(level.path[0]),
                distance: 0.,
                previous_distance: 0.,
                hp,
                max_hp: hp,
                slow: 1.,
                slow_time: 0.,
                flash: 0.,
                frozen: 0.,
                iced: false,
            });
        }
        if let Some(dragon) = &mut self.flight
            && !dragon.advance()
        {
            self.flight = None;
        }
        let blast = self.flight.as_ref().and_then(Flight::blast);
        for e in &mut self.enemies {
            e.flash = (e.flash - DT).max(0.);
            e.slow_time = (e.slow_time - DT).max(0.);
            if e.slow_time == 0. {
                e.slow = 1.;
            }
            let s = &book.species[e.kind];
            e.previous_distance = e.distance;
            e.frozen = (e.frozen - DT).max(0.);
            // A looping route cannot lock the same enemy repeatedly.
            if !e.iced && blast.is_some_and(|p| e.pos.distance(p) <= flight::RADIUS) {
                e.iced = true;
                e.frozen = if e.kind == 3 { 0.8 } else { 2. };
            }
            if e.frozen > 0. {
                continue;
            }
            e.distance += s.speed_tiles_per_sec * e.slow * DT;
            if e.distance >= (level.path.len() - 1) as f32 {
                self.lives = self.lives.saturating_sub(s.life_cost);
                self.effects.push(Effect::Leak(
                    center(*level.path.last().unwrap()),
                    s.life_cost,
                ));
                e.hp = 0.;
                if self.lives == 0 {
                    self.phase = Phase::Defeat;
                    return;
                }
            } else {
                e.pos = level.travel(e.distance).0;
            }
        }
        self.enemies.retain(|e| e.hp > 0.);
        for t in &mut self.towers {
            t.cooldown = (t.cooldown - DT).max(0.);
            if t.cooldown > 0. {
                continue;
            }
            let w = &book.weapons[t.kind];
            let pos = center(t.tile);
            let range = t.range(w);
            let target = self
                .enemies
                .iter()
                .filter(|e| pos.distance(e.pos) <= range)
                .max_by(|a, b| {
                    let score = |e: &Enemy| match t.aim {
                        Aim::First => e.distance,
                        Aim::Strongest => e.hp,
                        Aim::Closest => -pos.distance_squared(e.pos),
                    };
                    score(a)
                        .total_cmp(&score(b))
                        .then(a.distance.total_cmp(&b.distance))
                });
            if let Some(e) = target {
                self.shots.push(Shot {
                    kind: t.kind,
                    pos,
                    dest: e.pos,
                    target: e.id,
                    damage: t.damage(w),
                });
                t.cooldown = 1. / t.rate(w);
            }
        }
        let mut shots = std::mem::take(&mut self.shots);
        shots.retain_mut(|shot| {
            let w = &book.weapons[shot.kind];
            let target = self
                .enemies
                .iter()
                .position(|e| e.id == shot.target && e.hp > 0.);
            if let Some(i) = target {
                shot.dest = self.enemies[i].pos;
            }
            let step = w.projectile_speed * DT;
            let delta = shot.dest - shot.pos;
            if delta.length() > step {
                shot.pos += delta.normalize() * step;
                return true;
            }
            self.effects.push(Effect::Hit(shot.dest, shot.kind));
            if w.splash_radius > 0. {
                for i in 0..self.enemies.len() {
                    if self.enemies[i].pos.distance(shot.dest) <= w.splash_radius {
                        self.hit(book, i, shot.damage, w);
                    }
                }
            } else if let Some(i) = target {
                self.hit(book, i, shot.damage, w);
                if w.id == "storm" {
                    let mut struck = vec![i];
                    let mut from = shot.dest;
                    for factor in [0.72, 0.48] {
                        let next = self
                            .enemies
                            .iter()
                            .enumerate()
                            .filter(|(j, e)| {
                                e.hp > 0. && !struck.contains(j) && e.pos.distance(from) <= 1.8
                            })
                            .min_by(|(_, a), (_, b)| {
                                a.pos
                                    .distance_squared(from)
                                    .total_cmp(&b.pos.distance_squared(from))
                            })
                            .map(|(j, _)| j);
                        let Some(j) = next else { break };
                        self.effects.push(Effect::Bolt(from, self.enemies[j].pos));
                        self.hit(book, j, shot.damage * factor, w);
                        from = self.enemies[j].pos;
                        struck.push(j);
                    }
                }
            }
            false
        });
        self.shots = shots;
        self.enemies.retain(|e| e.hp > 0.);
        if self.queue.is_empty() && self.enemies.is_empty() {
            self.shots.clear();
            self.flight = None;
            self.phase = if self.wave == level.waves.len() {
                Phase::Victory
            } else {
                Phase::Ready
            };
        }
    }
    fn damage(&mut self, book: &Book, i: usize, damage: f32) {
        let e = &mut self.enemies[i];
        if e.hp <= 0. {
            return;
        }
        e.hp -= damage;
        e.flash = 0.1;
        if e.hp <= 0. {
            let reward = book.species[e.kind].reward;
            self.gold += reward;
            self.kills += 1;
            self.effects.push(Effect::Kill(e.pos, reward));
        }
    }
    fn hit(&mut self, book: &Book, i: usize, damage: f32, w: &Weapon) {
        self.damage(book, i, damage);
        let e = &mut self.enemies[i];
        if e.hp > 0. && w.slow_factor <= e.slow {
            e.slow = w.slow_factor;
            e.slow_time = e.slow_time.max(w.slow_duration);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    pub(super) fn clear_wave(g: &mut Game, b: &Book) {
        g.start(b);
        for _ in 0..6000 {
            g.tick(b);
            if g.phase != Phase::Running {
                return;
            }
        }
        panic!("wave stalled");
    }
    #[test]
    fn waldpass_and_build_rules() {
        let b = Book::load();
        let mut g = Game::new(&b, 0);
        assert_eq!((g.gold, g.lives, b.levels[0].path.len()), (156, 15, 26));
        assert!(!g.build(&b, (0, 2), 0));
        assert!(!g.build(&b, (-1, 1), 0));
        assert!(g.build(&b, (2, 1), 0));
        assert!(!g.build(&b, (2, 1), 1));
        assert!(!g.build(&b, (7, 2), 3));
        assert!(g.upgrade(&b, 0));
        assert!(!g.upgrade(&b, 0));
        g.sell(0);
        assert_eq!(g.gold, 130);
        assert!(g.towers.is_empty());
    }
    #[test]
    fn first_wave_and_defeat() {
        let b = Book::load();
        let mut g = Game::new(&b, 0);
        g.start(&b);
        g.start(&b);
        assert_eq!(g.queue.len(), 7);
        assert_eq!(g.wave, 1);
        g.lives = 2;
        clear_wave(&mut g, &b);
        assert_eq!(g.phase, Phase::Defeat);
        assert!(!g.build(&b, (2, 1), 0));
        let mut g = Game::new(&b, 0);
        for tile in [(2, 1), (3, 1), (3, 3)] {
            g.build(&b, tile, 0);
        }
        clear_wave(&mut g, &b);
        assert_eq!(
            (g.lives, g.gold, g.kills, g.phase),
            (15, 97, 7, Phase::Ready)
        );
        assert!(g.shots.is_empty());
    }
    #[test]
    fn frost_expires_and_chain_hits_three_different_enemies() {
        let b = Book::load();
        let mut g = Game::new(&b, 0);
        g.start(&b);
        for _ in 0..130 {
            g.tick(&b);
        }
        g.hit(&b, 0, 1., &b.weapons[2]);
        assert_eq!(g.enemies[0].slow, 0.5);
        for _ in 0..135 {
            g.tick(&b);
        }
        assert_eq!(g.enemies[0].slow, 1.);
        g.enemies.truncate(3);
        assert_eq!(g.enemies.len(), 3);
        let before: Vec<_> = g.enemies.iter().map(|e| (e.id, e.hp)).collect();
        let target = &g.enemies[1];
        g.shots.push(Shot {
            kind: 3,
            pos: target.pos,
            dest: target.pos,
            target: target.id,
            damage: 26.,
        });
        g.tick(&b);
        assert_eq!(g.enemies.len(), 3);
        for (enemy, (id, hp)) in g.enemies.iter().zip(before) {
            assert_eq!(enemy.id, id);
            assert!(enemy.hp < hp);
        }
        assert_eq!(
            g.effects
                .iter()
                .filter(|e| matches!(e, Effect::Bolt(..)))
                .count(),
            2
        );
    }
    #[test]
    fn meteor_only_hits_in_range_and_once_per_charge() {
        let b = Book::load();
        let mut g = Game::new(&b, 0);
        let spawn = center(b.levels[0].path[0]);
        assert!(!g.meteor(&b, spawn));
        g.start(&b);
        for _ in 0..130 {
            g.tick(&b);
        }
        assert_eq!(g.enemies.len(), 3);
        assert!(!g.meteor(&b, vec2(-0.2, spawn.y)));
        assert!(!g.meteor(&b, vec2(12., 7.)));
        assert_eq!(g.meteor_cooldown, 0.);
        assert!(g.meteor(&b, spawn + vec2(0.9, 0.)));
        assert_eq!(g.enemies.len(), 1);
        assert_eq!(g.gold, 182);
        assert_eq!(g.kills, 2);
        assert_eq!(g.meteor_cooldown, METEOR_COOLDOWN);
        assert!(!g.meteor(&b, g.enemies[0].pos));
        clear_wave(&mut g, &b);
        assert_eq!(g.phase, Phase::Ready);
        let remaining = g.meteor_cooldown;
        assert!(remaining > 0.);
        for _ in 0..600 {
            g.tick(&b);
        }
        assert_eq!(g.meteor_cooldown, remaining);
        g.start(&b);
        for _ in 0..(remaining / DT).ceil() as usize + 1 {
            g.tick(&b);
        }
        assert_eq!(g.meteor_cooldown, 0.);
        assert!(g.meteor(&b, g.enemies[0].pos));
    }

    #[test]
    fn meteor_scorches_the_edge_but_only_kills_near_the_center() {
        let b = Book::load();
        let mut g = Game::new(&b, 0);
        g.start(&b);
        for _ in 0..130 {
            g.tick(&b);
        }
        let spawn = center(b.levels[0].path[0]);
        assert!(g.meteor(&b, spawn));
        assert_eq!(g.kills, 1);
        assert!(g.enemies[1].hp > 0. && g.enemies[1].hp < g.enemies[1].max_hp);
        assert_eq!(g.enemies[0].hp, g.enemies[0].max_hp);
    }
    #[test]
    fn curved_road_is_continuous_on_every_map() {
        for map in Book::load().levels {
            let mut last = center(map.path[0]);
            for i in 0..=(map.path.len() - 1) * 100 {
                let (p, tangent) = map.travel(i as f32 / 100.);
                assert!(last.distance(p) <= 0.0101);
                assert!((tangent.length() - 1.).abs() < 0.0001);
                last = p;
            }
            assert_eq!(last, center(*map.path.last().unwrap()));
        }
    }

    #[test]
    fn meteor_scales_with_enemy_health_but_does_not_instantly_kill_bosses() {
        let b = Book::load();
        let mut g = Game::new(&b, 5);
        g.wave = 3;
        g.start(&b);
        g.tick(&b);
        let boss = &g.enemies[0];
        assert_eq!(boss.kind, 3);
        let max_hp = boss.max_hp;
        assert!(g.meteor(&b, boss.pos));
        assert!((g.enemies[0].hp / max_hp - 0.77).abs() < 0.01);
        assert_eq!(g.kills, 0);
    }

    #[test]
    fn campaign_is_winnable() {
        let b = Book::load();
        assert_eq!(b.levels.len(), 6);
        for (i, map) in b.levels.iter().enumerate() {
            let mut tiles: Vec<_> = (0..COLS)
                .flat_map(|x| (0..ROWS).map(move |y| (x, y)))
                .filter(|t| map.buildable(*t))
                .collect();
            tiles.sort_by_cached_key(|&t| {
                std::cmp::Reverse(
                    map.path
                        .iter()
                        .filter(|&&p| center(p).distance(center(t)) < b.weapons[0].range_tiles)
                        .count(),
                )
            });
            // Upgrade at the bends. All maps should be clearable without spells.
            // Filling every available spot with basic arrows should fail late on.
            for mixed in [true, false] {
                let mut g = Game::new(&b, i);
                for _ in 0..map.waves.len() {
                    if mixed {
                        for j in 0..g.towers.len() {
                            g.upgrade(&b, j);
                        }
                    }
                    for &tile in &tiles {
                        let kind = if mixed { g.towers.len() % 4 } else { 0 };
                        g.build(&b, tile, kind);
                    }
                    clear_wave(&mut g, &b);
                    if g.finished() {
                        break;
                    }
                }
                if mixed {
                    assert_eq!(g.phase, Phase::Victory, "{}", map.name);
                    assert_eq!(g.stars(&b), 3, "{}", map.name);
                } else if i >= 3 {
                    assert_eq!(g.phase, Phase::Defeat, "{}", map.name);
                }
            }
        }
    }
}

#[cfg(test)]
mod balance;

#[test]
fn embedded_campaign_matches_sprite_slots_and_spawn_rules() {
    let book = Book::load();
    // Rendering, tower hotkeys and several combat effects index these tables.
    let weapons: Vec<_> = book.weapons.iter().map(|w| w.id.as_str()).collect();
    let enemies: Vec<_> = book.species.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(weapons, ["arrow", "cannon", "frost", "storm"]);
    assert_eq!(enemies, ["scout", "runner", "tank", "golem"]);
    for enemy in &book.species {
        assert!(enemy.max_hp > 0. && enemy.speed_tiles_per_sec > 0.);
        assert!(enemy.life_cost > 0);
    }
    for level in &book.levels {
        assert!(level.gold >= book.weapons[0].cost && level.lives > 0);
        assert!(level.path.len() >= 2 && !level.waves.is_empty());
        for &(x, y) in &level.path {
            assert!((0..COLS).contains(&x) && (0..ROWS).contains(&y));
        }
        for wave in &level.waves {
            assert_eq!(wave[0].time, 0.);
            assert!(wave.iter().all(|spawn| spawn.time.is_finite()));
            assert!(wave.windows(2).all(|pair| pair[0].time <= pair[1].time));
        }
    }
}

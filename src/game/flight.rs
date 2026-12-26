//! Measured in tiles so dragging slowly, fast or across a single frame
//! produces the same speed, range and freeze duration.
use super::{COLS, DT, ROWS};
use macroquad::math::{Vec2, vec2};

pub const REACH: f32 = 8.5;
pub const RADIUS: f32 = 1.05;
const SPEED: f32 = 4.6;

#[derive(Default)]
pub struct Route {
    points: Vec<(f32, Vec2)>,
}
impl Route {
    pub fn length(&self) -> f32 {
        self.points.last().map_or(0., |p| p.0)
    }
    pub fn started(&self) -> bool {
        !self.points.is_empty()
    }
    pub fn valid(&self) -> bool {
        self.length() >= 0.5
    }
    pub fn push(&mut self, p: Vec2) {
        let p = p.clamp(Vec2::ZERO, vec2(COLS as f32, ROWS as f32));
        let Some(&(length, last)) = self.points.last() else {
            self.points.push((0., p));
            return;
        };
        let delta = p - last;
        let d = delta.length();
        if d < 0.09 || length >= REACH {
            return;
        }
        let next = (length + d).min(REACH);
        self.points
            .push((next, last + delta * ((next - length) / d)));
    }
    /// Extrapolate past the ends for the dragon's approach and departure.
    pub fn at(&self, distance: f32) -> Vec2 {
        match self.points.as_slice() {
            [] => Vec2::ZERO,
            [(_, point)] => *point,
            ps => {
                let i = ps
                    .partition_point(|p| p.0 < distance)
                    .clamp(1, ps.len() - 1);
                let (s, a) = ps[i - 1];
                let (t, b) = ps[i];
                a.lerp(b, (distance - s) / (t - s))
            }
        }
    }
}

pub struct Flight {
    pub route: Route,
    pub distance: f32,
}
impl Flight {
    pub fn new(route: Route) -> Self {
        Self {
            route,
            distance: -0.9,
        }
    }
    pub fn advance(&mut self) -> bool {
        self.distance += DT * SPEED;
        self.distance < self.route.length() + 1.8
    }
    pub fn blast(&self) -> Option<Vec2> {
        (0.0..self.route.length() + 0.12)
            .contains(&self.distance)
            .then(|| self.route.at(self.distance.min(self.route.length())))
    }
    pub fn visual_distance(&self, fraction: f32) -> f32 {
        self.distance - DT * SPEED * (1. - fraction)
    }
}

#[test]
fn route_is_bounded_even_for_large_pointer_jumps() {
    let mut r = Route::default();
    r.push(vec2(-1., 1.));
    r.push(vec2(0., 1.02));
    assert!(!r.valid());
    r.push(vec2(2., 1.));
    r.push(vec2(2., 20.));
    r.push(vec2(5., 3.));
    assert_eq!(r.length(), REACH);
    assert_eq!(r.at(1.), vec2(1., 1.));
    assert_eq!(r.at(3.), vec2(2., 2.));
    assert_eq!(r.at(REACH), vec2(2., 7.5));
}

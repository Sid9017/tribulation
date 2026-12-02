use std::f32::consts::TAU;

pub const STEP: f32 = 1.0 / 60.0;
pub const CAMERA_AZIMUTH: f32 = 0.53;
pub const SPAWN: Point = Point::new(3.0, 0.5);
pub const COURT: Rect = Rect::new(-12.0, -11.0, 12.0, 11.0);
const PLAYER_RADIUS: f32 = 0.27;
const SPEED: f32 = 4.3;

#[derive(Clone, Copy, Debug, Default)]
pub struct Point {
    pub x: f32,
    pub z: f32,
}

impl Point {
    pub const fn new(x: f32, z: f32) -> Self {
        Self { x, z }
    }

    pub fn length(self) -> f32 {
        self.x.hypot(self.z)
    }

    pub fn mix(self, other: Self, t: f32) -> Self {
        Self::new(
            self.x + (other.x - self.x) * t,
            self.z + (other.z - self.z) * t,
        )
    }
}

#[derive(Clone, Copy)]
pub struct Rect {
    pub left: f32,
    pub back: f32,
    pub right: f32,
    pub front: f32,
}

impl Rect {
    pub const fn new(left: f32, back: f32, right: f32, front: f32) -> Self {
        Self {
            left,
            back,
            right,
            front,
        }
    }

    fn overlaps(self, p: Point, radius: f32) -> bool {
        let x = p.x - p.x.clamp(self.left, self.right);
        let z = p.z - p.z.clamp(self.back, self.front);
        x * x + z * z < radius * radius
    }
}

// Scene uses these same footprints for building walls, the altar, and lantern plinths.
pub const GALLERY: Rect = Rect::new(3.9, -10.7, 11.6, -6.7);
pub const ALTAR: Rect = Rect::new(-2.7, -4.5, -0.2, -2.9);
pub const BELL: Rect = Rect::new(-10.7, 1.8, -8.9, 4.0);
pub const PARTITION: Rect = Rect::new(-6.2, -0.2, -4.0, 0.3);
pub const LANTERNS: [Point; 5] = [
    Point::new(3.8, -5.8),
    Point::new(10.1, -5.8),
    Point::new(-3.6, -4.0),
    Point::new(-8.5, 3.2),
    Point::new(-7.4, -9.45),
];

pub fn walkable(p: Point) -> bool {
    let r = PLAYER_RADIUS;
    p.x >= COURT.left + r
        && p.x <= COURT.right - r
        && p.z >= COURT.back + r
        && p.z <= COURT.front - r
        && ![GALLERY, ALTAR, BELL, PARTITION]
            .iter()
            .any(|rect| rect.overlaps(p, r))
        && !LANTERNS
            .iter()
            .any(|lamp| (p.x - lamp.x).hypot(p.z - lamp.z) < r + 0.24)
}

pub fn screen_to_world(stick: Point) -> Point {
    let (sin, cos) = CAMERA_AZIMUTH.sin_cos();
    Point::new(
        stick.x * cos + stick.z * sin,
        -stick.x * sin + stick.z * cos,
    )
}

pub struct Player {
    pub pos: Point,
    pub facing: f32,
    pub gait: f32,
    pub stride: f32,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            pos: SPAWN,
            facing: -2.1,
            gait: 0.0,
            stride: 0.0,
        }
    }
}

impl Player {
    pub fn step(&mut self, stick: Point) {
        let dir = screen_to_world(stick);
        let old = self.pos;
        let next_x = Point::new(old.x + dir.x * SPEED * STEP, old.z);
        if walkable(next_x) {
            self.pos = next_x;
        }
        let next_z = Point::new(self.pos.x, old.z + dir.z * SPEED * STEP);
        if walkable(next_z) {
            self.pos = next_z;
        }
        if dir.length() > 0.01 {
            let target = dir.x.atan2(dir.z);
            let turn = (target - self.facing + TAU * 0.5).rem_euclid(TAU) - TAU * 0.5;
            self.facing += turn.clamp(-0.27, 0.27);
        }
        let distance = Point::new(self.pos.x - old.x, self.pos.z - old.z).length();
        self.gait = (self.gait + distance * 4.7).rem_euclid(TAU);
        self.stride += ((distance / (SPEED * STEP)).min(1.0) - self.stride) * 0.23;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_is_screen_relative() {
        let right = screen_to_world(Point::new(1.0, 0.0));
        let down = screen_to_world(Point::new(0.0, 1.0));
        assert!(right.x > 0.0 && right.z < 0.0 && down.x > 0.0 && down.z > 0.0);
        assert!((right.length() - 1.0).abs() < 0.001);
        assert!((right.x * down.x + right.z * down.z).abs() < 0.001);
    }

    #[test]
    fn entry_can_reach_north_court_but_not_cross_the_altar_or_boundary() {
        let mut p = Player::default();
        assert!(walkable(p.pos));
        let dir = Point::new(CAMERA_AZIMUTH.sin(), -CAMERA_AZIMUTH.cos());
        for _ in 0..500 {
            p.step(dir);
        }
        assert!((p.pos.z - COURT.back - PLAYER_RADIUS).abs() < 0.08);
        p.pos = Point::new(-1.2, -1.0);
        for _ in 0..120 {
            p.step(dir);
        }
        assert!((p.pos.z - ALTAR.front - PLAYER_RADIUS).abs() < 0.08);
    }
}

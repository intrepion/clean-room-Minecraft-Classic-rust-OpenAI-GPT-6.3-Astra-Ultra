use super::ray::{HALF_PI, PI, UNIT, fixed, float, sin};
use super::*;

/// Axes and held buttons apply for one tick. Look angles are relative
/// radians. Send toggles and edit commands only on their activating edge.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    pub forward: f32,
    pub right: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub jump: bool,
    pub descend: bool,
    pub sprint: bool,
    pub fly: bool,
    pub remove: bool,
    pub place: bool,
    pub pick: bool,
    pub undo: bool,
    pub redo: bool,
    pub respawn: bool,
    pub select: u8,
}

const RADIUS: i32 = 1229;
const HEIGHT: i32 = 7373;

pub(super) fn bounds([x, y, z]: [i32; 3]) -> [[i32; 3]; 2] {
    [
        [x - RADIUS, y, z - RADIUS].map(|n| n.div_euclid(UNIT)),
        [x + RADIUS - 1, y + HEIGHT - 1, z + RADIUS - 1].map(|n| n.div_euclid(UNIT)),
    ]
}

impl Game {
    pub fn tick(&mut self, input: Input) {
        self.last = None;
        self.ticks = self.ticks.wrapping_add(1);
        if input.respawn {
            self.respawn();
            return;
        }
        let yaw = (fixed(self.player.yaw) + fixed(input.yaw) + PI).rem_euclid(2 * PI) - PI;
        self.player.yaw = float(yaw);
        self.player.pitch = float(
            (fixed(self.player.pitch) + fixed(input.pitch)).clamp(-HALF_PI + 16, HALF_PI - 16),
        );
        if input.fly {
            self.player.flying = !self.player.flying;
            self.vertical = 0;
        }
        let mut feet = self.player.position.map(fixed);
        let [x, y, z] = feet.map(|n| n.div_euclid(UNIT));
        let wet = self.block(x, y, z) == WATER;
        let mut below = feet;
        below[1] -= 1;
        let grounded = self.collides(below);
        let speed = match (self.player.flying, input.sprint, wet) {
            (true, true, _) => 960,
            (true, false, _) => 560,
            (_, _, true) => 185,
            (_, true, _) => 505,
            _ => 350,
        };
        let forward = fixed(input.forward.clamp(-1.0, 1.0));
        let right = fixed(input.right.clamp(-1.0, 1.0));
        let length = (forward.pow(2) + right.pow(2)).isqrt().max(UNIT);
        let forward = forward * speed / length;
        let right = right * speed / length;
        let (s, c) = (sin(yaw), sin(yaw + HALF_PI));
        let dx = (s * forward + c * right) / UNIT;
        let dz = (-c * forward + s * right) / UNIT;
        self.vertical = if self.player.flying {
            speed * (i32::from(input.jump) - i32::from(input.descend))
        } else if wet {
            if input.jump { 230 } else { -80 }
        } else if grounded && input.jump {
            555
        } else {
            (self.vertical - 24).max(-1600)
        };
        self.advance(&mut feet, 0, dx);
        self.advance(&mut feet, 2, dz);
        if self.advance(&mut feet, 1, self.vertical) {
            self.vertical = 0;
        }
        if feet[1] < -UNIT {
            self.respawn();
            return;
        }
        self.player.position = feet.map(float);
        self.edit(input);
    }

    // Resolve one axis at a time so diagonal motion slides along faces. No
    // velocity step can cross an entire block; a single snap is sufficient.
    fn advance(&self, feet: &mut [i32; 3], axis: usize, delta: i32) -> bool {
        if delta == 0 {
            return false;
        }
        let mut pos = *feet;
        pos[axis] += delta;
        if axis != 1 {
            pos[axis] = pos[axis].clamp(RADIUS, SIZE * UNIT - RADIUS);
        } else {
            pos[axis] = pos[axis].min((SIZE + 8) * UNIT);
        }
        if !self.collides(pos) {
            *feet = pos;
            return false;
        }
        let [low, high] = bounds(pos);
        pos[axis] = if delta > 0 {
            high[axis] * UNIT - if axis == 1 { HEIGHT } else { RADIUS }
        } else {
            (low[axis] + 1) * UNIT + if axis == 1 { 0 } else { RADIUS }
        };
        if !self.collides(pos) {
            *feet = pos;
        }
        true
    }

    fn collides(&self, feet: [i32; 3]) -> bool {
        let [[left, bottom, back], [right, top, front]] = bounds(feet);
        for y in bottom..=top {
            for z in back..=front {
                for x in left..=right {
                    if !matches!(self.block(x, y, z), AIR | WATER | FLOWER) {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn respawn(&mut self) {
        let selected = self.player.selected;
        self.player = Player {
            selected,
            ..Player::default()
        };
        self.vertical = 0;
        // Building over or removing the starter platform must not trap a
        // player inside solid material or force an endless falling loop.
        let mut feet = self.player.position.map(fixed);
        while self.collides(feet) {
            feet[1] += UNIT;
        }
        self.player.position = feet.map(float);
        feet[1] -= 1;
        self.player.flying = !self.collides(feet);
    }
}

/// A ten-second route down the bridge, through a build / undo / redo,
/// then up for a wider view. Shared by the headless and graphics benchmarks.
pub fn replay_input(tick: u64) -> Input {
    let mut input = Input::default();
    match tick % 602 {
        0..245 => input.forward = 1.0,
        245..283 => input.right = 1.0,
        283..333 => {
            input.yaw = float(57);
            input.pitch = float(-28);
        }
        335 => input.place = true,
        355 => input.undo = true,
        375 => input.redo = true,
        395 => input.fly = true,
        396..435 => {
            input.jump = true;
            input.forward = -1.0;
        }
        435..515 => {
            input.forward = -1.0;
            input.pitch = float(13);
            input.yaw = float(-15);
        }
        515..600 => {
            input.right = 1.0;
            input.yaw = float(-28);
        }
        600 => input.undo = true,
        601 => input.respawn = true,
        _ => {}
    }
    input
}

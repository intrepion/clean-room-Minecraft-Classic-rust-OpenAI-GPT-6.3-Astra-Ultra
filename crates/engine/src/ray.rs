use super::*;

pub(super) const UNIT: i32 = 4096;
pub(super) const HALF_PI: i32 = 6434;
pub(super) const PI: i32 = 2 * HALF_PI;
const EYE: i32 = 6636;
const REACH: i32 = 6;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub cell: [i32; 3],
    pub normal: [i32; 3],
    pub block: u8,
    pub distance: f32,
}

pub(super) fn fixed(n: f32) -> i32 {
    // Bound untrusted front-end values before doing arithmetic.
    (n.clamp(-256.0, 256.0) * UNIT as f32).round() as i32
}

pub(super) fn float(n: i32) -> f32 {
    n as f32 / UNIT as f32
}

// Bhaskara's approximation in fixed-point radians. No dependency on host
// transcendental functions, including in picking and diagonal movement.
pub(super) fn sin(angle: i32) -> i32 {
    let x = (angle + PI).rem_euclid(PI * 2) - PI;
    let n = i64::from(x.abs()) * i64::from(PI - x.abs());
    let d = 5 * i64::from(PI).pow(2) - 4 * n;
    x.signum() * ((16 * n * i64::from(UNIT) + d / 2) / d) as i32
}

impl Game {
    fn fixed_eye(&self) -> [i32; 3] {
        let [x, y, z] = self.player.position.map(fixed);
        [x, y + EYE, z]
    }

    fn fixed_direction(&self) -> [i32; 3] {
        let yaw = fixed(self.player.yaw);
        let pitch = fixed(self.player.pitch);
        let flat = sin(pitch + HALF_PI);
        [
            flat * sin(yaw) / UNIT,
            sin(pitch),
            -flat * sin(yaw + HALF_PI) / UNIT,
        ]
    }

    pub fn eye(&self) -> [f32; 3] {
        self.fixed_eye().map(float)
    }
    pub fn direction(&self) -> [f32; 3] {
        self.fixed_direction().map(float)
    }

    /// Voxel traversal. For each axis, the distance to the next grid plane is
    /// a fraction of a unit ray. Compare by cross multiplication to avoid drift.
    pub fn target(&self) -> Option<Hit> {
        let eye = self.fixed_eye();
        let ray = self.fixed_direction();
        let mut cell = eye.map(|n| n.div_euclid(UNIT));
        let mut boundary: [i32; 3] = std::array::from_fn(|i| {
            let edge = cell[i] + i32::from(ray[i] > 0);
            (edge * UNIT - eye[i]).abs()
        });
        loop {
            let axis = (0..3)
                .filter(|&i| ray[i] != 0)
                .min_by(|&a, &b| (boundary[a] * ray[b].abs()).cmp(&(boundary[b] * ray[a].abs())))?;
            if boundary[axis] > REACH * ray[axis].abs() {
                return None;
            }
            cell[axis] += ray[axis].signum();
            let block = self.block(cell[0], cell[1], cell[2]);
            if block != AIR {
                let mut normal = [0; 3];
                normal[axis] = -ray[axis].signum();
                return Some(Hit {
                    cell,
                    normal,
                    block,
                    distance: boundary[axis] as f32 / ray[axis].abs() as f32,
                });
            }
            boundary[axis] += UNIT;
        }
    }
}

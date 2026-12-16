use crate::tiles::*;
use bytemuck::{Pod, Zeroable};
use glam::{IVec3, Vec3};
use windkiln_engine::*;

/// One world-space quad. The axes run along its width and height, with U × V pointing out.
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
#[repr(C)]
pub struct Face {
    pub center: [f32; 3],
    pub material: f32,
    pub u: [f32; 3],
    pub v: [f32; 3],
    pub light: [f32; 4],
}

const AXES: [(IVec3, IVec3); 6] = [
    (IVec3::X, IVec3::NEG_Z),
    (IVec3::X, IVec3::Z),
    (IVec3::X, IVec3::Y),
    (IVec3::NEG_X, IVec3::Y),
    (IVec3::NEG_Z, IVec3::Y),
    (IVec3::Z, IVec3::Y),
];

/// Extract visible faces from voxels in X, then Z, then Y order.
pub fn mesh_voxels([w, h, d]: [i32; 3], blocks: &[u8]) -> Vec<Face> {
    let at = |p: IVec3| {
        if p.cmpge(IVec3::ZERO).all() && p.cmplt(IVec3::new(w, h, d)).all() {
            blocks[(p.x + w * (p.z + d * p.y)) as usize]
        } else {
            0
        }
    };
    let mut faces = Vec::new();
    for (i, &id) in blocks.iter().enumerate() {
        if id == 0 {
            continue;
        }
        let i = i as i32;
        let p = IVec3::new(i % w, i / (w * d), (i / w) % d);
        if id == FLOWER {
            sprig(&mut faces, p.as_vec3() + Vec3::splat(0.5), id, 1.0);
            continue;
        }
        for (u, v) in AXES {
            let n = u.cross(v);
            let next = at(p + n);
            if solid(next) || next == id {
                continue;
            }
            let outside = p + n;
            let shadow = (1..=(h - outside.y).min(24)).any(|step| {
                let along = IVec3::new(-(2 * step + 2) / 3, step, step / 8);
                solid(at(outside + along))
            });
            let sunlight = match (n.y, n.x) {
                (1, _) => 1.06,
                (-1, _) => 0.59,
                (_, -1) => 0.98,
                (_, 1) => 0.72,
                _ => 0.86,
            } * if shadow { 0.78 } else { 1.0 };
            // Only three neighboring voxels can darken the shared corner.
            // If both sides close it off, the diagonal cannot contribute.
            let light = [(-u, -v), (u, -v), (-u, v), (u, v)].map(|(a, b)| {
                let sides = u8::from(solid(at(outside + a))) + u8::from(solid(at(outside + b)));
                let cover = if sides == 2 {
                    3
                } else {
                    sides + u8::from(solid(at(outside + a + b)))
                };
                sunlight * (1.0 - f32::from(cover) * 0.115)
            });
            faces.push(Face {
                center: (p.as_vec3() + Vec3::splat(0.5) + n.as_vec3() * 0.5).into(),
                material: f32::from(match (id, n.y) {
                    (GRASS, -1) => CLAY,
                    (GRASS, 0) => GRASS_EDGE,
                    (WOOD, 1 | -1) => END_GRAIN,
                    _ => id,
                }),
                u: u.as_vec3().into(),
                v: v.as_vec3().into(),
                light,
            });
        }
    }
    faces
}

fn solid(id: u8) -> bool {
    !matches!(id, AIR | GLASS | WATER | FLOWER)
}

fn sprig(faces: &mut Vec<Face>, center: Vec3, material: u8, light: f32) {
    for z in [-0.76, 0.76] {
        faces.push(Face {
            center: center.into(),
            u: [0.76, 0., z],
            v: [0., 1., 0.],
            material: f32::from(material),
            light: [light; 4],
        });
    }
}

impl Face {
    pub(crate) fn quad(center: Vec3, u: Vec3, v: Vec3, tile: u8, brightness: f32) -> Self {
        Self {
            center: center.into(),
            material: tile.into(),
            u: u.into(),
            v: v.into(),
            light: [brightness; 4],
        }
    }

    /// A solid, screen-space HUD rectangle in pixel coordinates.
    pub fn rect([x, y, width, height]: [f32; 4], color: [u8; 4]) -> Self {
        Self {
            center: [x + width * 0.5, y + height * 0.5, 0.],
            material: -1.,
            u: [width, 0., 0.],
            v: [0., height, 0.],
            light: color.map(|v| f32::from(v) / 255.),
        }
    }

    pub fn icon(rect: [f32; 4], block: u8) -> Self {
        let mut icon = Self::rect(rect, [255; 4]);
        icon.material = -1. - f32::from(block);
        icon
    }
}

pub(crate) fn scenery(game: &Game) -> (Vec<Face>, Vec<Vec3>) {
    let mut terrain = mesh_voxels([SIZE; 3], game.blocks());
    let mut decorations = Vec::new();
    let mut mills = Vec::new();
    for f in &mut terrain {
        let center = Vec3::from(f.center);
        let n = Vec3::from(f.u).cross(f.v.into());
        let [x, y, z] = (center - n * 0.5).floor().as_ivec3().to_array();
        let variation = hash((x + 271 * z + 71 * y) as u32);
        f.light = f
            .light
            .map(|b| b * (0.96 + (variation % 76) as f32 * 0.001));
        match f.material as u8 {
            GRASS if variation % 5 < 2 && game.block(x, y + 1, z) == AIR => {
                sprig(&mut decorations, center + Vec3::Y * 0.5, HERBS, f.light[0]);
            }
            FLOWER if variation.is_multiple_of(2) => f.material = DAISY.into(),
            LAMP if game.powered(x, y, z) => {
                f.material = LIT_LAMP.into();
                f.light = [1.15; 4];
            }
            COPPER if game.powered(x, y, z) => f.material = LIVE_WIRE.into(),
            TURBINE if n.z > 0.9 => mills.push(center),
            _ => {}
        }
    }
    terrain.extend(decorations);
    clouds(&mut terrain);
    (terrain, mills)
}

/// Layered banks of floating cumulus above and far below the playable islands.
fn clouds(faces: &mut Vec<Face>) {
    for i in 0..82 {
        let h = hash(i + 35);
        let theta = i as f32 * 2.4;
        let r = 70. + (h % 53) as f32;
        let y = if i % 2 == 0 {
            40. + (h % 18) as f32
        } else {
            -((h % 23) as f32)
        };
        let p = Vec3::new(32. + r * theta.cos(), y, 32. + r * theta.sin());
        let scale = 1.0 + (h % 8) as f32 * 0.14;
        for (offset, size) in [
            ([0., 0., 0.], [14., 1.2, 5.]),
            ([-2., 1.2, 0.], [7., 1.3, 4.]),
            ([2., 1., -0.2], [5., 1., 3.]),
            ([-2.8, 2.4, 0.], [3., 1.5, 2.]),
            ([9., -0.6, 1.], [2., 0.43, 2.]),
        ] {
            let mid = p + Vec3::from(offset) * scale;
            let dim = Vec3::from(size) * scale;
            for (u, v) in AXES {
                let n = u.cross(v).as_vec3();
                let light = 0.97 + n.y * 0.06 - n.x * 0.035;
                faces.push(Face::quad(
                    mid + n * dim * 0.5,
                    u.as_vec3() * dim,
                    v.as_vec3() * dim,
                    CLOUD,
                    light,
                ));
            }
        }
    }
}

pub(crate) fn rotors(faces: &mut Vec<Face>, mills: &[Vec3], time: f32) {
    for &hub in mills {
        for i in 0..4 {
            let (x, y) = (0.64 + time * 0.42 + i as f32 * std::f32::consts::FRAC_PI_2).sin_cos();
            let axis = Vec3::new(x, y, 0.);
            let side = Vec3::new(y, -x, 0.);
            let root = hub + Vec3::Z * 0.12;
            faces.push(Face::quad(
                root + axis * 2.54 + side * 0.43,
                side * 1.1,
                axis * 3.1,
                SAIL,
                1.05,
            ));
            faces.push(Face::quad(
                root + axis * 2.08 + Vec3::Z * 0.04,
                side * 0.18,
                axis * 4.17,
                WOOD,
                0.96,
            ));
        }
        faces.push(Face::quad(
            hub + Vec3::Z * 0.2,
            Vec3::X * 0.95,
            Vec3::Y * 0.95,
            TURBINE,
            1.1,
        ));
    }
}

/// Append one sky courier. Feet are at the simulation position and the
/// goggled hood follows the player's gaze independently of the coat.
/// Hide overlapping models when another courier shares the camera's spawn.
pub fn append_peer(faces: &mut Vec<Face>, pose: [f32; 5], time: f32, eye: [f32; 3]) {
    use glam::Quat;
    if !pose.iter().all(|v| v.is_finite()) {
        return;
    }
    let [x, y, z, yaw, pitch] = pose;
    let feet = Vec3::new(x, y, z);
    let offset = Vec3::from(eye) - feet;
    if (-0.1..2.05).contains(&offset.y) && offset.x * offset.x + offset.z * offset.z < 0.7 * 0.7 {
        return;
    }
    let turn = Quat::from_rotation_y(-yaw);
    let mut part = |at: [f32; 3], size: [f32; 3], angle: f32, paint: u8| {
        let center = feet + turn * Vec3::from(at);
        let size = Vec3::from(size);
        let orientation = turn * Quat::from_rotation_x(angle);
        for (u, v) in AXES {
            let normal = u.cross(v);
            let material = if normal == IVec3::NEG_Z && paint == LENSES {
                LENSES
            } else if paint == LENSES {
                CAP
            } else {
                paint
            };
            let n = orientation * normal.as_vec3();
            faces.push(Face::quad(
                center + orientation * (normal.as_vec3() * size * 0.5),
                orientation * (u.as_vec3() * size),
                orientation * (v.as_vec3() * size),
                material,
                0.92 + 0.14 * n.y - 0.09 * n.x,
            ));
        }
    };
    for side in [-1., 1.] {
        part([0.13 * side, 0.24, 0.], [0.22, 0.48, 0.31], 0., BOOTS);
        part([0.34 * side, 0.83, 0.], [0.17, 0.48, 0.27], 0., CAP);
        part([0.34 * side, 0.54, 0.], [0.17, 0.13, 0.27], 0., BOOTS);
    }
    part([0., 0.77, 0.], [0.5, 0.69, 0.4], 0., CAP);
    part([0., 1.13, 0.], [0.55, 0.16, 0.49], 0., SCARF);
    let flutter = (time * 3.7 + x).sin() * 0.15;
    part([0.13, 1.13, 0.47], [0.18, 0.08, 0.55], flutter, SCARF);
    part([0., 1.5, 0.], [0.6, 0.58, 0.56], pitch, LENSES);
}

//! Windkiln's simulation is independent of display, operating system and wall clock.
//! World axes are +Y up, -Z forward. Cells are half-open unit cubes.
mod blueprints;
mod edit;
mod garden;
mod motion;
mod ray;
mod save;
mod wind;

pub use blueprints::Blueprints;
pub use edit::Edit;
pub use motion::{Input, replay_input};
pub use ray::Hit;
pub use save::SaveError;

pub const CHUNK_SIZE: i32 = 16;
pub const SIZE: i32 = 64;
pub const TICK_RATE: u32 = 60;
const VOLUME: usize = (SIZE * SIZE * SIZE) as usize;

pub const AIR: u8 = 0;
pub const GRASS: u8 = 1;
pub const CLAY: u8 = 2;
pub const STONE: u8 = 3;
pub const WOOD: u8 = 4;
pub const LEAVES: u8 = 5;
pub const PLANK: u8 = 6;
pub const GLASS: u8 = 7;
pub const WATER: u8 = 8;
pub const LAMP: u8 = 9;
pub const COPPER: u8 = 10;
pub const TURBINE: u8 = 11;
pub const FLOWER: u8 = 12;
pub const SAND: u8 = 13;
pub const BRICK: u8 = 14;
pub const CANVAS: u8 = 15;
pub const BLOSSOM: u8 = 16;
pub const HOTBAR: [u8; 9] = [GRASS, CLAY, STONE, WOOD, LEAVES, PLANK, GLASS, LAMP, COPPER];

pub fn block_name(id: u8) -> &'static str {
    [
        "Air", "Grass", "Clay", "Stone", "Wood", "Leaves", "Plank", "Glass", "Water", "Lamp",
        "Copper", "Turbine", "Flower", "Sand", "Brick", "Canvas", "Blossom",
    ]
    .get(usize::from(id))
    .copied()
    .unwrap_or("Unknown")
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    pub position: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub flying: bool,
    pub selected: u8,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            position: [32.5, 28.0, 54.5],
            yaw: 0.0,
            pitch: -778.0 / 4096.0,
            flying: false,
            selected: COPPER,
        }
    }
}

#[derive(Clone)]
pub struct Game {
    pub seed: u32,
    pub player: Player,
    pub ticks: u64,
    cells: Vec<u8>,
    wind: Vec<bool>,
    lit: usize,
    revision: u64,
    vertical: i32,
    undo: Vec<Edit>,
    redo: Vec<Edit>,
    last: Option<Edit>,
}

fn index([x, y, z]: [i32; 3]) -> Option<usize> {
    if (0..SIZE).contains(&x) && (0..SIZE).contains(&y) && (0..SIZE).contains(&z) {
        Some((x + SIZE * (z + SIZE * y)) as usize)
    } else {
        None
    }
}

impl Game {
    pub fn new(seed: u32) -> Self {
        let mut game = Self {
            seed,
            player: Player::default(),
            ticks: 0,
            cells: vec![AIR; VOLUME],
            vertical: 0,
            undo: Vec::new(),
            redo: Vec::new(),
            last: None,
            wind: vec![false; VOLUME],
            lit: 0,
            revision: (u64::from(seed) << 32) | 1,
        };
        game.garden();
        game.propagate();
        game
    }

    /// X varies fastest, then Z, then Y. Out-of-bounds reads are always air.
    pub fn block(&self, x: i32, y: i32, z: i32) -> u8 {
        index([x, y, z]).map_or(AIR, |i| self.cells[i])
    }

    pub fn blocks(&self) -> &[u8] {
        &self.cells
    }

    /// Copy a chunk by chunk coordinates, in the same X/Z/Y order as blocks().
    pub fn chunk(&self, chunk: [i32; 3]) -> Option<Vec<u8>> {
        if !chunk.iter().all(|&c| (0..SIZE / CHUNK_SIZE).contains(&c)) {
            return None;
        }
        let [x, y, z] = chunk.map(|n| n * CHUNK_SIZE);
        let mut result = Vec::with_capacity(CHUNK_SIZE.pow(3) as usize);
        for dy in y..y + CHUNK_SIZE {
            for dz in z..z + CHUNK_SIZE {
                let start = index([x, dy, dz])?;
                result.extend_from_slice(&self.cells[start..start + CHUNK_SIZE as usize]);
            }
        }
        Some(result)
    }
}

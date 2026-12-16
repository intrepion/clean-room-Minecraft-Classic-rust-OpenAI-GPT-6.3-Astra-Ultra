//! Stand-alone terrain alternatives. The game never links this crate.
mod storage;
pub use storage::*;
pub const EDGE: usize = windkiln_engine::CHUNK_SIZE as usize;
pub const CELLS: usize = EDGE * EDGE * EDGE;
pub type Chunk = [u8; CELLS];
mod mesh;
pub use mesh::*;

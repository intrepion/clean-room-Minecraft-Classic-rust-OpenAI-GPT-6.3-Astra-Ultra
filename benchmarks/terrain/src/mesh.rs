use crate::EDGE;
use windkiln_engine::{AIR, FLOWER, GLASS, SIZE, WATER};
const N: usize = SIZE as usize;
const STRIDE: [usize; 3] = [1, N * N, N];

#[derive(Clone, Copy)]
pub enum Mode {
    Faces,
    Strips,
    Greedy,
}
/// The side is twice the normal axis plus one for a positive normal.
/// Width and height use the next two cyclic axes in XYZ order.
pub struct Quad {
    pub cell: [u8; 3],
    pub side: u8,
    pub block: u8,
    pub width: u8,
    pub height: u8,
}

fn visible(id: u8, other: u8) -> bool {
    other != id && matches!(other, AIR | FLOWER | GLASS | WATER)
}

pub fn mesh(world: &[u8], mode: Mode) -> Vec<Quad> {
    assert_eq!(world.len(), N * N * N);
    match mode {
        Mode::Faces => direct(world),
        Mode::Strips => sweep::<false>(world),
        Mode::Greedy => sweep::<true>(world),
    }
}

fn direct(world: &[u8]) -> Vec<Quad> {
    let mut result = Vec::new();
    for (i, &block) in world.iter().enumerate() {
        if matches!(block, AIR | FLOWER) {
            continue;
        }
        let cell = [i % N, i / (N * N), i / N % N];
        for d in 0..3 {
            for positive in [false, true] {
                let open = if positive {
                    cell[d] == N - 1 || visible(block, world[i + STRIDE[d]])
                } else {
                    cell[d] == 0 || visible(block, world[i - STRIDE[d]])
                };
                if open {
                    result.push(Quad {
                        cell: cell.map(|n| n as u8),
                        block,
                        side: 2 * d as u8 + u8::from(positive),
                        width: 1,
                        height: 1,
                    });
                }
            }
        }
    }
    result
}

fn sweep<const MERGE_ROWS: bool>(world: &[u8]) -> Vec<Quad> {
    let mut result = Vec::new();
    for side in 0..6 {
        let axis = side / 2;
        let u = (axis + 1) % 3;
        let v = (axis + 2) % 3;
        for slice in 0..N {
            let next = if side % 2 == 1 {
                slice + 1
            } else {
                slice.wrapping_sub(1)
            };
            for top in (0..N).step_by(EDGE) {
                for left in (0..N).step_by(EDGE) {
                    let mut mask = [[AIR; EDGE]; EDGE];
                    let mut empty = true;
                    for (j, row) in mask.iter_mut().enumerate() {
                        for (i, item) in row.iter_mut().enumerate() {
                            let base = (top + j) * STRIDE[v] + (left + i) * STRIDE[u];
                            let id = world[base + slice * STRIDE[axis]];
                            if !matches!(id, AIR | FLOWER)
                                && (next >= N || visible(id, world[base + next * STRIDE[axis]]))
                            {
                                *item = id;
                                empty = false;
                            }
                        }
                    }
                    if empty {
                        continue;
                    }
                    for y in 0..EDGE {
                        let mut x = 0;
                        while x < EDGE {
                            let block = mask[y][x];
                            if block == AIR {
                                x += 1;
                                continue;
                            }
                            let mut end = x + 1;
                            while end < EDGE && mask[y][end] == block {
                                end += 1;
                            }
                            let mut bottom = y + 1;
                            while MERGE_ROWS
                                && bottom < EDGE
                                && mask[bottom][x..end].iter().all(|&b| b == block)
                            {
                                mask[bottom][x..end].fill(AIR);
                                bottom += 1;
                            }
                            let mut cell = [0; 3];
                            cell[axis] = slice as u8;
                            cell[u] = (left + x) as u8;
                            cell[v] = (top + y) as u8;
                            result.push(Quad {
                                cell,
                                side: side as u8,
                                block,
                                width: (end - x) as u8,
                                height: (bottom - y) as u8,
                            });
                            x = end;
                        }
                    }
                }
            }
        }
    }
    result
}

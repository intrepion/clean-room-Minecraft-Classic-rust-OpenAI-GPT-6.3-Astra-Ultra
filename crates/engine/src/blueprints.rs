//! Local building tools. Keep one clipboard per open garden. Only the
//! resulting blocks enter WKIL v1, never a clipboard or batch history.
use super::*;

const LIMIT: usize = 4096;
const HISTORY: usize = 8;
const OUTSIDE: &str = "Keep the entire box inside the garden (0–63).";
const EMPTY: &str = "Copy a selection first.";
type Cell = [i32; 3];

#[derive(Default)]
pub struct Blueprints {
    stamp: Option<Stamp>,
    undo: Vec<Vec<Edit>>,
}

struct Stamp {
    size: Cell,
    blocks: Vec<u8>,
}

fn selection(a: Cell, b: Cell) -> Result<(Cell, Cell), &'static str> {
    index(a).ok_or(OUTSIDE)?;
    index(b).ok_or(OUTSIDE)?;
    let low = std::array::from_fn(|i| a[i].min(b[i]));
    let size = std::array::from_fn(|i| (a[i] - b[i]).abs() + 1);
    if size.iter().product::<i32>() as usize > LIMIT {
        return Err("Select at most 4,096 blocks.");
    }
    Ok((low, size))
}

fn offsets([w, h, d]: Cell) -> impl Iterator<Item = Cell> {
    (0..w * h * d).map(move |n| [n % w, n / (w * d), n / w % d])
}

impl Blueprints {
    pub fn dimensions(&self) -> Option<Cell> {
        self.stamp.as_ref().map(|s| s.size)
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Snapshot both inclusive corners and all intervening air.
    pub fn copy(&mut self, game: &Game, a: Cell, b: Cell) -> Result<Cell, &'static str> {
        let ([x, y, z], size) = selection(a, b)?;
        let blocks = offsets(size)
            .map(|[i, j, k]| game.block(x + i, y + j, z + k))
            .collect();
        self.stamp = Some(Stamp { size, blocks });
        Ok(size)
    }

    /// Clockwise around Y as viewed from above, with north at -Z.
    pub fn rotate(&mut self) -> Result<Cell, &'static str> {
        let stamp = self.stamp.as_mut().ok_or(EMPTY)?;
        let [w, h, d] = stamp.size;
        stamp.size = [d, h, w];
        stamp.blocks = offsets(stamp.size)
            .map(|[x, y, z]| stamp.blocks[(z + w * (d - 1 - x + d * y)) as usize])
            .collect();
        Ok(stamp.size)
    }

    pub fn fill(
        &mut self,
        game: &mut Game,
        a: Cell,
        b: Cell,
        id: u8,
    ) -> Result<usize, &'static str> {
        if id > BLOSSOM {
            return Err("Unknown block.");
        }
        let (start, size) = selection(a, b)?;
        self.commit(game, start, size, std::iter::repeat(id))
    }

    /// The destination is the minimum XYZ corner after rotation.
    pub fn paste(&mut self, game: &mut Game, start: Cell) -> Result<usize, &'static str> {
        let stamp = self.stamp.as_ref().ok_or(EMPTY)?;
        index(start).ok_or(OUTSIDE)?;
        if (0..3).any(|i| start[i] + stamp.size[i] > SIZE) {
            return Err(OUTSIDE);
        }
        self.commit(game, start, stamp.size, stamp.blocks.clone().into_iter())
    }

    fn commit(
        &mut self,
        game: &mut Game,
        [x, y, z]: Cell,
        size: Cell,
        ids: impl Iterator<Item = u8>,
    ) -> Result<usize, &'static str> {
        let mut edits = Vec::new();
        for ([i, j, k], after) in offsets(size).zip(ids) {
            let cell = [x + i, y + j, z + k];
            let before = game.block(x + i, y + j, z + k);
            if before != after {
                edits.push(Edit {
                    cell,
                    before,
                    after,
                });
            }
        }
        if edits.is_empty() {
            return Err("No blocks would change.");
        }
        apply(game, &edits, false)?;
        if self.undo.len() == HISTORY {
            self.undo.remove(0);
        }
        let count = edits.len();
        self.undo.push(edits);
        Ok(count)
    }

    /// A changed cell or obstructed player aborts the entire operation.
    pub fn undo(&mut self, game: &mut Game) -> Result<usize, &'static str> {
        let edits = self.undo.last().ok_or("No blueprint edit to undo.")?;
        apply(game, edits, true)?;
        let count = edits.len();
        self.undo.pop();
        Ok(count)
    }
}

fn apply(game: &mut Game, edits: &[Edit], undo: bool) -> Result<(), &'static str> {
    let [low, high] = motion::bounds(game.player.position.map(ray::fixed));
    let material = |edit: &Edit| if undo { edit.before } else { edit.after };
    for edit in edits {
        let [x, y, z] = edit.cell;
        if undo && game.block(x, y, z) != edit.after {
            return Err("One of these blocks changed after the blueprint edit.");
        }
        if !matches!(material(edit), AIR | FLOWER | WATER)
            && (0..3).all(|i| (low[i]..=high[i]).contains(&edit.cell[i]))
        {
            return Err("Move outside the box before building here.");
        }
    }
    for edit in edits {
        game.cells[index(edit.cell).unwrap()] = material(edit);
    }
    game.last = None;
    game.redo.clear();
    game.revision = game.revision.wrapping_add(1);
    game.propagate();
    Ok(())
}

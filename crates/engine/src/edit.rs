use super::*;

pub(super) const HISTORY: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edit {
    pub cell: [i32; 3],
    pub before: u8,
    pub after: u8,
}

impl Game {
    /// The local edit performed in the latest tick. Receiving an authoritative
    /// set_block from a peer neither adds to our history nor echoes as an edit.
    pub fn last_edit(&self) -> Option<Edit> {
        self.last
    }

    fn replace(&mut self, cell: [i32; 3], after: u8) -> Option<Edit> {
        let [x, y, z] = cell;
        if !matches!(after, AIR | WATER | FLOWER) {
            let [low, high] = motion::bounds(self.player.position.map(ray::fixed));
            if (0..3).all(|n| (low[n]..=high[n]).contains(&cell[n])) {
                return None;
            }
        }
        let before = self.block(x, y, z);
        if !self.set_block(x, y, z, after) {
            return None;
        }
        let edit = Edit {
            cell,
            before,
            after,
        };
        self.last = Some(edit);
        Some(edit)
    }

    pub(super) fn edit(&mut self, input: Input) {
        if (1..=BLOSSOM).contains(&input.select) {
            self.player.selected = input.select;
        }
        if input.undo || input.redo {
            let entry = if input.undo {
                self.undo.pop()
            } else {
                self.redo.pop()
            };
            let Some(edit) = entry else {
                return;
            };
            let [x, y, z] = edit.cell;
            let (from, to) = if input.undo {
                (edit.after, edit.before)
            } else {
                (edit.before, edit.after)
            };
            // A newer remote change has priority over local edit history.
            if self.block(x, y, z) != from {
                return;
            }
            let changed = self.replace(edit.cell, to).is_some();
            if changed == input.undo {
                self.redo.push(edit);
            } else {
                self.undo.push(edit);
            }
            return;
        }
        if !(input.pick || input.place || input.remove) {
            return;
        }
        let Some(hit) = self.target() else {
            return;
        };
        if input.pick {
            self.player.selected = hit.block;
            return;
        }
        let (cell, id) = if input.remove {
            (hit.cell, AIR)
        } else {
            let adjacent = std::array::from_fn(|i| hit.cell[i] + hit.normal[i]);
            let [x, y, z] = adjacent;
            if self.block(x, y, z) != AIR {
                return;
            }
            (adjacent, self.player.selected)
        };
        if let Some(edit) = self.replace(cell, id) {
            self.redo.clear();
            if self.undo.len() == HISTORY {
                self.undo.remove(0);
            }
            self.undo.push(edit);
        }
    }
}

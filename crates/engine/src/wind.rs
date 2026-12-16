use super::*;

impl Game {
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Returns false for an invalid or unchanged cell.
    pub fn set_block(&mut self, x: i32, y: i32, z: i32, id: u8) -> bool {
        let Some(i) = index([x, y, z]) else {
            return false;
        };
        let old = self.cells[i];
        if id > BLOSSOM || old == id {
            return false;
        }
        self.cells[i] = id;
        self.revision = self.revision.wrapping_add(1);
        if matches!(id, TURBINE | COPPER | LAMP) || matches!(old, TURBINE | COPPER | LAMP) {
            self.propagate();
        }
        true
    }

    pub fn powered(&self, x: i32, y: i32, z: i32) -> bool {
        index([x, y, z]).is_some_and(|i| self.wind[i])
    }

    pub fn lit_lamps(&self) -> usize {
        self.lit
    }

    // The frontier contains only live conductors. Mark on enqueue: even a
    // cyclic network can push at most one entry per cell. Lamps are sinks.
    pub(super) fn propagate(&mut self) {
        self.wind.fill(false);
        self.lit = 0;
        let mut stack = Vec::new();
        for (i, &id) in self.cells.iter().enumerate() {
            if id == TURBINE {
                self.wind[i] = true;
                stack.push(i as i32);
            }
        }
        while let Some(i) = stack.pop() {
            let (x, y, z) = (i % SIZE, i / (SIZE * SIZE), i / SIZE % SIZE);
            for cell in [
                [x - 1, y, z],
                [x + 1, y, z],
                [x, y - 1, z],
                [x, y + 1, z],
                [x, y, z - 1],
                [x, y, z + 1],
            ] {
                let Some(n) = index(cell) else { continue };
                if self.wind[n] {
                    continue;
                }
                match self.cells[n] {
                    COPPER => stack.push(n as i32),
                    LAMP => self.lit += 1,
                    _ => continue,
                }
                self.wind[n] = true;
            }
        }
    }
}

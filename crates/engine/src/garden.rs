use super::*;

// A coordinate hash keeps decoration independent of chunk and traversal order.
fn noise(seed: u32, x: i32, z: i32) -> u32 {
    let v = seed ^ (x as u32).wrapping_mul(0x9e37_79b9) ^ (z as u32).wrapping_mul(0x85eb_ca6b);
    let v = (v ^ (v >> 16)).wrapping_mul(0x7feb_352d);
    let v = (v ^ (v >> 15)).wrapping_mul(0x846c_a68b);
    v ^ (v >> 16)
}

impl Game {
    fn paint(&mut self, x: i32, y: i32, z: i32, id: u8) {
        if let Some(i) = index([x, y, z]) {
            self.cells[i] = id;
        }
    }

    pub(super) fn garden(&mut self) {
        for (center, radii) in [
            ([32, 27, 55], [10, 7]),
            ([36, 24, 25], [13, 10]),
            ([14, 26, 34], [8, 6]),
            ([53, 26, 39], [7, 6]),
            ([9, 30, 11], [6, 6]),
            ([26, 28, 7], [6, 5]),
            ([56, 27, 12], [6, 5]),
        ] {
            self.island(center, radii);
        }

        // The entry bridge and its three landings lead down to the mill.
        for z in 33..=51 {
            let y = 24 + ((z - 33) / 5).min(3);
            for x in 31..=33 {
                self.paint(x, y, z, PLANK);
                self.paint(x, y + 1, z, AIR);
            }
            for x in [30, 34] {
                self.paint(x, y, z, WOOD);
                if z % 4 == 2 {
                    self.paint(x, y + 1, z, WOOD);
                    self.paint(x, y - 1, z, WOOD);
                }
            }
        }
        for x in 18..=27 {
            let y = 26 - (x - 18) / 4;
            for z in 30..=32 {
                self.paint(x, y, z, if z == 31 { PLANK } else { WOOD });
                self.paint(x, y + 1, z, AIR);
            }
        }
        for (at, leaf) in [
            ([14, 26, 35], BLOSSOM),
            ([10, 26, 32], LEAVES),
            ([53, 26, 38], LEAVES),
            ([57, 26, 41], BLOSSOM),
            ([30, 24, 21], LEAVES),
            ([25, 28, 7], BLOSSOM),
            ([10, 30, 11], LEAVES),
            ([57, 27, 12], LEAVES),
            ([24, 27, 55], LEAVES),
            ([40, 27, 57], BLOSSOM),
        ] {
            self.tree(at, leaf);
        }
        for (x, y, z) in [(28, 24, 26), (15, 26, 35), (53, 26, 39)] {
            for dz in -2..=2 {
                for dx in -3..=3 {
                    let r = dx * dx + dz * dz * 2;
                    if r <= 10 {
                        self.paint(x + dx, y, z + dz, if r < 7 { WATER } else { SAND });
                        if self.block(x + dx, y + 1, z + dz) == FLOWER {
                            self.paint(x + dx, y + 1, z + dz, AIR);
                        }
                    }
                }
            }
        }
        // Long, narrow waterfalls emphasize the height above the clouds.
        for (x, y, z) in [(28, 24, 26), (16, 26, 35), (52, 26, 39)] {
            let mut outlet = z;
            while self.block(x, y, outlet) != AIR {
                self.paint(x, y, outlet, WATER);
                self.paint(x, y + 1, outlet, AIR);
                outlet += 1;
            }
            for h in 3..=y {
                self.paint(x, h, outlet, WATER);
            }
        }
        self.mill();
        self.paint(32, 27, 54, GRASS);
        self.paint(32, 28, 54, AIR);
    }

    fn island(&mut self, [cx, y, cz]: [i32; 3], [rx, rz]: [i32; 2]) {
        for z in cz - rz..=cz + rz {
            for x in cx - rx..=cx + rx {
                let h = noise(self.seed, x, z);
                let distance =
                    (x - cx).pow(2) * 100 / rx.pow(2) + (z - cz).pow(2) * 100 / rz.pow(2);
                if distance > 93 + (h % 16) as i32 {
                    continue;
                }
                let depth = 2 + (100 - distance).max(0) * rx / 130 + ((h >> 8) % 3) as i32;
                for d in 0..=depth {
                    self.paint(
                        x,
                        y - d,
                        z,
                        match d {
                            0 => GRASS,
                            1..=2 => CLAY,
                            3 if h & 3 != 0 => CLAY,
                            5 if h & 1 == 0 => BRICK,
                            _ => STONE,
                        },
                    );
                }
                if (h >> 12).is_multiple_of(19) {
                    self.paint(x, y + 1, z, FLOWER);
                }
            }
        }
    }

    fn tree(&mut self, [x, y, z]: [i32; 3], leaf: u8) {
        let h = 4 + (noise(self.seed, x, z) % 3) as i32;
        for offset in 1..=h {
            self.paint(x, y + offset, z, WOOD);
        }
        // Three asymmetric, tiered canopies, with visible elbow branches.
        for (dx, dy, dz) in [(-2, -1, 0), (2, 0, 1), (0, 2, 0)] {
            self.paint(x + dx / 2, y + h + dy.min(0) - 1, z, WOOD);
            self.paint(x + dx, y + h + dy - 1, z + dz, WOOD);
            for a in -2..=2 {
                for b in -2..=2 {
                    let r = a * a + b * b;
                    if r <= 5 {
                        self.paint(x + dx + a, y + h + dy, z + dz + b, leaf);
                    }
                    if r <= 2 {
                        self.paint(x + dx + a, y + h + dy + 1, z + dz + b, leaf);
                    }
                }
            }
        }
    }

    fn mill(&mut self) {
        // Timber frame, canvas panels, windows, and a deep terracotta roof.
        for y in 25..=33 {
            for x in 38..=42 {
                for z in 23..=27 {
                    let side = x == 38 || x == 42;
                    let end = z == 23 || z == 27;
                    let material = if !side && !end {
                        AIR
                    } else if y == 25 || y == 29 || y == 33 || (side && end) {
                        WOOD
                    } else if (y == 27 || y == 31) && (x == 40 || z == 25) {
                        GLASS
                    } else {
                        CANVAS
                    };
                    self.paint(x, y, z, material);
                }
            }
        }
        for y in 25..=26 {
            self.paint(38, y, 25, AIR);
        }
        for d in 0..=3 {
            let width = 3 - d;
            for x in 40 - width..=40 + width {
                for z in 25 - width..=25 + width {
                    self.paint(x, 34 + d, z, BRICK);
                }
            }
        }
        self.paint(40, 32, 28, TURBINE);
        for y in 25..=31 {
            self.paint(40, y, 28, COPPER);
        }
        for z in 29..=31 {
            self.paint(40, 25, z, COPPER);
        }
        for x in 34..=39 {
            self.paint(x, 25, 31, if x == 37 { AIR } else { COPPER });
        }
        for z in 30..=32 {
            self.paint(34, 25, z, COPPER);
            self.paint(34, 26, z, LAMP);
        }
    }
}

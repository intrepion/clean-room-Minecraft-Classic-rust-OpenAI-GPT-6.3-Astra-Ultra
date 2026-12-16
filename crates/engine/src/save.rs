//! WKIL v1. Little-endian integers, quantized player, bounded edit stacks,
//! then runs of (u16 length, u8 material). The final 8 bytes detect damage.
use super::ray::{HALF_PI, PI, UNIT, fixed, float};
use super::*;

const HEADER: &[u8; 8] = b"WKIL\x01\0\x40\0";
const MAX_SAVE: usize = VOLUME * 3 + edit::HISTORY * 5 + 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveError {
    Format,
    Damage,
    InvalidState,
}

impl std::fmt::Display for SaveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Format => "Unrecognized Windkiln world format",
            Self::Damage => "World is incomplete or damaged",
            Self::InvalidState => "World contains invalid blocks or player data",
        })
    }
}

impl std::error::Error for SaveError {}

// Reproducible FNV-1a for replay comparisons and accidental corruption.
// Input validation is separate; a matching checksum does not imply trust.
fn fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |h, &byte| {
        (h ^ u64::from(byte)).wrapping_mul(0x100000001b3)
    })
}

struct Reader<'a>(&'a [u8]);
impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N], SaveError> {
        let (value, rest) = self.0.split_first_chunk::<N>().ok_or(SaveError::Damage)?;
        self.0 = rest;
        Ok(*value)
    }
    fn integer(&mut self) -> Result<i32, SaveError> {
        Ok(i32::from_le_bytes(self.take()?))
    }
    fn edits(&mut self) -> Result<Vec<Edit>, SaveError> {
        let [length] = self.take()?;
        if usize::from(length) > edit::HISTORY {
            return Err(SaveError::InvalidState);
        }
        let mut stack = Vec::with_capacity(usize::from(length));
        for _ in 0..length {
            let [x, y, z, before, after] = self.take()?;
            let cell = [x, y, z].map(i32::from);
            if index(cell).is_none() || before > BLOSSOM || after > BLOSSOM || before == after {
                return Err(SaveError::InvalidState);
            }
            stack.push(Edit {
                cell,
                before,
                after,
            });
        }
        Ok(stack)
    }
}

impl Game {
    fn encoded(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(20 * 1024);
        out.extend(HEADER);
        out.extend(self.seed.to_le_bytes());
        out.extend(self.ticks.to_le_bytes());
        for value in self
            .player
            .position
            .into_iter()
            .chain([self.player.yaw, self.player.pitch])
        {
            out.extend(fixed(value).to_le_bytes());
        }
        out.extend(self.vertical.to_le_bytes());
        out.extend([u8::from(self.player.flying), self.player.selected]);
        for entries in [&self.undo, &self.redo] {
            out.push(entries.len() as u8);
            for entry in entries {
                out.extend(entry.cell.map(|i| i as u8));
                out.extend([entry.before, entry.after]);
            }
        }
        for group in self.cells.chunk_by(|a, b| a == b) {
            for run in group.chunks(u16::MAX as usize) {
                out.extend((run.len() as u16).to_le_bytes());
                out.push(run[0]);
            }
        }
        out
    }

    pub fn hash(&self) -> u64 {
        fingerprint(&self.encoded())
    }

    pub fn save(&self) -> Vec<u8> {
        let mut out = self.encoded();
        out.extend(fingerprint(&out).to_le_bytes());
        out
    }

    pub fn load(bytes: &[u8]) -> Result<Self, SaveError> {
        if !bytes.starts_with(HEADER) {
            return Err(SaveError::Format);
        }
        if bytes.len() > MAX_SAVE {
            return Err(SaveError::InvalidState);
        }
        let (body, checksum) = bytes.split_last_chunk::<8>().ok_or(SaveError::Damage)?;
        let hash = fingerprint(body);
        if hash != u64::from_le_bytes(*checksum) {
            return Err(SaveError::Damage);
        }
        let mut reader = Reader(body.strip_prefix(HEADER).ok_or(SaveError::Damage)?);
        let seed = u32::from_le_bytes(reader.take()?);
        let ticks = u64::from_le_bytes(reader.take()?);
        let [x, y, z, yaw, pitch, vertical] = [
            reader.integer()?,
            reader.integer()?,
            reader.integer()?,
            reader.integer()?,
            reader.integer()?,
            reader.integer()?,
        ];
        let [flying, selected] = reader.take()?;
        if !(0..SIZE * UNIT).contains(&x)
            || !(0..SIZE * UNIT).contains(&z)
            || !(-UNIT..=(SIZE + 8) * UNIT).contains(&y)
            || !(-PI..=PI).contains(&yaw)
            || !(-HALF_PI..=HALF_PI).contains(&pitch)
            || !(-1600..=960).contains(&vertical)
            || !(1..=BLOSSOM).contains(&selected)
            || flying > 1
        {
            return Err(SaveError::InvalidState);
        }
        let player = Player {
            position: [x, y, z].map(float),
            yaw: float(yaw),
            pitch: float(pitch),
            flying: flying == 1,
            selected,
        };
        let undo = reader.edits()?;
        let redo = reader.edits()?;
        if undo.len() + redo.len() > edit::HISTORY {
            return Err(SaveError::InvalidState);
        }
        let mut cells = Vec::with_capacity(VOLUME);
        while cells.len() < VOLUME {
            let run = usize::from(u16::from_le_bytes(reader.take()?));
            let [block] = reader.take()?;
            if run == 0 || run > VOLUME - cells.len() || block > BLOSSOM {
                return Err(SaveError::InvalidState);
            }
            cells.resize(cells.len() + run, block);
        }
        if !reader.0.is_empty() {
            return Err(SaveError::InvalidState);
        }
        let mut game = Self {
            seed,
            ticks,
            player,
            vertical,
            undo,
            redo,
            last: None,
            cells,
            wind: vec![false; VOLUME],
            lit: 0,
            revision: hash,
        };
        game.propagate();
        Ok(game)
    }
}

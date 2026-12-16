use crate::{CELLS, Chunk};

/// The byte count covers the encoded payload and excludes allocation headers.
pub trait Storage: Sized + Clone {
    fn pack(input: &Chunk) -> Self;
    fn get(&self, index: usize) -> u8;
    fn bytes(&self) -> usize;

    /// Immutable encodings decode once per batch, then repack.
    fn decode(&self) -> Chunk {
        std::array::from_fn(|i| self.get(i))
    }
    fn edit(&mut self, edits: &[(usize, u8)]) {
        let mut chunk = self.decode();
        for &(i, block) in edits {
            chunk[i] = block;
        }
        *self = Self::pack(&chunk);
    }
}

#[derive(Clone)]
pub struct Dense(Box<Chunk>);
impl Storage for Dense {
    fn pack(input: &Chunk) -> Self {
        Self(Box::new(*input))
    }
    fn get(&self, i: usize) -> u8 {
        self.0[i]
    }
    fn bytes(&self) -> usize {
        CELLS
    }
    fn edit(&mut self, edits: &[(usize, u8)]) {
        for &(i, id) in edits {
            self.0[i] = id;
        }
    }
}

/// Keep a single ID until a chunk becomes heterogeneous.
#[derive(Clone)]
pub enum Uniform {
    One(u8),
    Full(Dense),
}
impl Storage for Uniform {
    fn pack(input: &Chunk) -> Self {
        if input.iter().all(|&id| id == input[0]) {
            Self::One(input[0])
        } else {
            Self::Full(Dense::pack(input))
        }
    }
    fn get(&self, i: usize) -> u8 {
        match self {
            Self::One(v) => *v,
            Self::Full(chunk) => chunk.get(i),
        }
    }
    fn bytes(&self) -> usize {
        match self {
            Self::One(_) => 1,
            Self::Full(_) => CELLS,
        }
    }
    fn edit(&mut self, edits: &[(usize, u8)]) {
        if let Self::One(v) = self {
            if edits.iter().all(|(_, id)| id == v) {
                return;
            }
            *self = Self::Full(Dense::pack(&[*v; CELLS]));
        }
        if let Self::Full(chunk) = self {
            chunk.edit(edits);
        }
    }
}

#[derive(Clone)]
pub struct Palette {
    ids: Box<[u8]>,
    packed: Box<[u8]>,
    bits: usize,
}
impl Storage for Palette {
    fn pack(input: &Chunk) -> Self {
        let mut ids = Vec::new();
        let mut indices = [usize::MAX; 256];
        for &id in input {
            let index = &mut indices[id as usize];
            if *index == usize::MAX {
                *index = ids.len();
                ids.push(id);
            }
        }
        let bits = (ids.len() - 1).bit_width() as usize;
        let mut packed = vec![0; CELLS * bits / 8];
        if bits != 0 {
            for (i, &id) in input.iter().enumerate() {
                let bit = i * bits;
                let index = indices[id as usize] as u8;
                packed[bit / 8] |= index << (bit % 8);
                if bit % 8 + bits > 8 {
                    packed[bit / 8 + 1] |= index >> (8 - bit % 8);
                }
            }
        }
        Self {
            ids: ids.into(),
            packed: packed.into(),
            bits,
        }
    }
    fn get(&self, i: usize) -> u8 {
        if self.bits == 0 {
            return self.ids[0];
        }
        let bit = i * self.bits;
        let mut index = self.packed[bit / 8] >> (bit % 8);
        if bit % 8 + self.bits > 8 {
            index |= self.packed[bit / 8 + 1] << (8 - bit % 8);
        }
        self.ids[index as usize & ((1 << self.bits) - 1)]
    }
    fn bytes(&self) -> usize {
        self.ids.len() + self.packed.len()
    }
}

#[derive(Clone)]
struct Record([u8; 2], u8);
impl Record {
    fn at(&self) -> usize {
        u16::from_le_bytes(self.0) as usize
    }
    fn new(i: usize, id: u8) -> Self {
        Self((i as u16).to_le_bytes(), id)
    }
}

#[derive(Clone)]
pub struct Sparse(Box<[Record]>);
impl Storage for Sparse {
    fn pack(input: &Chunk) -> Self {
        Self(
            input
                .iter()
                .enumerate()
                .filter(|&(_, &id)| id != 0)
                .map(|(i, &id)| Record::new(i, id))
                .collect(),
        )
    }
    fn get(&self, i: usize) -> u8 {
        self.0
            .binary_search_by_key(&i, Record::at)
            .map_or(0, |j| self.0[j].1)
    }
    fn bytes(&self) -> usize {
        std::mem::size_of_val(&*self.0)
    }
    fn decode(&self) -> Chunk {
        let mut result = [0; CELLS];
        for item in &self.0 {
            result[item.at()] = item.1;
        }
        result
    }
}

#[derive(Clone)]
pub struct Runs(Box<[Record]>);
impl Storage for Runs {
    fn pack(input: &Chunk) -> Self {
        let mut spans = Vec::new();
        for (i, &id) in input.iter().enumerate() {
            if input.get(i + 1) != Some(&id) {
                spans.push(Record::new(i + 1, id));
            }
        }
        Self(spans.into())
    }
    fn get(&self, i: usize) -> u8 {
        self.0[self.0.partition_point(|r| r.at() <= i)].1
    }
    fn bytes(&self) -> usize {
        std::mem::size_of_val(&*self.0)
    }
    fn decode(&self) -> Chunk {
        let mut chunk = [0; CELLS];
        let mut at = 0;
        for run in &self.0 {
            chunk[at..run.at()].fill(run.1);
            at = run.at();
        }
        chunk
    }
}

/// One statistics pass chooses a codec by payload size. Encoding is then
/// performed once. A batch can change the chosen representation.
#[derive(Clone)]
pub enum Adaptive {
    Dense(Dense),
    Palette(Palette),
    Sparse(Sparse),
    Runs(Runs),
}

impl Storage for Adaptive {
    fn pack(input: &Chunk) -> Self {
        let mut seen = [false; 256];
        let mut count = 0usize;
        let mut spans = 1;
        let mut previous = input[0];
        let mut occupied = 0;
        for &id in input {
            count += usize::from(!seen[id as usize]);
            seen[id as usize] = true;
            spans += usize::from(previous != id);
            occupied += usize::from(id != 0);
            previous = id;
        }
        let bits = (count - 1).bit_width() as usize;
        let palette = count + bits * CELLS / 8;
        let sparse = occupied * size_of::<Record>();
        let runs = spans * size_of::<Record>();
        let minimum = CELLS.min(palette).min(sparse).min(runs);
        if minimum == CELLS {
            Self::Dense(Dense::pack(input))
        } else if minimum == palette {
            Self::Palette(Palette::pack(input))
        } else if minimum == sparse {
            Self::Sparse(Sparse::pack(input))
        } else {
            Self::Runs(Runs::pack(input))
        }
    }
    fn get(&self, index: usize) -> u8 {
        match self {
            Self::Dense(c) => c.get(index),
            Self::Palette(c) => c.get(index),
            Self::Sparse(c) => c.get(index),
            Self::Runs(c) => c.get(index),
        }
    }
    fn bytes(&self) -> usize {
        match self {
            Self::Dense(c) => c.bytes(),
            Self::Palette(c) => c.bytes(),
            Self::Sparse(c) => c.bytes(),
            Self::Runs(c) => c.bytes(),
        }
    }
    fn decode(&self) -> Chunk {
        match self {
            Self::Dense(c) => c.decode(),
            Self::Palette(c) => c.decode(),
            Self::Sparse(c) => c.decode(),
            Self::Runs(c) => c.decode(),
        }
    }
}

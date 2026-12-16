//! Release-only microbenchmark. Tests check correctness without time limits.
use std::{hint::black_box, time::Instant};
use windkiln_engine::{BLOSSOM, Game, SIZE, STONE, replay_input};
use windkiln_terrain_bench::*;

const N: usize = SIZE as usize;
const CHUNKS: usize = N / EDGE;
const SAMPLES: usize = 11;
const WARM: usize = 2;
const FORMATS: [&str; 6] = ["dense", "uniform", "palette", "sparse", "runs", "adaptive"];
const MESHERS: [(&str, Mode); 3] = [
    ("faces", Mode::Faces),
    ("strips", Mode::Strips),
    ("greedy", Mode::Greedy),
];

struct Random(u32);
impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as usize % n
    }
}

struct Workload {
    chunks: Vec<Chunk>,
    lookups: Vec<(usize, usize)>,
    changes: Vec<[(usize, u8); 32]>,
}
impl Workload {
    fn new(world: &[u8]) -> Self {
        let chunks = (0..CHUNKS.pow(3))
            .map(|k| {
                let base =
                    EDGE * (k % CHUNKS + N * (k / CHUNKS % CHUNKS + N * (k / (CHUNKS * CHUNKS))));
                std::array::from_fn(|i| {
                    world[base + i % EDGE + N * (i / EDGE % EDGE + N * (i / (EDGE * EDGE)))]
                })
            })
            .collect::<Vec<_>>();
        let mut rng = Random(0x912723);
        let lookups = (0..65536)
            .map(|_| (rng.below(chunks.len()), rng.below(CELLS)))
            .collect();
        let changes = chunks
            .iter()
            .map(|_| {
                std::array::from_fn(|_| (rng.below(CELLS), rng.below(BLOSSOM as usize + 1) as u8))
            })
            .collect();
        Self {
            chunks,
            lookups,
            changes,
        }
    }
}

#[derive(Clone, Copy)]
struct Measurement {
    size: usize,
    build: u64,
    read: u64,
    edit: u64,
}

// Keep the returned value alive through the end of the timing interval.
fn measure<T>(f: impl FnOnce() -> T) -> (T, u64) {
    let t = Instant::now();
    let output = black_box(f());
    (output, t.elapsed().as_nanos() as u64)
}

fn timed_storage<S: Storage>(job: &Workload, check: bool) -> Measurement {
    let (mut store, build) = measure(|| {
        black_box(&job.chunks)
            .iter()
            .map(S::pack)
            .collect::<Vec<_>>()
    });
    let size = store.iter().map(S::bytes).sum();
    let (sum, read) = measure(|| {
        black_box(&job.lookups)
            .iter()
            .map(|&(k, i)| store[k].get(i) as u64)
            .sum::<u64>()
    });
    let (_, edit) = measure(|| {
        for (chunk, edits) in store.iter_mut().zip(black_box(&job.changes)) {
            chunk.edit(edits);
        }
        black_box(&store);
    });
    if check {
        assert_eq!(
            sum,
            job.lookups
                .iter()
                .map(|&(k, i)| job.chunks[k][i] as u64)
                .sum::<u64>()
        );
        for (k, chunk) in store.iter().enumerate() {
            let mut reference = job.chunks[k];
            for &(i, id) in &job.changes[k] {
                reference[i] = id;
            }
            assert_eq!(reference, chunk.decode());
        }
    }
    Measurement {
        size,
        build,
        read,
        edit,
    }
}

fn samples(name: &str, operation: &str, method: &str, size: usize, values: &[u64]) {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let median = sorted[SAMPLES / 2];
    let mut dev: Vec<_> = values.iter().map(|v| v.abs_diff(median)).collect();
    dev.sort_unstable();
    print!(
        "{name},{operation},{method},{size},{median},{}",
        dev[SAMPLES / 2]
    );
    for n in values {
        print!(",{n}");
    }
    println!();
}

fn coverage(mesh: &[Quad]) -> Vec<[u8; 6]> {
    let mut output = vec![[0; 6]; N * N * N];
    for q in mesh {
        let axis = q.side as usize / 2;
        for y in 0..q.height {
            for x in 0..q.width {
                let mut p = q.cell;
                p[(axis + 1) % 3] += x;
                p[(axis + 2) % 3] += y;
                let [x, y, z] = p.map(usize::from);
                let cell = &mut output[x + N * (z + N * y)][q.side as usize];
                assert_eq!(*cell, 0);
                *cell = q.block;
            }
        }
    }
    output
}

fn bench(name: &str, world: &[u8]) {
    let job = Workload::new(world);
    let mut storage: [Vec<Measurement>; FORMATS.len()] = Default::default();
    let mut meshing: [Vec<u64>; 3] = Default::default();
    let mut counts = [0; 3];
    let reference = coverage(&mesh(world, Mode::Faces));
    for round in 0..WARM + SAMPLES {
        for i in 0..FORMATS.len() {
            let k = (i + round) % FORMATS.len();
            let run = [
                timed_storage::<Dense>,
                timed_storage::<Uniform>,
                timed_storage::<Palette>,
                timed_storage::<Sparse>,
                timed_storage::<Runs>,
                timed_storage::<Adaptive>,
            ][k](&job, round == 0);
            if round >= WARM {
                storage[k].push(run);
            }
        }
        for i in 0..MESHERS.len() {
            let k = (i + round) % MESHERS.len();
            let (quads, ns) = measure(|| mesh(black_box(world), MESHERS[k].1));
            if round == 0 {
                assert!(
                    coverage(&quads) == reference,
                    "face mismatch for {}",
                    MESHERS[k].0
                );
                counts[k] = quads.len();
            }
            if round >= WARM {
                meshing[k].push(ns);
            }
        }
    }
    for (i, series) in storage.iter().enumerate() {
        let size = series[0].size;
        samples(
            name,
            "encode",
            FORMATS[i],
            size,
            &series.iter().map(|s| s.build).collect::<Vec<_>>(),
        );
        samples(
            name,
            "read",
            FORMATS[i],
            size,
            &series.iter().map(|s| s.read).collect::<Vec<_>>(),
        );
        samples(
            name,
            "edit",
            FORMATS[i],
            size,
            &series.iter().map(|s| s.edit).collect::<Vec<_>>(),
        );
    }
    for (i, series) in meshing.iter().enumerate() {
        samples(name, "mesh", MESHERS[i].0, counts[i], series);
    }
}

fn main() {
    if cfg!(debug_assertions) {
        eprintln!("Run this experiment with --release");
        std::process::exit(2);
    }
    print!("world,operation,method,bytes_or_quads,median_ns,mad_ns");
    for i in 1..=SAMPLES {
        print!(",sample_{i}_ns");
    }
    println!();
    let mut game = Game::new(42);
    bench("garden", game.blocks());
    for tick in 0..600 {
        game.tick(replay_input(tick));
    }
    assert_eq!(game.hash(), 0xb9cdc4ad853cd39b);
    let mut edited = game.blocks().to_vec();
    let mut rng = Random(42);
    for _ in 0..4096 {
        let (x, y, z) = (rng.below(N), 20 + rng.below(16), rng.below(N));
        edited[x + N * (z + N * y)] = rng.below(BLOSSOM as usize + 1) as u8;
    }
    bench("edited", &edited);
    bench("solid", &vec![STONE; N * N * N]);
    let checker = (0..N * N * N)
        .map(|i| {
            if (i + i / N + i / (N * N)).is_multiple_of(2) {
                STONE
            } else {
                0
            }
        })
        .collect::<Vec<_>>();
    bench("checker", &checker);
}

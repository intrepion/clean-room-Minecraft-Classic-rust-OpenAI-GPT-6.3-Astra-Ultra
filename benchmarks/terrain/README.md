# Terrain storage and visible surfaces

This experiment on [Windkiln issue #10](https://github.com/intrepion/clean-room-Minecraft-Classic-rust-OpenAI-GPT-6.3-Astra-Ultra/issues/10) lives in an independent Cargo workspace. The only runtime dependency is the local engine. The executable reads a deterministic game world in memory and writes CSV to standard output.

**Keep dense block IDs for active simulation.** In the seed-42 garden, 65,536 random reads took 55 µs with dense storage and 636 µs with the smallest adaptive encoding. Batching 2,048 edits took 1.8 µs and 395 µs respectively. Adaptive storage saved 94.6% of the payload. It merits a separate experiment on inactive chunks if memory pressure becomes a problem.

**Keep direct face emission for frequent CPU remeshing.** Greedy rectangles cut garden geometry from 10,207 to 5,119 quads, but took 5.9 times as long to generate on this machine. A completely solid world benefits far more from merging. Measure GPU upload, shading and presentation cost before adopting a more expensive mesher for static scenery.

## Reproduce

Run from this directory with Rust 1.100.1. The CPU affinity example uses the local Linux test machine. Pick an available performance core on your own host. On systems without `taskset`, invoke the executable directly and record that the run was unpinned.

```sh
cargo fmt --check
cargo clippy --locked --release --all-targets -- -D warnings
cargo test --locked --release
cargo build --locked --release
taskset -c 4 target/release/windkiln-terrain-bench > trial.csv
```

[Raw measurements](arm64-linux.csv) were recorded on 16 December 2026 on a 32 GiB Apple M1 Pro, Linux 7.3.0-11-1-ARCH aarch64, CPU 4 with the performance governor. The compiler was rustc 1.100.1 with LLVM 23.1.5. The engine Git tree was `1288b950b17bd5df83d4a63441d8cf40061a74527de88eb8bc33c06e9c9ca12d`. These are exploratory measurements on a shared host. Avoid using these elapsed times as CI thresholds.

Every method runs in one thread of the same uninstrumented release process. The first method rotates each round. Two warm-up rounds precede eleven observations per method and world. Times use monotonic elapsed nanoseconds with inputs and outputs passed through `black_box`. The CSV records the median, median absolute deviation and all eleven observations. The fourth column is the initial data payload in bytes for storage rows or the number of output quads for mesh rows. Building includes output allocation. Dropping completed results, preparing fixtures and checking equivalence happen outside the timed intervals.

## Identical workloads

The four fixtures each have 64³ cells partitioned into 64 chunks of 16³ cells. The local ordering is X fastest, then Z, then Y.

| Fixture | Input |
|---|---|
| Garden | Fresh engine world, seed 42 |
| Edited | Same seed after the 600-tick replay, hash `b9cdc4ad853cd39b`, then 4,096 deterministic writes at heights 20 through 35 |
| Solid | All stone, including every internal chunk boundary |
| Checker | Alternating air and stone in three dimensions, exposing six faces per solid cell |

The replay digest is checked before synthetic edits. The benchmark reuses the same seeded sequence of reads and changes for every representation. During warm-up it verifies lookup sums and every decoded cell after editing. It also expands each mesh into per-cell face materials and checks exact equality with direct emission, rejecting duplicate faces. The integration tests separately check per-index lookup, non-byte-aligned palettes, repeated writes, invalidation across format changes, transparent adjacency and chunk seams. The release report test runs a fresh trial, matches all 84 output sizes against the recorded workloads and recomputes each median and deviation without imposing time limits.

## Storage

Each measurement starts with the 64 dense input chunks. Encode builds a new store for the whole world. Read samples 65,536 pseudorandom cells in the resulting store. Edit applies 32 writes per chunk, including possible repeats. The same store is used for those three phases in that order. Dense writes modify bytes in place. Uniform chunks expand on the first differing batch. The remaining implementations decode, edit and repack once per touched chunk. A codec supporting incremental mutation could yield different edit costs.

| Garden encoding | Payload bytes | Encode µs | Read µs | Edit µs |
|---|---:|---:|---:|---:|
| Dense | 262,144 | 10.4 | 55.0 | 1.8 |
| Uniform or dense | 118,819 | 8.6 | 300.3 | 4.0 |
| Palette | 36,547 | 372.1 | 361.5 | 806.5 |
| Sparse | 30,576 | 89.1 | 707.5 | 174.1 |
| Runs | 14,643 | 197.0 | 623.0 | 253.0 |
| Adaptive | 14,275 | 309.2 | 636.2 | 394.8 |

| Encoding | Edited bytes | Solid bytes | Checker bytes |
|---|---:|---:|---:|
| Dense | 262,144 | 262,144 | 262,144 |
| Uniform or dense | 151,579 | 64 | 262,144 |
| Palette | 83,009 | 64 | 32,896 |
| Sparse | 40,245 | 786,432 | 393,216 |
| Runs | 35,148 | 192 | 740,352 |
| Adaptive | 30,721 | 64 | 32,896 |

- Dense stores one byte per cell. Uniform chunks store only one ID when all cells match.
- Palette packs indices into the smallest whole number of bits per cell. A one-entry palette has no index stream.
- Sparse stores sorted non-air offsets and IDs. Runs store exclusive end offsets and IDs. Each record uses two bytes for the offset and one for the block, with binary search for random access.
- Adaptive computes the candidate payload lengths once per chunk and packs the smallest of dense, palette, sparse or runs. A new batch triggers another choice. This avoids the worst expansion for checkerboards and solid chunks.

Payload includes palettes, packed indices, records and stored block IDs. It excludes per-chunk type tags, lengths, pointers, allocator overhead and temporary buffers. For example, 64 bytes of solid-world palette data still requires metadata for each chunk. Compare process memory separately.

## Meshing

Both merging algorithms sweep axis-aligned planes. Strips join identical adjacent materials along one tangent. Greedy extends each strip across matching rows. All three methods use the same dense source and cull neighbor faces across chunk boundaries. Merges stay within one chunk to permit independent rebuilding. An exception for glass and water keeps opaque surfaces visible through them. Crossed flower sprites have no cube faces here.

| World | Direct quads | Strips | Greedy | Direct µs | Strips µs | Greedy µs |
|---|---:|---:|---:|---:|---:|---:|
| Garden | 10,207 | 6,529 | 5,119 | 294.7 | 1,694.1 | 1,742.0 |
| Edited | 27,631 | 24,441 | 23,119 | 413.8 | 2,358.9 | 2,446.9 |
| Solid | 24,576 | 1,536 | 96 | 1,002.2 | 1,798.9 | 1,716.0 |
| Checker | 786,432 | 786,432 | 786,432 | 1,175.3 | 3,952.9 | 4,596.5 |

Direct emission skips empty cells before inspecting neighbors. The sweep implementations visit six orientations, construct masks and then merge rectangles. The timings include that difference in traversal as well as merging. These results cover oriented material geometry only. Production rendering also needs texture repetition, corner lighting, ambient occlusion, decoration, wind animation and powered materials. Matching those attributes may further restrict merges.

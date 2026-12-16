use windkiln_terrain_bench::{CELLS, Chunk, Dense, Palette, Runs, Sparse, Storage, Uniform};
fn verify<S: Storage>(input: &Chunk) {
    let mut store = S::pack(input);
    for (i, &expected) in input.iter().enumerate() {
        assert_eq!(store.get(i), expected);
    }
    let changes = [(0, 11), (3, 14), (CELLS - 1, 1), (3, 7)];
    let mut expected = *input;
    for (i, id) in changes {
        expected[i] = id;
    }
    store.edit(&changes);
    for (i, &id) in expected.iter().enumerate() {
        assert_eq!(store.get(i), id);
    }
}

#[test]
fn every_voxel_and_batched_edit_survives_each_representation() {
    for k in [1, 2, 3, 4, 5, 8, 9, 16, 17, 33, 65, 129, 256] {
        let chunk = std::array::from_fn(|i| (i % k) as u8);
        verify::<Dense>(&chunk);
        verify::<Uniform>(&chunk);
        verify::<Palette>(&chunk);
        verify::<Sparse>(&chunk);
        verify::<Runs>(&chunk);
    }
}

#[test]
fn constant_air_has_no_sparse_records_or_palette_indices() {
    let air = [0; CELLS];
    assert_eq!(Dense::pack(&air).bytes(), 4096);
    assert_eq!(Uniform::pack(&air).bytes(), 1);
    assert_eq!(Sparse::pack(&air).bytes(), 0);
    assert_eq!(Palette::pack(&air).bytes(), 1);
    assert_eq!(Runs::pack(&air).bytes(), 3);
}

#[test]
fn adaptive_chooses_the_smallest_payload_and_reconsiders_after_a_batch() {
    use windkiln_terrain_bench::Adaptive;
    for chunk in [
        [0; CELLS],
        [1; CELLS],
        std::array::from_fn(|i| (i / 1024) as u8),
        std::array::from_fn(|i| (i % 2) as u8),
        std::array::from_fn(|i| i as u8),
        std::array::from_fn(|i| u8::from(i % 521 == 0)),
    ] {
        verify::<Adaptive>(&chunk);
        let expected = [
            Dense::pack(&chunk).bytes(),
            Palette::pack(&chunk).bytes(),
            Sparse::pack(&chunk).bytes(),
            Runs::pack(&chunk).bytes(),
        ]
        .into_iter()
        .min()
        .unwrap();
        assert_eq!(Adaptive::pack(&chunk).bytes(), expected);
    }
    let mut air = Adaptive::pack(&[0; CELLS]);
    air.edit(&[(0, 4)]);
    assert_eq!(air.bytes(), 3);
    air.edit(&[(0, 0)]);
    assert_eq!(air.bytes(), 0);
}

use windkiln_engine::*;

#[test]
fn neighboring_chunk_exports_reassemble_the_dense_world_after_edits() {
    let mut game = Game::new(42);
    for side in [15, 16, 31, 32, 47, 48] {
        game.set_block(side, side, side, CANVAS);
    }
    assert!(game.chunk([-1, 0, 0]).is_none());
    assert!(game.chunk([0, 4, 0]).is_none());
    for cy in 0..4 {
        for cz in 0..4 {
            for cx in 0..4 {
                let chunk = game.chunk([cx, cy, cz]).unwrap();
                assert_eq!(chunk.len(), 16 * 16 * 16);
                for (i, id) in chunk.into_iter().enumerate() {
                    let i = i as i32;
                    assert_eq!(
                        id,
                        game.block(16 * cx + i % 16, 16 * cy + i / 256, 16 * cz + (i / 16) % 16)
                    );
                }
            }
        }
    }
}

/// A fixed corpus gives the same generated inputs under native and WASM tools.
fn stream(seed: u32) -> impl Iterator<Item = u32> {
    std::iter::successors(Some(seed), |n| {
        Some(n.wrapping_mul(1664525).wrapping_add(1013904223))
    })
}

#[test]
fn arbitrary_inputs_resume_from_a_portable_save_with_identical_results() {
    for seed in [0, u32::MAX].into_iter().chain(stream(91).take(10)) {
        let mut game = Game::new(seed);
        let mut resumed = None;
        for (n, k) in stream(seed).take(200).enumerate() {
            let input = Input {
                forward: (k % 3) as f32 - 1.0,
                right: (k >> 4) as u8 as f32 / 127.5 - 1.0,
                pitch: (k >> 12) as u8 as f32 / 800.0 - 0.16,
                yaw: (k >> 20) as u8 as f32 / 900.0 - 0.14,
                select: k as u8 % 18,
                fly: k % 37 == 0,
                jump: k & 8 != 0,
                descend: k & 16 != 0,
                sprint: k & 32 != 0,
                remove: k % 11 == 0,
                place: k % 7 == 0,
                pick: k % 17 == 0,
                undo: k % 19 == 0,
                redo: k % 29 == 0,
                respawn: k % 113 == 0,
            };
            game.tick(input);
            if let Some(ref mut copy) = resumed {
                Game::tick(copy, input);
            }
            if n == 93 {
                resumed = Some(Game::load(&game.save()).unwrap());
            }
        }
        assert_eq!(game.save(), resumed.unwrap().save(), "seed {seed}");
    }
}

#[test]
fn truncated_damaged_and_oversized_files_are_rejected() {
    let data = Game::new(42).save();
    for n in [0, 1, 7, 8, 12, 20, data.len() / 2, data.len() - 1] {
        assert!(Game::load(&data[..n]).is_err());
    }
    for n in stream(17).take(64) {
        let mut corrupt = data.clone();
        corrupt[n as usize % data.len()] ^= 1;
        assert!(Game::load(&corrupt).is_err());
    }
    let mut huge = data;
    huge.resize(1024 * 1024, 0);
    assert!(Game::load(&huge).is_err());
}

#[test]
fn a_later_edit_by_another_builder_survives_local_undo() {
    let mut game = Game::new(0);
    game.player.pitch = 0.0;
    game.set_block(32, 29, 51, WOOD);
    game.tick(Input {
        remove: true,
        ..Input::default()
    });
    game.set_block(32, 29, 51, GLASS);
    game.tick(Input {
        undo: true,
        ..Input::default()
    });
    assert_eq!(game.block(32, 29, 51), GLASS);
}

#[test]
fn a_lamp_can_receive_wind_but_cannot_power_another_lamp() {
    let mut game = Game::new(0);
    for (y, material) in [TURBINE, COPPER, LAMP, LAMP].into_iter().enumerate() {
        game.set_block(2, 55 + y as i32, 3, material);
    }
    assert!(game.powered(2, 57, 3));
    assert!(!game.powered(2, 58, 3));
}

// Adversarial, checksummed WKIL v1 fixtures exercise the decoder past its
// transport integrity check. Field positions follow the on-disk v1 schema.
#[test]
fn valid_checksums_cannot_admit_bad_coordinates_runs_or_history() {
    let mut bytes = Game::new(42).save();
    bytes.truncate(bytes.len() - 8);
    let rejected = |mut body: Vec<u8>| {
        let mut sum = 14695981039346656037_u64;
        for &b in &body {
            sum ^= u64::from(b);
            sum = sum.wrapping_mul(1099511628211);
        }
        body.extend(sum.to_le_bytes());
        let err = Game::load(&body)
            .err()
            .expect("malformed save was accepted");
        assert!(!err.to_string().is_empty());
    };
    for offset in [23, 27, 31, 35, 39, 43, 44, 45, 46, 47, 50] {
        let mut malformed = bytes.clone();
        malformed[offset] = 0x7f;
        rejected(malformed);
    }
    let mut huge_stack = bytes.clone();
    huge_stack[46] = 255;
    rejected(huge_stack);
    for run in [[0, 0, 0], [255, 255, 16]] {
        let mut malformed = bytes.clone();
        malformed[48..51].copy_from_slice(&run);
        rejected(malformed);
    }
    for bad_edit in [
        [64, 0, 0, 1, 0],
        [0, 0, 0, 99, 1],
        [0, 0, 0, 1, 99],
        [0, 0, 0, 1, 1],
    ] {
        let mut malformed = bytes.clone();
        malformed[46] = 1;
        malformed.splice(47..47, bad_edit);
        rejected(malformed);
    }
    let mut many = bytes[..46].to_vec();
    for count in [80, 90] {
        many.push(count);
        for _ in 0..count {
            many.extend([1, 2, 3, 1, 0]);
        }
    }
    rejected(many);
    bytes.push(0);
    rejected(bytes);
    for err in [SaveError::Format, SaveError::Damage] {
        assert!(!err.to_string().is_empty());
    }
}

#[test]
fn the_history_limit_keeps_the_most_recent_edits() {
    let mut game = Game::new(0);
    game.player.pitch = 0.0;
    game.set_block(32, 29, 51, BRICK);
    for n in 0..130 {
        game.tick(Input {
            select: GLASS,
            place: n % 2 == 0,
            remove: n % 2 != 0,
            ..Input::default()
        });
    }
    let mut copy = Game::load(&game.save()).unwrap();
    for _ in 0..128 {
        copy.tick(Input {
            undo: true,
            ..Input::default()
        });
        assert!(copy.last_edit().is_some());
    }
    copy.tick(Input {
        undo: true,
        ..Input::default()
    });
    assert!(copy.last_edit().is_none());
}

#[test]
fn the_last_palette_material_can_be_placed_and_only_valid_materials_survive() {
    let mut game = Game::new(42);
    assert!(game.set_block(8, 60, 10, BLOSSOM));
    assert!(!game.set_block(8, 60, 10, BLOSSOM + 1));
    assert_eq!(game.block(8, 60, 10), BLOSSOM);
}

#[test]
fn wind_crosses_every_face_and_stops_at_a_removed_conductor() {
    let mut game = Game::new(42);
    assert!(game.set_block(8, 56, 10, TURBINE));
    for (x, y, z) in [
        (1, 0, 0),
        (-1, 0, 0),
        (0, 1, 0),
        (0, -1, 0),
        (0, 0, 1),
        (0, 0, -1),
    ] {
        let lamp = (8 + 2 * x, 56 + 2 * y, 10 + 2 * z);
        assert!(game.set_block(lamp.0, lamp.1, lamp.2, LAMP));
        assert!(game.set_block(8 + x, 56 + y, 10 + z, COPPER));
        assert!(game.powered(lamp.0, lamp.1, lamp.2));
        assert!(game.set_block(8 + x, 56 + y, 10 + z, AIR));
        assert!(!game.powered(lamp.0, lamp.1, lamp.2));
    }
}

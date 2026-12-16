use windkiln_engine::*;

#[test]
fn an_island_garden_is_seeded_and_the_player_has_a_safe_start() {
    let game = Game::new(42);
    assert_eq!(game.blocks(), Game::new(42).blocks());
    assert_ne!(game.blocks(), Game::new(99).blocks());
    assert_eq!(game.blocks().len(), 64 * 64 * 64);
    let [x, y, z] = game.player.position.map(|c| c.floor() as i32);
    assert_eq!(game.block(x, y - 1, z), GRASS);
    assert_eq!(game.block(x, y, z), AIR);
    assert_eq!(game.block(x, y + 1, z), AIR);
    assert_eq!(game.block(x, 0, z), AIR);
    for material in [WOOD, LEAVES, PLANK, BLOSSOM, WATER, TURBINE, COPPER, LAMP] {
        assert!(game.blocks().contains(&material));
    }
    assert_eq!(game.block(-1, 2, 3), AIR);
}

#[test]
fn restoring_the_link_lights_all_three_lamps_and_a_copper_loop_terminates() {
    let mut game = Game::new(42);
    assert_eq!(game.lit_lamps(), 0);
    let revision = game.revision();
    assert!(game.set_block(37, 25, 31, COPPER));
    assert_ne!(revision, game.revision());
    assert_eq!(game.lit_lamps(), 3);
    for x in 35..=38 {
        assert!(game.set_block(x, 25, 32, COPPER));
    }
    assert!(game.powered(35, 25, 32));
    assert!(!game.powered(34, 24, 31));
    assert!(!game.powered(-1, 0, 0));
    assert!(game.set_block(40, 32, 28, AIR));
    assert_eq!(game.lit_lamps(), 0);
    assert!(!game.set_block(i32::MAX, 0, 0, GRASS));
    assert!(!game.set_block(1, 1, 1, 255));
}

#[test]
fn the_crosshair_picks_the_nearest_exposed_face_in_reach() {
    let mut game = Game::new(42);
    game.player.pitch = 0.0;
    assert_eq!(game.direction(), [0.0, 0.0, -1.0]);
    assert!((game.eye()[1] - 29.62).abs() < 0.001);
    game.set_block(32, 29, 46, WOOD);
    assert!(game.target().is_none());
    game.set_block(32, 29, 49, BRICK);
    game.set_block(32, 29, 51, GLASS);
    let hit = game.target().unwrap();
    assert_eq!(hit.cell, [32, 29, 51]);
    assert_eq!(hit.block, GLASS);
    assert_eq!(hit.normal, [0, 0, 1]);
    assert_eq!(hit.distance, 2.5);
    game.player.yaw = std::f32::consts::FRAC_PI_2;
    game.set_block(36, 29, 54, WOOD);
    assert_eq!(game.target().unwrap().normal, [-1, 0, 0]);
    game.player.pitch = -1.55;
    assert_eq!(game.target().unwrap().cell, [32, 27, 54]);
}

#[test]
fn walking_stops_at_a_wall_but_flight_can_clear_it() {
    let mut game = Game::new(42);
    for y in 28..30 {
        game.set_block(32, y, 52, STONE);
    }
    for _ in 0..60 {
        game.tick(Input {
            forward: 1.0,
            ..Input::default()
        });
    }
    let [_, height, stop] = game.player.position;
    assert_eq!(height, 28.0);
    assert!((53.25..53.4).contains(&stop));
    game.tick(Input {
        fly: true,
        ..Input::default()
    });
    for _ in 0..24 {
        game.tick(Input {
            jump: true,
            ..Input::default()
        });
    }
    for _ in 0..30 {
        game.tick(Input {
            forward: 1.0,
            ..Input::default()
        });
    }
    assert!(game.player.position[2] < 52.0);
    assert!(game.player.position[1] > 30.0);
    assert!(game.player.flying);
    game.tick(Input {
        respawn: true,
        ..Input::default()
    });
    assert_eq!(game.player.position, Player::default().position);
    game.tick(Input {
        jump: true,
        ..Input::default()
    });
    assert!(game.player.position[1] > 28.0);
    assert_eq!(game.ticks, 117);
}

#[test]
fn placing_uses_the_near_face_and_history_restores_exact_blocks() {
    let mut game = Game::new(42);
    game.player.pitch = 0.0;
    game.set_block(32, 29, 51, BRICK);
    let initial = game.blocks().to_vec();
    game.tick(Input {
        select: GLASS,
        place: true,
        ..Input::default()
    });
    assert_eq!(game.block(32, 29, 52), GLASS);
    assert_eq!(game.last_edit().unwrap().cell, [32, 29, 52]);
    game.tick(Input {
        undo: true,
        ..Input::default()
    });
    assert_eq!(game.blocks(), initial);
    game.tick(Input {
        redo: true,
        ..Input::default()
    });
    assert_eq!(game.target().unwrap().block, GLASS);
    game.tick(Input {
        remove: true,
        ..Input::default()
    });
    game.tick(Input {
        pick: true,
        ..Input::default()
    });
    assert_eq!(game.player.selected, BRICK);
    assert!(game.last_edit().is_none());
    game.set_block(32, 29, 53, WOOD);
    game.tick(Input {
        place: true,
        ..Input::default()
    });
    assert_eq!(game.block(32, 29, 54), AIR);
}

#[test]
fn saving_mid_jump_preserves_the_future_history_and_wind_state() {
    let mut game = Game::new(42);
    game.set_block(37, 25, 31, COPPER);
    game.player.pitch = 0.0;
    game.set_block(32, 29, 50, WOOD);
    game.tick(Input {
        place: true,
        jump: true,
        select: BRICK,
        ..Input::default()
    });
    let bytes = game.save();
    assert!(bytes.len() < 64 * 1024);
    let mut loaded = Game::load(&bytes).unwrap();
    assert_eq!(loaded.save(), bytes);
    assert_eq!(game.hash(), loaded.hash());
    assert_eq!(loaded.lit_lamps(), 3);
    for n in 0..50 {
        let input = Input {
            undo: n == 0,
            ..Input::default()
        };
        game.tick(input);
        loaded.tick(input);
    }
    assert_eq!(loaded.block(32, 29, 51), AIR);
    assert_eq!(loaded.player.position[1], 28.0);
    assert_eq!(game.hash(), loaded.hash());
}

#[test]
fn replay_is_deterministic_across_different_frame_batch_sizes() {
    let mut first = Game::new(42);
    let mut second = Game::new(42);
    for tick in 0..600 {
        first.tick(replay_input(tick));
    }
    for _ in 0..100 {
        for _ in 0..6 {
            second.tick(replay_input(second.ticks));
        }
    }
    assert_eq!(first.ticks, 600);
    assert_ne!(first.player.position, Player::default().position);
    assert_eq!(first.hash(), second.hash());
}

#[test]
fn the_reference_route_can_solve_the_mill_by_playing_normally() {
    let mut game = Game::new(42);
    for tick in 0..335 {
        game.tick(replay_input(tick));
    }
    let hit = game.target();
    game.tick(replay_input(335));
    assert_eq!(game.lit_lamps(), 3, "{:?} {:?}", game.player, hit);
    for tick in 336..356 {
        game.tick(replay_input(tick));
    }
    assert_eq!(game.lit_lamps(), 0);
    for tick in 356..376 {
        game.tick(replay_input(tick));
    }
    assert_eq!(game.lit_lamps(), 3);
}

#[test]
fn the_palette_has_names_and_bad_ids_are_safe() {
    for id in 0..=BLOSSOM {
        assert_ne!(block_name(id), "Unknown");
    }
    assert_eq!(block_name(COPPER), "Copper");
    assert_eq!(block_name(255), "Unknown");
    let mut game = Game::new(42);
    assert!(game.set_block(0, 0, 0, TURBINE));
    assert!(!game.set_block(0, 0, 0, TURBINE));
    assert!(game.powered(0, 0, 0));
}

#[test]
fn falling_into_the_void_recovers_above_a_modified_spawn() {
    let mut game = Game::new(42);
    game.set_block(32, 28, 54, STONE);
    game.player.position = [0.5, 0.0, 0.5];
    for _ in 0..40 {
        game.tick(Input::default());
    }
    assert_eq!(game.player.position, [32.5, 29.0, 54.5]);
    game.set_block(32, 28, 54, AIR);
    game.set_block(32, 27, 54, AIR);
    game.tick(Input {
        respawn: true,
        ..Input::default()
    });
    assert!(game.player.flying);
}

#[test]
fn swimming_lifts_the_player_and_a_ceiling_stops_ascent() {
    let mut game = Game::new(42);
    game.set_block(32, 28, 54, WATER);
    game.set_block(32, 30, 54, STONE);
    game.tick(Input::default());
    for _ in 0..20 {
        game.tick(Input {
            jump: true,
            ..Input::default()
        });
    }
    assert!((28.15..=28.21).contains(&game.player.position[1]));
    game.set_block(33, 28, 54, WOOD);
    for _ in 0..20 {
        game.tick(Input {
            right: 1.0,
            ..Input::default()
        });
    }
    assert!((32.6..32.75).contains(&game.player.position[0]));
}

#[test]
fn a_long_replay_can_restart_the_route() {
    let mut game = Game::new(42);
    for n in 0..938 {
        game.tick(replay_input(n));
    }
    assert_eq!(game.lit_lamps(), 3);
}

use windkiln_engine::{AIR, Blueprints, COPPER, GLASS, Game, LAMP, STONE, TURBINE, WATER, WOOD};

#[test]
fn reversed_corners_rotate_a_snapshot_clockwise_including_empty_space() {
    let mut game = Game::new(42);
    let mut plans = Blueprints::default();
    assert_eq!(plans.dimensions(), None);
    let origin = [10, 50, 10];
    game.set_block(10, 50, 10, STONE);
    game.set_block(11, 50, 10, WOOD);
    game.set_block(10, 51, 12, GLASS);
    assert_eq!(plans.copy(&game, [11, 51, 12], origin).unwrap(), [2, 2, 3]);
    game.set_block(10, 50, 10, WOOD);
    assert_eq!(plans.rotate().unwrap(), [3, 2, 2]);
    assert_eq!(plans.dimensions(), Some([3, 2, 2]));
    game.set_block(20, 50, 20, WOOD);
    assert_eq!(plans.paste(&mut game, [20, 50, 20]).unwrap(), 4);
    assert_eq!(game.block(20, 50, 20), AIR);
    assert_eq!(game.block(22, 50, 20), STONE);
    assert_eq!(game.block(22, 50, 21), WOOD);
    assert_eq!(game.block(20, 51, 20), GLASS);
    for _ in 0..3 {
        plans.rotate().unwrap();
    }
    plans.paste(&mut game, [40, 50, 40]).unwrap();
    assert_eq!(game.block(40, 51, 42), GLASS);
    assert_eq!(game.block(41, 50, 40), WOOD);
}

#[test]
fn filling_and_undoing_even_the_largest_box_is_one_atomic_revision() {
    let mut game = Game::new(42);
    let mut plans = Blueprints::default();
    let before = game.save();
    let revision = game.revision();
    assert_eq!(
        plans
            .fill(&mut game, [0, 48, 0], [15, 63, 15], STONE)
            .unwrap(),
        4096
    );
    assert_eq!(game.revision(), revision + 1);
    assert!(plans.can_undo());
    let loaded = Game::load(&game.save()).unwrap();
    assert_eq!(loaded.block(15, 63, 15), STONE);
    assert_eq!(plans.undo(&mut game).unwrap(), 4096);
    assert_eq!(game.save(), before);
    assert!(!plans.can_undo());
}

#[test]
fn invalid_boxes_do_not_clip_or_change_the_world_or_the_last_copy() {
    let mut game = Game::new(42);
    let before = game.save();
    let mut b = Blueprints::default();
    assert!(b.paste(&mut game, [0; 3]).is_err());
    assert!(b.rotate().is_err());
    assert!(b.undo(&mut game).is_err());
    assert!(b.fill(&mut game, [0; 3], [0; 3], 255).is_err());
    assert!(b.fill(&mut game, [0, 55, 0], [3, 55, 3], AIR).is_err());
    b.copy(&game, [0; 3], [1; 3]).unwrap();
    assert!(b.copy(&game, [0; 3], [63; 3]).is_err());
    assert!(b.copy(&game, [0; 3], [i32::MAX; 3]).is_err());
    assert!(b.fill(&mut game, [-1; 3], [1; 3], WOOD).is_err());
    assert!(b.paste(&mut game, [i32::MIN; 3]).is_err());
    assert!(b.paste(&mut game, [62, 62, 63]).is_err());
    assert_eq!(b.dimensions(), Some([2; 3]));
    assert_eq!(before, game.save());
}

#[test]
fn player_collision_and_conflicting_edits_abort_the_whole_box() {
    let mut game = Game::new(42);
    let mut b = Blueprints::default();
    game.player.position = [4.5, 51., 4.5];
    let before = game.revision();
    assert!(b.fill(&mut game, [0, 51, 4], [4, 51, 4], STONE).is_err());
    assert_eq!(game.revision(), before);
    assert_eq!(game.block(0, 51, 4), AIR);
    b.fill(&mut game, [0, 51, 4], [4, 51, 4], WATER).unwrap();
    game.set_block(4, 51, 4, WOOD);
    assert!(b.undo(&mut game).is_err());
    assert_eq!(game.block(0, 51, 4), WATER);
    game.set_block(4, 51, 4, WATER);
    assert_eq!(b.undo(&mut game).unwrap(), 5);
    game.player.position = [5.5, 51., 4.5];
    b.fill(&mut game, [0, 51, 4], [4, 51, 4], STONE).unwrap();
    b.fill(&mut game, [0, 51, 4], [4, 51, 4], AIR).unwrap();
    game.player.position = [4.5, 51., 4.5];
    assert!(b.undo(&mut game).is_err());
    assert_eq!(game.block(0, 51, 4), AIR);
}

#[test]
fn undo_keeps_eight_batches_and_recomputes_lamp_power() {
    let mut game = Game::new(42);
    let mut b = Blueprints::default();
    game.set_block(0, 58, 1, TURBINE);
    game.set_block(10, 58, 1, LAMP);
    for x in 1..10 {
        b.fill(&mut game, [x, 58, 1], [x, 58, 1], COPPER).unwrap();
    }
    assert!(game.powered(10, 58, 1));
    for _ in 0..8 {
        b.undo(&mut game).unwrap();
    }
    assert!(!game.powered(10, 58, 1));
    assert_eq!(game.block(1, 58, 1), COPPER);
    assert!(!b.can_undo());
}

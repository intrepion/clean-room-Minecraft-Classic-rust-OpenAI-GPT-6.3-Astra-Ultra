use windkiln_engine::{Game, Input, replay_input};
use windkiln_online::challenge::Run;

#[test]
fn the_mill_repair_produces_one_complete_replay_and_freezes_at_the_finish() {
    let mut game = Game::new(42);
    let mut run = Run::default();
    for tick in 0..335 {
        assert!(!run.tick(&mut game, replay_input(tick)));
        assert!(!run.finished());
        assert!(run.replay().is_none());
    }
    assert!(run.tick(&mut game, replay_input(335)));
    assert!(run.finished());
    assert_eq!(game.lit_lamps(), 3);
    let bytes = run.replay().unwrap();
    assert_eq!(bytes.len(), 336 * 7);
    assert_eq!(&bytes[0..7], [127, 0, 0, 0, 0, 0, 0]);
    assert_eq!(&bytes[335 * 7..], [0, 0, 0, 0, 0, 0, 16]);
    let state = game.hash();
    assert!(!run.tick(&mut game, Input::default()));
    assert_eq!(state, game.hash());
}

#[test]
fn the_clock_stops_after_one_minute_and_the_challenge_locks_copper() {
    let mut game = Game::new(42);
    let mut run = Run::default();
    run.tick(
        &mut game,
        Input {
            select: 3,
            remove: true,
            ..Default::default()
        },
    );
    assert_eq!(game.player.selected, windkiln_engine::COPPER);
    for _ in 1..3600 {
        run.tick(&mut game, Input::default());
    }
    assert!(run.finished());
    assert!(run.replay().is_none());
    assert_eq!(game.ticks, 3600);
}

#[test]
fn misplaced_copper_ends_the_run_without_a_submission() {
    let mut game = Game::new(42);
    let mut run = Run::default();
    assert!(!run.tick(
        &mut game,
        Input {
            place: true,
            ..Default::default()
        }
    ));
    assert!(run.finished());
    assert!(run.replay().is_none());
    assert_eq!(game.ticks, 1);
}

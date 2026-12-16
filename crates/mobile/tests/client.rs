use windkiln_engine::Game;
use windkiln_mobile::*;

#[test]
fn native_handles_preserve_world_state_over_surface_loss_and_reject_stale_ids() {
    let id = wk_headless(42);
    assert_ne!(id, 0);
    let start = snapshot(id).unwrap();
    assert_eq!(Game::load(&start).unwrap().seed, 42);
    wk_action(id, 19);
    wk_action(id, 3);
    wk_move(id, 1., 0., 0., false, false);
    wk_frame(id, 1. / 60.);
    let next = snapshot(id).unwrap();
    let game = Game::load(&next).unwrap();
    assert!(game.player.flying);
    assert_eq!(game.player.selected, 3);
    assert!(game.player.position[2] < 54.5);
    wk_destroy(id);
    assert!(snapshot(id).is_none());
    let fresh = wk_headless(7);
    assert_ne!(id, fresh);
    assert!(restore(fresh, &next));
    assert!(!restore(fresh, b"broken"));
    assert_eq!(snapshot(fresh).unwrap(), next);
    wk_destroy(fresh);
}

#[test]
fn host_buffers_are_all_or_nothing_and_ticks_are_bounded() {
    let id = wk_headless(10);
    let mut data = snapshot(id).unwrap();
    let original = data.clone();
    wk_look(id, 0.1, 0.);
    wk_frame(id, 1000.);
    wk_frame(id, f32::NAN);
    wk_action(id, 500);
    assert_eq!(Game::load(&snapshot(id).unwrap()).unwrap().ticks, 7);
    // SAFETY: data is owned and borrowed only during calls.
    unsafe {
        let n = wk_save(id, std::ptr::null_mut(), 0);
        assert_eq!(wk_save(id, data.as_mut_ptr(), 10), n);
        assert_eq!(data, original);
        assert!(!wk_load(id, std::ptr::null(), 0));
        assert!(wk_load(id, data.as_ptr(), data.len() as u32));
        let mut copy = vec![0u8; original.len()];
        assert_eq!(
            wk_save(id, copy.as_mut_ptr(), copy.len() as u32),
            copy.len() as u32
        );
        assert_eq!(copy, original);
        wk_destroy(id);
        assert_eq!(wk_save(id, std::ptr::null_mut(), 0), 0);
    }
}

#[test]
fn status_and_touch_actions_track_the_restored_player() {
    let id = wk_headless(42);
    let saved = snapshot(id).unwrap();
    assert_eq!(wk_selected(id), 10);
    assert!(!wk_flying(id));
    assert_eq!(wk_lamps(id), 0);
    for command in [1, 17, 18, 19, 21, 22] {
        wk_action(id, command);
    }
    assert!(wk_flying(id));
    assert_eq!(wk_selected(id), 1);
    wk_action(id, 20);
    assert!(!wk_flying(id));
    assert!(restore(id, &saved));
    assert_eq!(wk_selected(id), 10);
    wk_destroy(id);
    assert_eq!(wk_selected(id), 0);
}

#[test]
fn mobile_jump_and_oversized_foreign_input() {
    let id = wk_headless(42);
    wk_move(id, 0., 0., 0., true, false);
    wk_frame(id, 1. / 60.);
    let before = snapshot(id).unwrap();
    let excessive = vec![0u8; 1024 * 1024 + 1];
    // SAFETY: The complete immutable buffer stays alive throughout the call.
    assert!(!unsafe { wk_load(id, excessive.as_ptr(), excessive.len() as u32) });
    assert_eq!(snapshot(id).unwrap(), before);
    wk_destroy(id);
}

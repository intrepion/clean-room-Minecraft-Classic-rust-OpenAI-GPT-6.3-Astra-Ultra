use windkiln_desktop::{Desktop, Menu};

#[test]
fn title_and_pause_leave_the_world_still() {
    let mut desktop = Desktop::new(42, None);
    assert_eq!(desktop.menu, Menu::Title);
    desktop.step(0.1);
    assert_eq!(desktop.game.ticks, 0);
    desktop.toggle_menu();
    desktop.step(0.05);
    assert_eq!(desktop.game.ticks, 3);
    desktop.toggle_menu();
    desktop.step(0.1);
    assert_eq!(desktop.menu, Menu::Paused);
    assert_eq!(desktop.game.ticks, 3);
}

#[test]
fn replay_advances_exactly_one_tick_per_frame_without_menu_or_external_input() {
    let mut app = Desktop::new(42, Some(2));
    app.input.fly = true;
    app.step(0.0);
    assert_eq!(app.menu, Menu::Playing);
    assert_eq!(app.game.ticks, 1);
    assert!(!app.game.player.flying);
    app.step(0.15);
    assert_eq!(app.game.ticks, 2);
    assert!(app.finished());
}

#[test]
fn holding_forward_keeps_moving_but_toggling_flight_happens_once() {
    let mut app = Desktop::new(42, None);
    app.toggle_menu();
    app.input.fly = true;
    app.input.forward = 1.;
    app.step(0.04);
    assert!(app.game.player.flying);
    let once = app.game.player.position[2];
    app.step(0.04);
    assert!(app.game.player.position[2] < once);
    assert!(app.game.player.flying);
}

#[test]
fn palette_assigns_a_material_to_the_active_slot_and_wraps_wheel_input() {
    let mut app = Desktop::new(42, None);
    app.toggle_menu();
    app.scroll(1);
    assert_eq!(app.slot, 0);
    app.choose(16);
    app.step(0.02);
    assert_eq!(app.game.player.selected, 16);
    app.scroll(-1);
    app.step(0.02);
    assert_eq!(app.game.player.selected, 10);
    assert_eq!(app.hotbar[0], 16);
}

#[test]
fn pause_menu_has_distinct_clickable_actions() {
    use windkiln_desktop::Action;
    let mut app = Desktop::new(42, None);
    app.toggle_menu();
    app.toggle_menu();
    let size = [1024, 720];
    let buttons = app.buttons(size);
    for action in [Action::Play, Action::Save, Action::Load, Action::Quit] {
        let [x, y, w, h] = buttons
            .iter()
            .find(|button| button.action == action)
            .unwrap()
            .rect;
        assert_eq!(app.click(size, [x + w / 2., y + h / 2.]), Some(action));
    }
    assert!(app.click(size, [0., 0.]).is_none());
}

#[test]
fn benchmark_flags_match_the_reference_replay() {
    let mut app = Desktop::from_args(["--seed", "42", "--ticks", "600"]).unwrap();
    while !app.finished() {
        app.step(0.0);
    }
    assert_eq!(app.digest(), "seed=42 ticks=600 hash=b9cdc4ad853cd39b");
}

#[test]
fn toolbox_panel_contains_all_interactive_targets_after_resize() {
    let mut app = Desktop::new(42, None);
    for menu in [Menu::Title, Menu::Paused, Menu::Palette] {
        app.menu = menu;
        for size in [[560, 360], [1280, 720], [1920, 1080]] {
            let panel = app.panel(size);
            let [width, height] = panel.size.map(|v| v as f32);
            let [left, top] = panel.origin.map(|v| v as f32);
            assert!(
                left >= 0.
                    && top >= 0.
                    && width + left <= size[0] as f32
                    && height + top <= size[1] as f32
            );
            for button in app.buttons(size) {
                let [x, y, w, h] = button.rect;
                assert!(x >= left && x + w <= left + width && y >= top && y + h <= top + height);
            }
        }
    }
}

//! Shared conformance tests for the four bitmap overlays.
use windkiln_desktop::{Desktop, Menu, Overlay};

pub fn check_panel(ui: &mut impl Overlay) {
    let mut app = Desktop::new(42, None);
    let snapshot = app.game.save();
    let mut hud = Vec::new();
    for size in [[1280, 720], [640, 480]] {
        for menu in [Menu::Title, Menu::Playing, Menu::Paused, Menu::Palette] {
            app.menu = menu;
            let layout = app.panel(size);
            hud.clear();
            ui.paint(&app, size, &mut hud);
            let first = ui.bitmap().unwrap().pixels.to_vec();
            hud.clear();
            ui.paint(&app, size, &mut hud);
            let cached = ui.bitmap().unwrap();
            assert_eq!(cached.size, layout.size);
            assert_eq!(cached.origin, layout.origin);
            assert_eq!(first.len(), (layout.size[0] * layout.size[1] * 4) as usize);
            assert!(
                cached.pixels == first,
                "repainting changed the visible panel"
            );
            assert!(first.chunks_exact(4).any(|p| p[3] > 0));
        }
    }
    assert_eq!(app.game.save(), snapshot);
}

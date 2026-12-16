use windkiln_desktop::{Desktop, Face, Overlay, default_hud, default_menu, run};

struct PixelUi;
impl Overlay for PixelUi {
    fn paint(&mut self, state: &Desktop, size: [u32; 2], hud: &mut Vec<Face>) {
        default_hud(state, size, hud);
        default_menu(state, size, hud);
    }
}

fn main() -> Result<(), String> {
    run(PixelUi)
}

#[test]
fn the_native_interface_paints_each_screen_without_advancing_the_world() {
    use windkiln_desktop::Menu;
    let mut state = Desktop::new(42, None);
    let mut ui = PixelUi;
    let original = state.game.save();
    let size = [1280, 720];
    assert!(ui.menus());
    for menu in [Menu::Title, Menu::Playing, Menu::Palette, Menu::Paused] {
        state.menu = menu;
        let mut hud = Vec::new();
        ui.paint(&state, size, &mut hud);
        assert!(!hud.is_empty());
        assert!(ui.bitmap().is_none());
        assert_eq!(state.game.save(), original);
    }
}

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

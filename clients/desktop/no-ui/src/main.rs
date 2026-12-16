//! Same winit window, GPU and controls as the other clients, with no HUD draws.
use windkiln_desktop::{Desktop, Face, Overlay, run};
struct Bare;
impl Overlay for Bare {
    fn paint(&mut self, _: &Desktop, _: [u32; 2], _: &mut Vec<Face>) {}
    fn menus(&self) -> bool {
        false
    }
}
fn main() -> Result<(), String> {
    run(Bare)
}

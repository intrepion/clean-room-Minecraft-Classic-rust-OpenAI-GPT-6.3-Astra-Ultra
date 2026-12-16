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

#[test]
fn the_baseline_never_paints_controls_or_intercepts_input() {
    let mut baseline = Bare;
    assert!(!baseline.menus());
    let mut geometry = Vec::new();
    for ticks in [None, Some(600)] {
        baseline.paint(&Desktop::new(42, ticks), [1280, 720], &mut geometry);
        assert!(geometry.is_empty());
        assert!(baseline.bitmap().is_none());
    }
}

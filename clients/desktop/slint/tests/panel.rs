#[path = "../../check_panel.rs"]
mod contract;
use windkiln_desktop::{Desktop, Menu, Overlay};
use windkiln_slint::SlintPanel;

#[test]
fn menu_and_play_status_match_the_shared_hit_regions() {
    let mut ui = SlintPanel::create().unwrap();
    contract::check_panel(&mut ui);
    let mut app = Desktop::new(42, None);
    for menu in [Menu::Title, Menu::Playing, Menu::Palette, Menu::Paused] {
        app.menu = menu;
        let size = [1280, 720];
        let spec = app.panel(size);
        ui.paint(&app, size, &mut vec![]);
        let image = ui.bitmap().unwrap();
        assert_eq!(image.size, spec.size);
        assert_eq!(image.origin, spec.origin);
        assert_eq!(
            image.pixels.len(),
            spec.size[0] as usize * spec.size[1] as usize * 4
        );
        assert!(
            image
                .pixels
                .as_chunks::<4>()
                .0
                .iter()
                .any(|p| p[0] > 230 && p[1] > 220 && p[3] == 255)
        );
        for button in spec.buttons {
            let [x, y, _, h] = button.rect;
            let left = x as usize - spec.origin[0] as usize + 12;
            let row = (y + h / 2.) as usize - spec.origin[1] as usize;
            let index = (row * image.size[0] as usize + left) * 4;
            assert_ne!(&image.pixels[index..index + 4], &[32, 59, 71, 255]);
        }
    }
}

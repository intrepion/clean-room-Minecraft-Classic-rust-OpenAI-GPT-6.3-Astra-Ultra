//! Iced owns the widget tree and text layout. Only the compact UI panel is
//! rendered in software and composited over the wgpu scene.
use iced_renderer::Renderer;
use iced_runtime::user_interface::{Cache, UserInterface};
use iced_tiny_skia::{
    core::{Color, Font, Length, Pixels, Rectangle, Size, Theme, border, mouse},
    graphics::Viewport,
};
use iced_widget::{Stack, container, pin, text};
use windkiln_desktop::{
    Action, BLOCK_COLORS, Bitmap, Desktop, Face, Overlay, PanelLayout, default_hud, run,
};

const INK: Color = Color::from_rgb8(32, 59, 71);
const PAPER: Color = Color::from_rgb8(255, 245, 216);
const MINT: Color = Color::from_rgb8(52, 200, 170);

struct Iced {
    renderer: Renderer,
    previous: Option<PanelLayout>,
    cache: Cache,
    pixels: Vec<u8>,
}

fn widgets(panel: &PanelLayout) -> Stack<'_, (), Theme, Renderer> {
    let [ox, oy] = panel.origin.map(|v| v as f32);
    let [width, height] = panel.size.map(|v| v as f32);
    let title_height = panel.buttons.first().map_or(height, |b| b.rect[1] - oy);
    let font = if panel.buttons.is_empty() {
        panel.font
    } else {
        panel.font * 1.5
    };
    let heading = text(panel.title.as_str())
        .size(font)
        .color(PAPER)
        .width(width)
        .height(title_height)
        .center();
    let mut stack = Stack::new()
        .width(Length::Fill)
        .height(Length::Fill)
        .push(heading);
    for button in &panel.buttons {
        let [x, y, w, h] = button.rect;
        let bg = if button.action == Action::Play {
            MINT
        } else {
            PAPER
        };
        let label = text(button.text)
            .size(panel.font)
            .color(INK)
            .width(w)
            .height(h)
            .center();
        let card =
            container(label).style(move |_| container::background(bg).border(border::rounded(8)));
        stack = stack.push(pin(card).x(x - ox).y(y - oy));
        if let Action::Choose(id) = button.action {
            let [_, r, g, b] = BLOCK_COLORS[id as usize - 1].to_be_bytes();
            let swatch = container(text(""))
                .width(w * 0.58)
                .height(h * 0.12)
                .style(move |_| {
                    container::background(Color::from_rgb8(r, g, b)).border(border::rounded(3))
                });
            stack = stack.push(pin(swatch).x(x - ox + 0.21 * w).y(y - oy + 0.70 * h));
        }
    }
    stack
}

impl Iced {
    fn new() -> Self {
        Self {
            renderer: Renderer::new(Font::DEFAULT, Pixels(16.)),
            previous: None,
            cache: Cache::new(),
            pixels: Vec::new(),
        }
    }

    fn compose(&mut self, panel: PanelLayout) {
        if self.previous.as_ref() == Some(&panel) {
            return;
        }
        let [width, height] = panel.size;
        let viewport = Viewport::with_physical_size(Size::new(width, height), 1.);
        let bounds = viewport.logical_size();
        let mut ui = UserInterface::build(
            widgets(&panel),
            bounds,
            std::mem::take(&mut self.cache),
            &mut self.renderer,
        );
        ui.draw(
            &mut self.renderer,
            &Theme::Light,
            &Default::default(),
            mouse::Cursor::Unavailable,
        );
        self.cache = ui.into_cache();
        let mut image = tiny_skia::Pixmap::new(width, height).expect("nonempty panel");
        let mut mask = tiny_skia::Mask::new(width, height).expect("nonempty clip mask");
        self.renderer.draw(
            &mut image.as_mut(),
            &mut mask,
            &viewport,
            &[Rectangle::with_size(bounds)],
            INK,
        );
        self.pixels = image.take();
        self.previous = Some(panel);
    }
}

impl Overlay for Iced {
    fn paint(&mut self, state: &Desktop, size: [u32; 2], hud: &mut Vec<Face>) {
        default_hud(state, size, hud);
        self.compose(state.panel(size));
    }
    fn bitmap(&self) -> Option<Bitmap<'_>> {
        let panel = self.previous.as_ref()?;
        Some(Bitmap {
            origin: panel.origin,
            size: panel.size,
            pixels: &self.pixels,
        })
    }
}
fn main() -> Result<(), String> {
    run(Iced::new())
}

#[cfg(test)]
mod tests {
    use super::*;
    use windkiln_desktop::{Desktop, Overlay};

    #[test]
    fn moving_to_a_different_cell_refreshes_the_readout() {
        let mut overlay = Iced::new();
        let mut state = Desktop::new(42, Some(60));
        overlay.paint(&state, [1024, 768], &mut vec![]);
        let start = overlay.bitmap().unwrap().pixels.to_vec();
        for _ in 0..60 {
            state.step(0.);
        }
        overlay.paint(&state, [1024, 768], &mut vec![]);
        assert!(overlay.bitmap().unwrap().pixels != start);
    }
}

#[cfg(test)]
#[path = "../../check_panel.rs"]
mod contract;

#[test]
fn panels_follow_screen_changes_and_reuse_unchanged_pixels() {
    contract::check_panel(&mut Iced::new());
}

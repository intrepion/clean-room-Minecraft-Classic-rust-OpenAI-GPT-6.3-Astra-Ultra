//! GPUI paints the menu and the live readout offscreen. Only that small
//! rectangle crosses the GPU boundary, never the 3D scene.
use gpui::{
    Context, FontWeight, HeadlessAppContext, Window, WindowHandle, div, prelude::*, px, rgb, size,
};
use gpui_renderer_wgpu::{CosmicTextSystem, WgpuHeadlessRenderer};
use std::sync::Arc;
use windkiln_desktop::{Action, Bitmap, Button, Desktop, Face, Overlay, default_hud, run};

struct Panel {
    title: String,
    buttons: Vec<Button>,
    offset: [i32; 2],
    font: f32,
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mut root = div()
            .size_full()
            .relative()
            .bg(rgb(0x203b47))
            .font_family("sans-serif")
            .text_color(rgb(0xfff5d8))
            .font_weight(FontWeight::BOLD);
        if self.buttons.is_empty() {
            return root
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(self.font))
                .child(self.title.clone());
        }
        let [ox, oy] = self.offset.map(|v| v as f32);
        root = root.child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .w_full()
                .h(px(self.buttons[0].rect[1] - oy))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(self.font * 1.5))
                .child(self.title.clone()),
        );
        for button in &self.buttons {
            let [x, y, w, h] = button.rect;
            let fill = if button.action == Action::Play {
                0x34c8aa
            } else {
                0xfff5d8
            };
            let mut item = div()
                .absolute()
                .left(px(x - ox))
                .top(px(y - oy))
                .w(px(w))
                .h(px(h))
                .bg(rgb(fill))
                .rounded_lg()
                .text_color(rgb(0x203b47))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .text_size(px(self.font));
            if let Action::Choose(id) = button.action {
                let swatch = windkiln_desktop::BLOCK_COLORS[usize::from(id) - 1];
                item = item.child(
                    div()
                        .w(px(h * 0.46))
                        .h(px(h * 0.4))
                        .bg(rgb(swatch))
                        .rounded_md(),
                );
            }
            root = root.child(item.child(button.text));
        }
        root
    }
}

struct Gpui {
    context: HeadlessAppContext,
    window: WindowHandle<Panel>,
    pixels: Vec<u8>,
    size: [u32; 2],
    offset: [i32; 2],
    previous: Option<windkiln_desktop::PanelLayout>,
}

impl Gpui {
    fn new() -> Result<Self, String> {
        // GPUI exposes this offscreen backend under its test-support feature.
        let mut context = HeadlessAppContext::with_platform(
            Arc::new(CosmicTextSystem::new("sans-serif")),
            Arc::new(()),
            || Ok(Some(Box::new(WgpuHeadlessRenderer::new()?))),
        );
        let window = context
            .open_window(size(px(320.), px(60.)), |_, cx| {
                cx.new(|_| Panel {
                    title: String::new(),
                    buttons: Vec::new(),
                    offset: [0; 2],
                    font: 16.,
                })
            })
            .map_err(|e| e.to_string())?;
        // The shared layout is already expressed in physical pixels.
        context.simulate_window_scale_factor_change(window.into(), 1.);
        Ok(Self {
            context,
            window,
            pixels: Vec::new(),
            size: [0; 2],
            offset: [0; 2],
            previous: None,
        })
    }

    fn compose(&mut self, app: &Desktop, viewport: [u32; 2]) -> Result<(), String> {
        let layout = app.panel(viewport);
        if self.previous.as_ref() == Some(&layout) {
            return Ok(());
        }
        let [width, height] = layout.size.map(|v| v as f32);
        self.window
            .update(&mut self.context, |panel, window, cx| {
                *panel = Panel {
                    title: layout.title.clone(),
                    buttons: layout.buttons.clone(),
                    offset: layout.origin,
                    font: layout.font,
                };
                window.resize(size(px(width), px(height)));
                // The offscreen platform does not dispatch native resize events.
                window.bounds_changed(cx);
                cx.notify();
            })
            .map_err(|e| e.to_string())?;
        self.context
            .update_window(self.window.into(), |_, window, cx| {
                window.draw(cx).clear(cx)
            })
            .map_err(|e| e.to_string())?;
        let image = self
            .context
            .capture_screenshot(self.window.into())
            .map_err(|e| e.to_string())?;
        self.size = [image.width(), image.height()];
        self.pixels = image.into_raw();
        self.offset = layout.origin;
        self.previous = Some(layout);
        Ok(())
    }
}

impl Overlay for Gpui {
    fn paint(&mut self, state: &Desktop, size: [u32; 2], hud: &mut Vec<Face>) {
        default_hud(state, size, hud);
        self.compose(state, size)
            .expect("GPUI could not draw the overlay");
    }

    fn bitmap(&self) -> Option<Bitmap<'_>> {
        Some(Bitmap {
            size: self.size,
            origin: self.offset,
            pixels: &self.pixels,
        })
    }
}
fn main() -> Result<(), String> {
    run(Gpui::new()?)
}

#[test]
#[ignore = "requires a wgpu adapter and host fonts"]
fn all_palette_buttons_are_painted_at_their_click_destinations() {
    use windkiln_desktop::Menu;
    let mut view = Gpui::new().unwrap();
    let mut state = Desktop::new(42, None);
    view.paint(&state, [800, 600], &mut vec![]);
    assert_eq!(view.bitmap().unwrap().size, state.panel([800, 600]).size);
    state.menu = Menu::Palette;
    let size = [1280, 720];
    view.paint(&state, size, &mut vec![]);
    let bitmap = view.bitmap().unwrap();
    assert_eq!(bitmap.size, state.panel(size).size);
    for button in state.buttons(size) {
        let [x, y, w, h] = button.rect;
        let column = (x + w * 0.15) as i32 - bitmap.origin[0];
        let row = (y + h * 0.25) as i32 - bitmap.origin[1];
        let offset = 4 * (row as usize * bitmap.size[0] as usize + column as usize);
        let texel = &bitmap.pixels[offset..offset + 4];
        assert!(
            texel[0] > 200 && texel[1] > 200,
            "{} background is missing ({texel:?})",
            button.text
        );
    }
}

#[cfg(test)]
#[path = "../../check_panel.rs"]
mod contract;

#[test]
#[ignore = "requires a wgpu adapter and host fonts"]
fn panels_follow_screen_changes_and_reuse_unchanged_pixels() {
    contract::check_panel(&mut Gpui::new().unwrap());
}

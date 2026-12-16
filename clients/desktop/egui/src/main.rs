//! egui's native wgpu adapter currently uses a different major version.
//! Rasterize its small tessellated panel locally, keeping one game GPU device.
use egui::{
    Align2, Color32, ColorImage, Context, FontId, Pos2, RawInput, Rect, Vec2,
    epaint::{Primitive, Vertex},
    pos2, vec2,
};
use windkiln_desktop::{
    Action, BLOCK_COLORS, Bitmap, Desktop, Face, Overlay, PanelLayout, default_hud, run,
};

#[derive(Default)]
struct Egui {
    context: Context,
    atlas: Option<ColorImage>,
    previous: Option<PanelLayout>,
    pixels: Vec<u8>,
}

fn cross(a: Vec2, b: Vec2) -> f32 {
    a.x * b.y - a.y * b.x
}

/// Sample the font atlas (white for non-text shapes) and blend premultiplied sRGBA.
fn triangle(
    pixels: &mut [u8],
    stride: usize,
    atlas: &ColorImage,
    clip: Rect,
    [a, b, c]: [Vertex; 3],
) {
    let area = cross(b.pos - a.pos, c.pos - a.pos);
    if area.abs() < 0.00001 {
        return;
    }
    let bounds = clip.intersect(Rect::from_points(&[a.pos, b.pos, c.pos]));
    for y in bounds.min.y.floor() as usize..bounds.max.y.ceil() as usize {
        for x in bounds.min.x.floor() as usize..bounds.max.x.ceil() as usize {
            let p = pos2(x as f32 + 0.5, y as f32 + 0.5);
            let w0 = cross(b.pos - p, c.pos - p) / area;
            let w1 = cross(c.pos - p, a.pos - p) / area;
            let w2 = 1. - w0 - w1;
            if w0.min(w1).min(w2) < -0.00001 {
                continue;
            }
            let uv = a.uv.to_vec2() * w0 + b.uv.to_vec2() * w1 + c.uv.to_vec2() * w2;
            let tx = ((uv.x * atlas.width() as f32) as usize).min(atlas.width() - 1);
            let ty = ((uv.y * atlas.height() as f32) as usize).min(atlas.height() - 1);
            let sample = atlas[(tx, ty)];
            let tint = |channel: usize| {
                let vertex = a.color[channel] as f32 * w0
                    + b.color[channel] as f32 * w1
                    + c.color[channel] as f32 * w2;
                sample[channel] as f32 * vertex / 255.
            };
            let start = (y * stride + x) * 4;
            let inverse = 1. - tint(3) / 255.;
            for (i, old) in pixels[start..start + 4].iter_mut().enumerate() {
                *old = (tint(i) + inverse * f32::from(*old)).round() as u8;
            }
        }
    }
}

impl Egui {
    fn compose(&mut self, panel: PanelLayout) {
        if self.previous.as_ref() == Some(&panel) {
            return;
        }
        let [width, height] = panel.size.map(|i| i as f32);
        let bounds = Rect::from_min_size(Pos2::ZERO, vec2(width, height));
        let [ox, oy] = panel.origin.map(|i| i as f32);
        let ink = Color32::from_rgb(32, 59, 71);
        let mint = Color32::from_rgb(52, 200, 170);
        let paper = Color32::from_rgb(255, 245, 216);
        let mut output = self.context.run_ui(
            RawInput {
                screen_rect: Some(bounds),
                ..Default::default()
            },
            |ui| {
                let painter = ui.painter();
                painter.rect_filled(bounds, 8, ink);
                let title_height = panel.buttons.first().map_or(height, |b| b.rect[1] - oy);
                let font = if panel.buttons.is_empty() {
                    panel.font
                } else {
                    panel.font * 1.5
                };
                painter.text(
                    pos2(width * 0.5, title_height * 0.5),
                    Align2::CENTER_CENTER,
                    &panel.title,
                    FontId::proportional(font),
                    paper,
                );
                for b in &panel.buttons {
                    let [x, y, w, h] = b.rect;
                    let rect = Rect::from_min_size(pos2(x - ox, y - oy), vec2(w, h));
                    painter.rect_filled(
                        rect,
                        7,
                        if b.action == Action::Play {
                            mint
                        } else {
                            paper
                        },
                    );
                    let mut center = rect.center();
                    if let Action::Choose(id) = b.action {
                        let [_, r, g, b] = BLOCK_COLORS[id as usize - 1].to_be_bytes();
                        let swatch = Rect::from_center_size(
                            center - vec2(0., 0.13 * h),
                            Vec2::splat(0.42 * h),
                        );
                        painter.rect_filled(swatch, 3, Color32::from_rgb(r, g, b));
                        center.y += 0.27 * h;
                    }
                    painter.text(
                        center,
                        Align2::CENTER_CENTER,
                        b.text,
                        FontId::proportional(panel.font),
                        ink,
                    );
                }
            },
        );
        // Only the built-in font texture is used here. On change take one full
        // copy from egui, which already applied all partial atlas updates.
        if !output.textures_delta.is_empty() {
            self.atlas = Some(self.context.fonts(|fonts| fonts.image()));
            output.textures_delta.clear();
        }
        let atlas = self
            .atlas
            .as_ref()
            .expect("egui must initialize its font atlas");
        self.pixels.clear();
        self.pixels
            .resize(panel.size[0] as usize * panel.size[1] as usize * 4, 0);
        for command in self
            .context
            .tessellate(output.shapes, output.pixels_per_point)
        {
            let Primitive::Mesh(mesh) = command.primitive else {
                continue;
            };
            for tri in mesh.indices.as_chunks::<3>().0 {
                let vertices = tri.map(|index| mesh.vertices[index as usize]);
                triangle(
                    &mut self.pixels,
                    width as usize,
                    atlas,
                    command.clip_rect.intersect(bounds),
                    vertices,
                );
            }
        }
        self.previous = Some(panel);
    }
}

impl Overlay for Egui {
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
    run(Egui::default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use windkiln_desktop::{Desktop, Overlay};

    #[test]
    fn title_has_a_painted_play_button_over_its_click_target() {
        let mut overlay = Egui::default();
        let state = Desktop::new(42, None);
        let size = [1280, 720];
        overlay.paint(&state, size, &mut vec![]);
        let image = overlay.bitmap().unwrap();
        let [x, y, w, h] = state.buttons(size)[0].rect;
        let row = (y + h * 0.5) as i32 - image.origin[1];
        let col = (x + w * 0.2) as i32 - image.origin[0];
        let i = (row as usize * image.size[0] as usize + col as usize) * 4;
        assert_eq!(&image.pixels[i..i + 4], &[52, 200, 170, 255]);
    }
}

#[cfg(test)]
#[path = "../../check_panel.rs"]
mod contract;

#[test]
fn panels_follow_screen_changes_and_reuse_unchanged_pixels() {
    contract::check_panel(&mut Egui::default());
}

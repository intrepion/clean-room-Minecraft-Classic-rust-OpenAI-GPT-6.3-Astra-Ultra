//! Render a Slint component into the same wgpu game surface as the other clients.
use slint::{
    ComponentHandle, ModelRc, PhysicalSize, VecModel,
    platform::{
        self,
        software_renderer::{MinimalSoftwareWindow, PremultipliedRgbaColor, RepaintBufferType},
    },
};
use std::rc::Rc;
use windkiln_desktop::{Action, Bitmap, Desktop, Face, Overlay, PanelLayout, default_hud};

slint::slint! {
    #[edition = "1.19"]
    export struct ItemView {
        label: string, left: float, top: float, width: float, height: float, primary: bool
    }
    export component Panel inherits Window {
        in property <string> heading;
        in property <float> font;
        in property <float> header;
        in property <[ItemView]> items;
        background: #203b47;
        Text {
            height: root.header * 1px;
            width: parent.width;
            text: root.heading;
            color: #fff5d8;
            font-size: root.font * 1px * (root.items.length == 0 ? 1 : 1.5);
            font-weight: 800;
            horizontal-alignment: center;
            vertical-alignment: center;
        }
        for item in root.items : Rectangle {
            x: item.left * 1px; y: item.top * 1px;
            width: item.width * 1px; height: item.height * 1px;
            border-radius: 8px;
            background: item.primary ? #34c8aa : #fff5d8;
            Text {
                text: item.label;
                color: #203b47;
                font-size: root.font * 1px;
                font-weight: 700;
                horizontal-alignment: center;
                vertical-alignment: center;
            }
        }
    }
}

struct Offscreen(Rc<MinimalSoftwareWindow>);
impl platform::Platform for Offscreen {
    fn create_window_adapter(
        &self,
    ) -> Result<Rc<dyn platform::WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

pub struct SlintPanel {
    component: Panel,
    window: Rc<MinimalSoftwareWindow>,
    pixels: Vec<PremultipliedRgbaColor>,
    layout: Option<PanelLayout>,
}

impl SlintPanel {
    pub fn create() -> Result<Self, String> {
        let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Offscreen(window.clone()))).map_err(|e| e.to_string())?;
        let component = Panel::new().map_err(|e| e.to_string())?;
        component.show().map_err(|e| e.to_string())?;
        Ok(Self {
            component,
            window,
            layout: None,
            pixels: Vec::new(),
        })
    }
}
impl Overlay for SlintPanel {
    fn paint(&mut self, state: &Desktop, size: [u32; 2], hud: &mut Vec<Face>) {
        default_hud(state, size, hud);
        let layout = state.panel(size);
        if self.layout.as_ref() == Some(&layout) {
            return;
        }
        let [w, h] = layout.size;
        let [ox, oy] = layout.origin.map(|n| n as f32);
        let items = layout
            .buttons
            .iter()
            .map(|b| {
                let [x, y, width, height] = b.rect;
                ItemView {
                    label: b.text.into(),
                    left: x - ox,
                    top: y - oy,
                    width,
                    height,
                    primary: b.action == Action::Play,
                }
            })
            .collect::<Vec<_>>();
        self.component.set_heading(layout.title.as_str().into());
        self.component.set_font(layout.font);
        self.component
            .set_header(items.first().map_or(h as f32, |i| i.top));
        self.component
            .set_items(ModelRc::new(VecModel::from(items)));
        self.window.set_size(PhysicalSize::new(w, h));
        self.pixels
            .resize((w * h) as usize, PremultipliedRgbaColor::default());
        self.window.request_redraw();
        self.window.draw_if_needed(|renderer| {
            renderer.render(&mut self.pixels, w as usize);
        });
        self.layout = Some(layout);
    }

    fn bitmap(&self) -> Option<Bitmap<'_>> {
        let layout = self.layout.as_ref()?;
        Some(Bitmap {
            origin: layout.origin,
            size: layout.size,
            pixels: bytemuck::cast_slice(&self.pixels),
        })
    }
}

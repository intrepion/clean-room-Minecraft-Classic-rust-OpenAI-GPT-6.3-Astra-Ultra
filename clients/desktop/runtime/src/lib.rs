//! Desktop input and frame timing shared by independent UI packages.
use engine::{Game, Input, TICK_RATE};
pub use windkiln_engine as engine;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Menu {
    Title,
    Playing,
    Paused,
    Palette,
}

pub struct Desktop {
    pub game: Game,
    pub menu: Menu,
    pub seconds: f32,
    pub input: Input,
    pub ticks: Option<u64>,
    pub slot: usize,
    pub hotbar: [u8; 9],
    pub notice: String,
    #[cfg(feature = "online")]
    shared: bool,
    fraction: f32,
}

impl Desktop {
    pub fn new(seed: u32, ticks: Option<u64>) -> Self {
        Self::with_world(Game::new(seed), ticks)
    }

    fn with_world(game: Game, ticks: Option<u64>) -> Self {
        Self {
            game,
            menu: if ticks.is_some() {
                Menu::Playing
            } else {
                Menu::Title
            },
            seconds: 0.,
            input: Input::default(),
            ticks,
            fraction: 0.,
            slot: 8,
            hotbar: engine::HOTBAR,
            notice: String::new(),
            #[cfg(feature = "online")]
            shared: false,
        }
    }
    #[cfg(feature = "online")]
    pub fn shared(game: Game, visitor: bool) -> Self {
        let mut app = Self::with_world(game, None);
        app.shared = true;
        app.menu = Menu::Playing;
        app.hotbar[app.slot] = app.game.player.selected;
        app.notice = if visitor { "Visiting" } else { "Shared world" }.into();
        app
    }

    pub fn choose(&mut self, id: u8) {
        if !(1..=engine::BLOSSOM).contains(&id) {
            return;
        }
        self.hotbar[self.slot] = id;
        self.input.select = id;
    }
    pub fn select(&mut self, slot: usize) {
        if let Some(&id) = self.hotbar.get(slot) {
            self.slot = slot;
            self.input.select = id;
        }
    }
    pub fn scroll(&mut self, direction: i32) {
        self.select((self.slot as i32 + direction).rem_euclid(9) as usize);
    }
    pub fn toggle_menu(&mut self) {
        self.menu = if self.menu == Menu::Playing {
            Menu::Paused
        } else {
            Menu::Playing
        };
        self.input = Input::default();
    }
    pub fn finished(&self) -> bool {
        self.ticks.is_some_and(|n| self.game.ticks >= n)
    }
    pub fn step(&mut self, dt: f32) {
        self.advance(dt, Game::tick);
    }

    fn advance(&mut self, dt: f32, mut tick: impl FnMut(&mut Game, Input)) {
        if self.ticks.is_some() {
            if !self.finished() {
                self.game.tick(engine::replay_input(self.game.ticks));
                self.seconds = self.game.ticks as f32 / TICK_RATE as f32;
            }
            return;
        }
        let dt = dt.clamp(0., 0.12);
        self.seconds += dt;
        if self.menu != Menu::Playing {
            return;
        }
        self.fraction += dt * TICK_RATE as f32;
        while self.fraction >= 1. {
            self.fraction -= 1.;
            tick(&mut self.game, self.input);
            let Input {
                forward,
                right,
                jump,
                descend,
                sprint,
                ..
            } = self.input;
            self.input = Input {
                forward,
                right,
                jump,
                descend,
                sprint,
                ..Input::default()
            };
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Play,
    Load,
    Save,
    Palette,
    Choose(u8),
    Quit,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Button {
    pub rect: [f32; 4],
    pub text: &'static str,
    pub action: Action,
}

impl Desktop {
    pub fn slots([w, h]: [u32; 2]) -> [[f32; 4]; 9] {
        let (w, h) = (w as f32, h as f32);
        let side = (w / 10.).min(68.).min(h * 0.12);
        std::array::from_fn(|i| {
            [
                w / 2. + (i as f32 - 4.5) * side,
                h - 1.35 * side,
                side - 4.,
                side - 4.,
            ]
        })
    }

    pub fn buttons(&self, [w, h]: [u32; 2]) -> Vec<Button> {
        let (w, h) = (w as f32, h as f32);
        let scale = (w / 960.).min(h / 640.).clamp(0.45, 1.75);
        use Action::*;
        if self.menu == Menu::Palette {
            let width = 140. * scale;
            let height = 104. * scale;
            return (0..engine::BLOSSOM)
                .map(|i| Button {
                    text: engine::block_name(i + 1),
                    action: Choose(i + 1),
                    rect: [
                        w / 2. + (f32::from(i % 4) - 2.) * width,
                        h / 2. + (f32::from(i / 4) - 2.) * height,
                        width - 5.,
                        height - 5.,
                    ],
                })
                .collect();
        }
        let (center, items): (f32, &[(&str, Action)]) = match self.menu {
            Menu::Title => (
                w * 0.27,
                &[("Play", Play), ("Load world", Load), ("Quit", Quit)],
            ),
            #[cfg(feature = "online")]
            Menu::Paused if self.shared => (
                w * 0.5,
                &[
                    ("Resume", Play),
                    ("Blocks", Palette),
                    ("Leave garden", Quit),
                ],
            ),
            Menu::Paused => (
                w * 0.5,
                &[
                    ("Resume", Play),
                    ("Blocks", Palette),
                    ("Save world", Save),
                    ("Load world", Load),
                    ("Quit", Quit),
                ],
            ),
            _ => return Vec::new(),
        };
        let y0 = h * 0.57 - items.len() as f32 * 30. * scale;
        items
            .iter()
            .enumerate()
            .map(|(i, &(text, action))| Button {
                text,
                action,
                rect: [
                    center - 130. * scale,
                    y0 + 60. * scale * i as f32,
                    260. * scale,
                    48. * scale,
                ],
            })
            .collect()
    }

    pub fn click(&self, size: [u32; 2], [x, y]: [f32; 2]) -> Option<Action> {
        self.buttons(size).into_iter().find_map(|button| {
            let [left, top, w, h] = button.rect;
            ((left..left + w).contains(&x) && (top..top + h).contains(&y)).then_some(button.action)
        })
    }
}

impl Desktop {
    pub fn from_args(args: impl IntoIterator<Item = impl AsRef<str>>) -> Result<Self, String> {
        let mut args = args.into_iter();
        let (mut seed, mut ticks) = (42, None);
        while let Some(arg) = args.next() {
            let flag = arg.as_ref();
            let value = args
                .next()
                .ok_or_else(|| format!("Missing value for {flag}"))?;
            let invalid = || format!("Invalid value for {flag}");
            match flag {
                "--seed" => seed = value.as_ref().parse().map_err(|_| invalid())?,
                "--ticks" => ticks = Some(value.as_ref().parse().map_err(|_| invalid())?),
                _ => return Err(format!("Unexpected argument {flag}")),
            }
        }
        Ok(Self::new(seed, ticks))
    }
    pub fn digest(&self) -> String {
        format!(
            "seed={} ticks={} hash={:016x}",
            self.game.seed,
            self.game.ticks,
            self.game.hash()
        )
    }
}

#[cfg(feature = "window")]
mod hud;
#[cfg(feature = "window")]
mod window;
#[cfg(feature = "window")]
pub use hud::{default_hud, default_menu};
#[cfg(feature = "window")]
pub use windkiln_rendering::{Bitmap, Face};
#[cfg(feature = "window")]
pub use window::{Overlay, run};

/// Shared layout in physical pixels for composited UI clients.
/// Button coordinates are relative to the whole window.
#[derive(Clone, Debug, PartialEq)]
pub struct PanelLayout {
    pub title: String,
    pub origin: [i32; 2],
    pub size: [u32; 2],
    pub font: f32,
    pub buttons: Vec<Button>,
}

pub const BLOCK_COLORS: [u32; 16] = [
    0x9bce4c, 0xbc7956, 0x82758a, 0x8c563d, 0x4f9e4c, 0xdd9660, 0x5caeb1, 0x36c4de, 0xcb9350,
    0xb36141, 0x3c8c87, 0xff5954, 0xffdc99, 0xd95640, 0xffe4ae, 0xfc8da0,
];

impl Desktop {
    pub fn panel(&self, viewport: [u32; 2]) -> PanelLayout {
        let title = match self.menu {
            Menu::Title => "Windkiln".to_string(),
            Menu::Paused => "Paused".to_string(),
            Menu::Palette => "Choose a block".to_string(),
            Menu::Playing => {
                let [x, y, z] = self.game.player.position.map(|v| v.floor() as i32);
                let chosen = engine::block_name(self.game.player.selected);
                format!("{chosen}    |    {x}   {y}   {z}")
            }
        };
        let buttons = self.buttons(viewport);
        let (offset, extent, font) = if let Some(first) = buttons.first() {
            let [x, y, _, h] = first.rect;
            let [x1, y1, w1, h1] = buttons[buttons.len() - 1].rect;
            let font = if self.menu == Menu::Palette {
                h * 0.16
            } else {
                h * 0.42
            };
            let padding = font * 0.8;
            let left = x - padding;
            let top = y - font * 3.2;
            (
                [left as i32, top as i32],
                [x1 + w1 + padding - left, y1 + h1 + padding - top],
                font,
            )
        } else {
            ([viewport[0] as i32 - 254, 14], [240., 36.], 16.)
        };
        PanelLayout {
            title,
            buttons,
            origin: offset,
            font,
            size: extent.map(|px| px.ceil() as u32),
        }
    }
}

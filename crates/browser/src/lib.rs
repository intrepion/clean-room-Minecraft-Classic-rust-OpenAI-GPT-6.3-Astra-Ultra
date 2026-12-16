//! Browser ownership ends at the canvas and DOM. The GPU, game, and save format
//! are the same as the native client.
#![cfg(target_arch = "wasm32")]

mod blueprints;
mod challenge;
mod online;
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;
use windkiln_engine::{Game as World, Input, TICK_RATE, replay_input};
use windkiln_rendering::{Renderer, wgpu};

#[wasm_bindgen]
pub struct Game {
    world: World,
    plans: windkiln_engine::Blueprints,
    challenge: Option<challenge::Attempt>,
    link: windkiln_online::Link,
    renderer: Renderer<'static>,
    held: Input,
    elapsed: f32,
    fraction: f32,
    canvas: HtmlCanvasElement,
}

#[wasm_bindgen]
pub async fn create(canvas: HtmlCanvasElement, seed: u32) -> Result<Game, JsValue> {
    make_game(canvas, seed, false).await
}

#[wasm_bindgen(js_name = createGl)]
pub async fn create_gl(canvas: HtmlCanvasElement, seed: u32) -> Result<Game, JsValue> {
    make_game(canvas, seed, true).await
}

async fn make_game(canvas: HtmlCanvasElement, seed: u32, gl: bool) -> Result<Game, JsValue> {
    std::panic::set_hook(Box::new(|info| {
        web_sys::console::error_1(&info.to_string().into())
    }));
    let mut options = wgpu::InstanceDescriptor::new_without_display_handle();
    if gl {
        options.backends = wgpu::Backends::GL;
    }
    let instance = wgpu::util::new_instance_with_webgpu_detection(options).await;
    let surface = instance
        .create_surface(wgpu::SurfaceTarget::Canvas(canvas.clone()))
        .map_err(|e| e.to_string())?;
    let renderer = Renderer::new(&instance, surface, canvas.width(), canvas.height()).await?;
    Ok(Game {
        world: World::new(seed),
        plans: Default::default(),
        challenge: None,
        link: windkiln_online::Link::default(),
        renderer,
        elapsed: 0.,
        fraction: 0.,
        held: Input::default(),
        canvas,
    })
}

#[wasm_bindgen]
impl Game {
    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        if self.canvas.width() != width {
            self.canvas.set_width(width);
        }
        if self.canvas.height() != height {
            self.canvas.set_height(height);
        }
        self.renderer.resize(width, height);
    }

    pub fn frame(&mut self, dt: f32, preview: bool) -> Result<(), JsValue> {
        let dt = dt.clamp(0., 0.12);
        self.elapsed += dt;
        if !preview {
            self.fraction += dt * TICK_RATE as f32;
            while self.fraction >= 1. {
                self.step(self.held);
                self.fraction -= 1.;
                self.held.yaw = 0.;
                self.held.pitch = 0.;
            }
        }
        self.renderer
            .draw(&self.world, self.elapsed, preview, &[])
            .map_err(Into::into)
    }

    pub fn replay(&mut self, tick: u32) -> Result<(), JsValue> {
        self.world.tick(replay_input(tick.into()));
        self.elapsed = self.world.ticks as f32 / TICK_RATE as f32;
        self.renderer
            .draw(&self.world, self.elapsed, false, &[])
            .map_err(Into::into)
    }

    #[wasm_bindgen(js_name = move)]
    pub fn movement(&mut self, forward: f32, right: f32, up: f32, jump: bool, sprint: bool) {
        self.held.forward = forward;
        self.held.right = right;
        self.held.jump = jump || up > 0.;
        self.held.descend = up < 0.;
        self.held.sprint = sprint;
    }

    pub fn look(&mut self, yaw: f32, pitch: f32) {
        self.held.yaw += yaw;
        self.held.pitch += pitch;
    }
    pub fn fly(&mut self) {
        self.command(Input {
            fly: true,
            ..Input::default()
        });
    }
    pub fn select(&mut self, id: u8) {
        self.command(Input {
            select: id,
            ..Input::default()
        });
    }
    pub fn edit(&mut self, place: bool) -> bool {
        self.command(Input {
            place,
            remove: !place,
            ..Input::default()
        })
    }
    pub fn undo(&mut self) -> bool {
        self.command(Input {
            undo: true,
            ..Input::default()
        })
    }
    pub fn redo(&mut self) -> bool {
        self.command(Input {
            redo: true,
            ..Input::default()
        })
    }
    pub fn respawn(&mut self) {
        self.command(Input {
            respawn: true,
            ..Input::default()
        });
    }
    pub fn position(&self) -> Vec<f32> {
        let player = self.world.player;
        let [x, y, z] = player.position;
        vec![x, y, z, player.yaw, player.pitch]
    }
    pub fn selected(&self) -> u8 {
        self.world.player.selected
    }
    pub fn seed(&self) -> u32 {
        self.world.seed
    }
    pub fn target(&self) -> u8 {
        self.world.target().map_or(0, |hit| hit.block)
    }
    pub fn flying(&self) -> bool {
        self.world.player.flying
    }
    pub fn lamps(&self) -> usize {
        self.world.lit_lamps()
    }
    pub fn lost(&self) -> bool {
        self.renderer.lost()
    }
    pub fn backend(&self) -> String {
        self.renderer.backend().to_owned()
    }
    pub fn save(&self) -> Vec<u8> {
        self.world.save()
    }
    pub fn hash(&self) -> String {
        format!("{:016x}", self.world.hash())
    }
    pub fn load(&mut self, bytes: &[u8]) -> Result<(), JsValue> {
        self.replace(World::load(bytes).map_err(|e| e.to_string())?);
        self.plans = Default::default();
        Ok(())
    }
    pub fn reset(&mut self, seed: u32) {
        self.replace(World::new(seed));
        self.plans = Default::default();
    }
}

impl Game {
    fn replace(&mut self, world: World) -> World {
        let previous = std::mem::replace(&mut self.world, world);
        self.renderer.invalidate();
        self.held = Input::default();
        self.fraction = 0.;
        self.elapsed = 0.;
        previous
    }

    fn command(&mut self, mut action: Input) -> bool {
        action.yaw = std::mem::take(&mut self.held.yaw);
        action.pitch = std::mem::take(&mut self.held.pitch);
        self.step(action)
    }
}

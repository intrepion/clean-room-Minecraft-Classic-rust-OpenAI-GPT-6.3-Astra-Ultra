use super::{Action, Bitmap, Desktop, Face, Menu, engine::Game};
use std::{fs, sync::Arc, time::Instant};
use windkiln_rendering::{Renderer, wgpu};
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{DeviceEvent, DeviceId, ElementState, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{CursorGrabMode, Window, WindowId},
};

pub trait Overlay {
    fn paint(&mut self, state: &Desktop, size: [u32; 2], hud: &mut Vec<Face>);
    fn bitmap(&self) -> Option<Bitmap<'_>> {
        None
    }
    fn menus(&self) -> bool {
        true
    }
}

struct Client<T> {
    app: Desktop,
    #[cfg(feature = "online")]
    session: Option<windkiln_desktop_online::Session>,
    ui: T,
    window: Option<Arc<Window>>,
    renderer: Option<Renderer<'static>>,
    cursor: [f32; 2],
    held: [bool; 4],
    last: Instant,
    notice_until: f32,
    error: Option<String>,
    hud: Vec<Face>,
}

pub fn run(ui: impl Overlay + 'static) -> Result<(), String> {
    #[cfg(not(feature = "online"))]
    let mut app = Desktop::from_args(std::env::args().skip(1))?;
    #[cfg(feature = "online")]
    let (mut app, session) = {
        let args: Vec<_> = std::env::args().skip(1).collect();
        if let Some(host) = windkiln_desktop_online::Garden::from_args(&args)? {
            let invitation = std::env::var("WINDKILN_INVITATION")
                .map_err(|_| "Set WINDKILN_INVITATION to a one-use invitation")?;
            let (session, game) = host.join(invitation)?;
            (Desktop::shared(game, session.visitor()), Some(session))
        } else {
            (Desktop::from_args(args)?, None)
        }
    };
    if !ui.menus() {
        app.menu = Menu::Playing;
    }
    let mut client = Client {
        app,
        #[cfg(feature = "online")]
        session,
        ui,
        window: None,
        renderer: None,
        cursor: [0.; 2],
        held: [false; 4],
        last: Instant::now(),
        notice_until: 3.,
        error: None,
        hud: Vec::new(),
    };
    let events = EventLoop::new().map_err(|e| e.to_string())?;
    events.run_app(&mut client).map_err(|e| e.to_string())?;
    if let Some(err) = client.error {
        return Err(err);
    }
    if client.app.ticks.is_some() {
        if !client.app.finished() {
            return Err("Replay interrupted".into());
        }
        println!("{}", client.app.digest());
    }
    Ok(())
}

impl<T: Overlay> Client<T> {
    fn attach(&mut self, events: &ActiveEventLoop) -> Result<(), String> {
        let window = Arc::new(
            events
                .create_window(
                    Window::default_attributes()
                        .with_title("Windkiln")
                        .with_inner_size(PhysicalSize::new(1280, 720))
                        .with_min_inner_size(PhysicalSize::new(560, 360)),
                )
                .map_err(|e| e.to_string())?,
        );
        let size = window.inner_size();
        let instance = wgpu::Instance::new(
            wgpu::InstanceDescriptor::new_with_display_handle_from_env(Box::new(window.clone())),
        );
        let surface = instance
            .create_surface(window.clone())
            .map_err(|e| e.to_string())?;
        let renderer =
            pollster::block_on(Renderer::new(&instance, surface, size.width, size.height))?;
        self.last = Instant::now();
        window.request_redraw();
        self.window = Some(window);
        self.renderer = Some(renderer);
        if self.app.ticks.is_none() {
            self.go(self.app.menu);
        }
        Ok(())
    }

    fn go(&mut self, menu: Menu) {
        self.app.menu = menu;
        self.app.input = Default::default();
        self.held.fill(false);
        let Some(w) = &self.window else {
            return;
        };
        if menu == Menu::Playing {
            let _ = w
                .set_cursor_grab(CursorGrabMode::Locked)
                .or_else(|_| w.set_cursor_grab(CursorGrabMode::Confined));
            w.set_cursor_visible(false);
        } else {
            let _ = w.set_cursor_grab(CursorGrabMode::None);
            w.set_cursor_visible(true);
        }
    }

    fn update(&mut self) -> Result<(), String> {
        let Some(w) = &self.window else { return Ok(()) };
        let Some(renderer) = &mut self.renderer else {
            return Ok(());
        };
        let size = w.inner_size();
        if size.width == 0 || size.height == 0 {
            return Ok(());
        }
        let dt = self.last.elapsed().as_secs_f32();
        self.last = Instant::now();
        #[cfg(not(feature = "online"))]
        self.app.step(dt);
        #[cfg(feature = "online")]
        if let Some(session) = &mut self.session {
            session.poll(&mut self.app.game)?;
            let mut status = Ok(());
            self.app.advance(dt, |game, input| {
                if status.is_ok() {
                    status = session.tick(game, input);
                }
            });
            status?;
            renderer.set_peers(&session.peers().collect::<Vec<_>>());
        } else {
            self.app.step(dt);
        }
        if self.app.seconds > self.notice_until {
            self.app.notice.clear();
        }
        self.hud.clear();
        self.ui
            .paint(&self.app, [size.width, size.height], &mut self.hud);
        renderer.draw_composited(
            &self.app.game,
            self.app.seconds,
            self.app.menu == Menu::Title,
            &self.hud,
            self.ui.bitmap(),
        )?;
        if !self.app.finished() {
            w.request_redraw();
        }
        Ok(())
    }

    fn action(&mut self, events: &ActiveEventLoop, action: Action) {
        #[cfg(feature = "online")]
        if self.session.is_some() && matches!(action, Action::Save | Action::Load) {
            self.app.notice = "Shared world".into();
            self.notice_until = self.app.seconds + 2.5;
            return;
        }
        let path = "windkiln.wkiln";
        match action {
            Action::Play => self.go(Menu::Playing),
            Action::Save => {
                let bytes = self.app.game.save();
                let tmp = "windkiln.wkiln.tmp";
                let saved = fs::write(tmp, bytes).and_then(|_| fs::rename(tmp, path));
                self.app.notice = if saved.is_ok() {
                    "World saved"
                } else {
                    "Save failed"
                }
                .into();
            }
            Action::Load => {
                if let Some(game) = fs::read(path)
                    .ok()
                    .and_then(|bytes| Game::load(&bytes).ok())
                {
                    self.app.game = game;
                    if let Some(renderer) = &mut self.renderer {
                        renderer.invalidate();
                    }
                    self.app.hotbar[self.app.slot] = self.app.game.player.selected;
                    self.go(Menu::Playing);
                    self.app.notice = "World loaded".into();
                } else {
                    self.app.notice = "No valid save found".into();
                }
            }
            Action::Palette => self.go(Menu::Palette),
            Action::Choose(id) => {
                self.go(Menu::Playing);
                self.app.choose(id);
            }
            Action::Quit => events.exit(),
        }
        self.notice_until = self.app.seconds + 2.5;
    }

    fn key(&mut self, events: &ActiveEventLoop, k: KeyCode, down: bool) {
        use KeyCode::*;
        if down {
            match k {
                Escape if !self.ui.menus() => return events.exit(),
                Escape if self.app.menu == Menu::Playing => return self.go(Menu::Paused),
                Escape if self.app.menu == Menu::Title => return events.exit(),
                Escape | Enter => return self.go(Menu::Playing),
                F5 if self.app.menu != Menu::Title => return self.action(events, Action::Save),
                F9 => return self.action(events, Action::Load),
                KeyE if self.ui.menus() && self.app.menu == Menu::Playing => {
                    return self.go(Menu::Palette);
                }
                KeyE if self.app.menu == Menu::Palette => return self.go(Menu::Playing),
                _ => {}
            }
        }
        if self.app.menu != Menu::Playing {
            return;
        }
        let input = &mut self.app.input;
        match k {
            KeyW => self.held[0] = down,
            KeyS => self.held[1] = down,
            KeyA => self.held[2] = down,
            KeyD => self.held[3] = down,
            Space => input.jump = down,
            ShiftLeft | ShiftRight => input.sprint = down,
            ControlLeft | ControlRight => input.descend = down,
            KeyF if down => input.fly = true,
            KeyZ if down => input.undo = true,
            KeyY if down => input.redo = true,
            KeyR if down => input.respawn = true,
            _ if down => {
                let digits = [
                    Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
                ];
                if let Some(slot) = digits.iter().position(|&code| code == k) {
                    self.app.select(slot);
                }
            }
            _ => {}
        }
        let [w, s, a, d] = self.held.map(|b| f32::from(u8::from(b)));
        self.app.input.forward = w - s;
        self.app.input.right = d - a;
    }
}

impl<T: Overlay> ApplicationHandler for Client<T> {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.window.is_none()
            && let Err(error) = self.attach(events)
        {
            self.error = Some(error);
            events.exit();
        }
    }
    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if self.app.menu == Menu::Playing
            && self.app.ticks.is_none()
            && let DeviceEvent::MouseMotion { delta: (x, y) } = event
        {
            self.app.input.yaw += x as f32 * 0.0025;
            self.app.input.pitch -= y as f32 * 0.0025;
        }
    }
    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::Resized(size) => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(size.width, size.height);
                }
                if let Some(w) = &self.window {
                    w.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => {
                if let Err(error) = self.update() {
                    self.error = Some(error);
                    events.exit();
                } else if self.app.finished() {
                    events.exit();
                }
            }
            _ if self.app.ticks.is_some() => {}
            WindowEvent::Focused(false) if self.app.menu == Menu::Playing && self.ui.menus() => {
                self.go(Menu::Paused)
            }
            WindowEvent::KeyboardInput { event, .. } if !event.repeat => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    self.key(events, code, event.state == ElementState::Pressed);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = [position.x as f32, position.y as f32]
            }
            WindowEvent::MouseWheel { delta, .. } if self.app.menu == Menu::Playing => {
                let y = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(d) => d.y as f32,
                };
                self.app.scroll(-y.signum() as i32);
            }
            WindowEvent::MouseInput {
                button,
                state: ElementState::Pressed,
                ..
            } => {
                if self.app.menu == Menu::Playing {
                    match button {
                        MouseButton::Left => self.app.input.remove = true,
                        MouseButton::Right => self.app.input.place = true,
                        MouseButton::Middle => {
                            if let Some(hit) = self.app.game.target() {
                                self.app.choose(hit.block);
                            }
                        }
                        _ => {}
                    }
                } else if let Some(window) = &self.window
                    && button == MouseButton::Left
                {
                    let size = window.inner_size();
                    if let Some(action) = self.app.click([size.width, size.height], self.cursor) {
                        self.action(events, action);
                    }
                }
            }
            _ => {}
        }
    }
}

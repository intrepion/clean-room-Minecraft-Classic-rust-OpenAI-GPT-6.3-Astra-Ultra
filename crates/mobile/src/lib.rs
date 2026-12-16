//! One owner per native view. A stale handle (including a late animation callback)
//! cannot dereference a freed view or alias a new game.
use std::{
    cell::RefCell,
    collections::HashMap,
    sync::atomic::{AtomicU64, Ordering},
};
use windkiln_engine::{Game, Input, TICK_RATE};

#[cfg(target_os = "android")]
mod android;
#[cfg(any(target_os = "android", target_os = "ios"))]
mod surface;

struct Session {
    game: Game,
    held: Input,
    remainder: f32,
    #[cfg(any(target_os = "android", target_os = "ios"))]
    renderer: Option<windkiln_rendering::Renderer<'static>>,
}

static NEXT: AtomicU64 = AtomicU64::new(1);
thread_local! {
    static VIEWS:RefCell<HashMap<u64,Session>>=RefCell::new(HashMap::new());
}

#[unsafe(no_mangle)]
pub extern "C" fn wk_headless(seed: u32) -> u64 {
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let state = Session {
        game: Game::new(seed),
        held: Input::default(),
        remainder: 0.,
        #[cfg(any(target_os = "android", target_os = "ios"))]
        renderer: None,
    };
    VIEWS.with(|views| views.borrow_mut().insert(id, state));
    id
}

fn with<T>(id: u64, op: impl FnOnce(&mut Session) -> T) -> Option<T> {
    VIEWS.with(|views| views.borrow_mut().get_mut(&id).map(op))
}

#[unsafe(no_mangle)]
pub extern "C" fn wk_destroy(id: u64) {
    VIEWS.with(|views| views.borrow_mut().remove(&id));
}

#[unsafe(no_mangle)]
pub extern "C" fn wk_frame(id: u64, seconds: f32) {
    if !seconds.is_finite() {
        return;
    }
    with(id, |s| {
        s.remainder += seconds.clamp(0., 0.125) * TICK_RATE as f32;
        while s.remainder >= 1. {
            s.game.tick(s.held);
            s.held.yaw = 0.;
            s.held.pitch = 0.;
            s.remainder -= 1.;
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        if let Some(renderer) = &mut s.renderer {
            let t = s.game.ticks as f32 / TICK_RATE as f32;
            if let Err(error) = renderer.draw(&s.game, t, false, &[]) {
                eprintln!("Windkiln frame error: {error}");
            }
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn wk_move(id: u64, forward: f32, right: f32, up: f32, jump: bool, sprint: bool) {
    with(id, |s| {
        s.held.forward = forward;
        s.held.right = right;
        s.held.jump = jump || up > 0.;
        s.held.descend = up < 0.;
        s.held.sprint = sprint;
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn wk_look(id: u64, yaw: f32, pitch: f32) {
    with(id, |s| {
        s.held.yaw += yaw;
        s.held.pitch += pitch;
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn wk_action(id: u64, command: i32) {
    with(id, |s| {
        let mut action = Input::default();
        match command {
            1..=16 => action.select = command as u8,
            17 => action.remove = true,
            18 => action.place = true,
            19 => action.fly = true,
            20 => action.respawn = true,
            21 => action.undo = true,
            22 => action.redo = true,
            _ => return,
        }
        action.yaw = std::mem::take(&mut s.held.yaw);
        action.pitch = std::mem::take(&mut s.held.pitch);
        s.game.tick(action);
    });
}

pub fn snapshot(id: u64) -> Option<Vec<u8>> {
    with(id, |s| s.game.save())
}

pub fn restore(id: u64, data: &[u8]) -> bool {
    with(id, |s| {
        let Ok(game) = Game::load(data) else {
            return false;
        };
        s.game = game;
        s.held = Input::default();
        s.remainder = 0.;
        #[cfg(any(target_os = "android", target_os = "ios"))]
        if let Some(renderer) = &mut s.renderer {
            renderer.invalidate();
        }
        true
    })
    .unwrap_or(false)
}

/// Returns required capacity. An undersized buffer is left entirely untouched.
/// # Safety
/// A non-null output must be writable for capacity bytes during this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wk_save(id: u64, bytes: *mut u8, capacity: u32) -> u32 {
    let Some(data) = snapshot(id) else { return 0 };
    let length = data.len() as u32;
    if !bytes.is_null() && capacity >= length {
        // SAFETY: caller owns a sufficiently large buffer distinct from the fresh Vec.
        unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), bytes, data.len()) }
    }
    length
}

/// # Safety
/// Non-null input must refer to length readable bytes for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wk_load(id: u64, bytes: *const u8, length: u32) -> bool {
    if bytes.is_null() || length > 1024 * 1024 {
        return false;
    }
    // SAFETY: the foreign buffer is borrowed only for this bounded call.
    restore(id, unsafe {
        std::slice::from_raw_parts(bytes, length as usize)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn wk_selected(id: u64) -> i32 {
    with(id, |s| i32::from(s.game.player.selected)).unwrap_or_default()
}
#[unsafe(no_mangle)]
pub extern "C" fn wk_flying(id: u64) -> bool {
    with(id, |s| s.game.player.flying).unwrap_or_default()
}
#[unsafe(no_mangle)]
pub extern "C" fn wk_lamps(id: u64) -> i32 {
    with(id, |s| s.game.lit_lamps() as i32).unwrap_or_default()
}

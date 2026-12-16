//! Bridge for io.github.intrepion.windkiln.Native. The Surface owns the
//! initial window reference. Rendering obtains a second reference in wk_create.
use super::{
    surface::{wk_create, wk_resize},
    *,
};
use jni::{
    EnvUnowned,
    errors::{Error, ThrowRuntimeExAndDefault},
    objects::{JByteArray, JObject},
};

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_intrepion_windkiln_Native_create<'a>(
    mut raw: EnvUnowned<'a>,
    _: JObject<'a>,
    surface: JObject<'a>,
    w: i32,
    h: i32,
) -> i64 {
    raw.with_env(|env| -> Result<_, Error> {
        if surface.is_null() || w <= 0 || h <= 0 {
            return Ok(0);
        }
        // SAFETY: the VM supplies a valid Surface on the attached thread.
        let window = unsafe {
            ndk::native_window::NativeWindow::from_surface(
                env.get_raw().cast(),
                surface.as_raw().cast(),
            )
        };
        let Some(window) = window else { return Ok(0) };
        // SAFETY: the owned local window remains live until wk_create returns.
        Ok(unsafe { wk_create(window.ptr().as_ptr().cast(), w as u32, h as u32) } as i64)
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_intrepion_windkiln_Native_save<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    id: i64,
) -> JByteArray<'a> {
    env.with_env(|env| env.byte_array_from_slice(&snapshot(id as u64).unwrap_or_default()))
        .resolve::<ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_intrepion_windkiln_Native_load<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    id: i64,
    data: JByteArray<'a>,
) -> bool {
    env.with_env(|env| -> Result<_, Error> {
        if data.len(env)? > 1024 * 1024 {
            return Ok(false);
        }
        Ok(restore(id as u64, &env.convert_byte_array(data)?))
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

// These calls take only primitives. They never use the VM or its references.
macro_rules! forward {
    ($name:ident, $func:ident $(, $arg:ident : $ty:ty)*)=>{
        #[unsafe(export_name=concat!("Java_io_github_intrepion_windkiln_Native_",stringify!($name)))]
        pub extern "system" fn $name(_:EnvUnowned<'_>,_:JObject<'_>,id:i64,$($arg:$ty),*) {
            $func(id as u64,$($arg),*)
        }
    };
}
forward!(resize,wk_resize,w:u32,h:u32);
forward!(frame,wk_frame,dt:f32);
forward!(look,wk_look,x:f32,y:f32);
forward!(action,wk_action,command:i32);
#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_intrepion_windkiln_Native_move(
    _: EnvUnowned<'_>,
    _: JObject<'_>,
    id: i64,
    forward: f32,
    right: f32,
    up: f32,
    jump: bool,
    sprint: bool,
) {
    wk_move(id as u64, forward, right, up, jump, sprint)
}
forward!(destroy, wk_destroy);

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_intrepion_windkiln_Native_selected(
    _: EnvUnowned<'_>,
    _: JObject<'_>,
    id: i64,
) -> i32 {
    wk_selected(id as u64)
}
#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_intrepion_windkiln_Native_flying(
    _: EnvUnowned<'_>,
    _: JObject<'_>,
    id: i64,
) -> bool {
    wk_flying(id as u64)
}
#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_intrepion_windkiln_Native_lamps(
    _: EnvUnowned<'_>,
    _: JObject<'_>,
    id: i64,
) -> i32 {
    wk_lamps(id as u64)
}

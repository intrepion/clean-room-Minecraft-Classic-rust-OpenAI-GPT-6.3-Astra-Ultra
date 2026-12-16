//! Graphics resources die with the native surface. All entry points run on its owning thread.
use super::{with, wk_headless};
use std::{ffi::c_void, ptr::NonNull};
use windkiln_rendering::{Renderer, wgpu};

#[unsafe(no_mangle)]
pub extern "C" fn wk_resize(id: u64, width: u32, height: u32) {
    if width == 0 || height == 0 {
        return;
    }
    with(id, |s| {
        if let Some(renderer) = &mut s.renderer {
            renderer.resize(width, height)
        }
    });
}

/// # Safety
/// iOS callers keep the UIKit view alive until wk_destroy has returned. The
/// Android window must have a live native reference throughout this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wk_create(view: *mut c_void, width: u32, height: u32) -> u64 {
    let Some(view) = NonNull::new(view) else {
        return 0;
    };
    if width == 0 || height == 0 {
        return 0;
    }
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    #[cfg(target_os = "android")]
    let surface = {
        // SAFETY: wk_create receives a live ANativeWindow. wgpu owns a
        // second strong reference until the last surface use completes.
        let window = unsafe { ndk::native_window::NativeWindow::clone_from_ptr(view.cast()) };
        instance.create_surface(wgpu::SurfaceTarget::from_window_without_display(window))
    };
    #[cfg(target_os = "ios")]
    let surface = {
        use raw_window_handle::{UiKitDisplayHandle, UiKitWindowHandle};
        let source = wgpu::SurfaceTargetUnsafe::RawHandle {
            raw_window_handle: UiKitWindowHandle::new(view).into(),
            raw_display_handle: Some(UiKitDisplayHandle::new().into()),
        };
        // SAFETY: Swift retains the main-thread view through wk_destroy.
        unsafe { instance.create_surface_unsafe(source) }
    };
    let Ok(surface) = surface else { return 0 };
    let Ok(renderer) = pollster::block_on(Renderer::new(&instance, surface, width, height)) else {
        return 0;
    };
    let id = wk_headless(42);
    with(id, |s| s.renderer = Some(renderer));
    id
}

//! OpenGL ES 2 through EGL on the Wayland platform (wayland-egl), loaded
//! at run time from libEGL.so.1 (glvnd, then the vendor's library).

use std::ffi::CStr;

use khronos_egl as egl;
use wayland_client::Proxy;

use crate::{Args, Result, Stats, window::Window};

const PLATFORM_WAYLAND_KHR: egl::Enum = 0x31D8;
const GL_VENDOR: u32 = 0x1F00;
const GL_RENDERER: u32 = 0x1F01;
const GL_VERSION: u32 = 0x1F02;
const GL_COLOR_BUFFER_BIT: u32 = 0x4000;

type ClearColor = unsafe extern "system" fn(f32, f32, f32, f32);
type Clear = unsafe extern "system" fn(u32);
type GetString = unsafe extern "system" fn(u32) -> *const u8;
type Viewport = unsafe extern "system" fn(i32, i32, i32, i32);
type Finish = unsafe extern "system" fn();

pub fn run(win: &mut Window, args: &Args) -> Result<()> {
    let lib = unsafe { egl::DynamicInstance::<egl::EGL1_5>::load_required() }.map_err(|e| format!("loading libEGL: {e}"))?;
    let display = unsafe { lib.get_platform_display(PLATFORM_WAYLAND_KHR, win.display_ptr(), &[egl::ATTRIB_NONE]) }
        .map_err(|e| format!("eglGetPlatformDisplay: {e}"))?;
    let (maj, min) = lib.initialize(display).map_err(|e| format!("eglInitialize: {e}"))?;
    let q = |n| lib.query_string(Some(display), n).map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|_| "?".into());
    println!("egl: EGL {maj}.{min}, vendor \"{}\", version \"{}\", client APIs \"{}\"", q(egl::VENDOR), q(egl::VERSION), q(egl::CLIENT_APIS));
    lib.bind_api(egl::OPENGL_ES_API).map_err(|e| format!("eglBindAPI: {e}"))?;
    let attrs = [
        egl::SURFACE_TYPE, egl::WINDOW_BIT,
        egl::RENDERABLE_TYPE, egl::OPENGL_ES2_BIT,
        egl::RED_SIZE, 8, egl::GREEN_SIZE, 8, egl::BLUE_SIZE, 8,
        egl::NONE,
    ];
    let config = lib.choose_first_config(display, &attrs).map_err(|e| format!("eglChooseConfig: {e}"))?.ok_or("no EGL config for OpenGL ES 2 windows")?;
    let alpha = lib.get_config_attrib(display, config, egl::ALPHA_SIZE).unwrap_or(-1);
    let ctx = lib
        .create_context(display, config, None, &[egl::CONTEXT_CLIENT_VERSION, 2, egl::NONE])
        .map_err(|e| format!("eglCreateContext: {e}"))?;
    let mut size = win.buffer_size();
    let wl_egl = wayland_egl::WlEglSurface::new(win.surface.id(), size.0 as i32, size.1 as i32).map_err(|e| format!("wl_egl_window: {e}"))?;
    let surf = unsafe { lib.create_window_surface(display, config, wl_egl.ptr() as egl::NativeWindowType, None) }
        .map_err(|e| format!("eglCreateWindowSurface: {e}"))?;
    lib.make_current(display, Some(surf), Some(surf), Some(ctx)).map_err(|e| format!("eglMakeCurrent: {e}"))?;
    // Paced by the compositor (Mesa waits for the frame callback).
    lib.swap_interval(display, 1).map_err(|e| format!("eglSwapInterval: {e}"))?;

    let load = |name: &str| lib.get_proc_address(name).ok_or(format!("{name} not found"));
    let clear_color: ClearColor = unsafe { std::mem::transmute(load("glClearColor")?) };
    let clear: Clear = unsafe { std::mem::transmute(load("glClear")?) };
    let get_string: GetString = unsafe { std::mem::transmute(load("glGetString")?) };
    let viewport: Viewport = unsafe { std::mem::transmute(load("glViewport")?) };
    let finish: Finish = unsafe { std::mem::transmute(load("glFinish")?) };
    let gs = |n| unsafe {
        let p = get_string(n);
        if p.is_null() { "?".to_string() } else { CStr::from_ptr(p as *const _).to_string_lossy().into_owned() }
    };
    println!("egl: GL_VENDOR \"{}\", GL_RENDERER \"{}\", GL_VERSION \"{}\", config alpha bits {alpha}", gs(GL_VENDOR), gs(GL_RENDERER), gs(GL_VERSION));

    let c = args.color.map(|v| v as f32 / 255.0);
    let mut stats = Stats::new("egl", args.seconds);
    let mut announced = None;
    while !stats.done() && !win.state.closed {
        win.dispatch_timeout(0)?;
        let want = win.buffer_size();
        if want != size {
            size = want;
            wl_egl.resize(size.0 as i32, size.1 as i32, 0, 0);
        }
        if announced != Some(size) {
            println!("egl: buffer {}x{} at scale {:.3}", size.0, size.1, win.scale());
            announced = Some(size);
        }
        unsafe {
            viewport(0, 0, size.0 as i32, size.1 as i32);
            clear_color(c[0], c[1], c[2], 1.0);
            clear(GL_COLOR_BUFFER_BIT);
        }
        lib.swap_buffers(display, surf).map_err(|e| format!("eglSwapBuffers: {e}"))?;
        stats.frame();
    }
    unsafe { finish() };
    stats.finish();
    lib.make_current(display, None, None, None).ok();
    lib.destroy_surface(display, surf).ok();
    lib.destroy_context(display, ctx).ok();
    drop(wl_egl);
    Ok(())
}

//! The Vulkan loader closes no driver in a program of ours (T1887).
//!
//! The loader closes a driver that refuses the computer (a card's driver on a computer without the
//! card) each time it is asked what there is, and every driver as the last instance goes. A library
//! leaves fork handlers behind until it is gone, and Node starts programs with fork(): an app that
//! started one at that moment ran the handler of a library half taken apart, and crashed.
//!
//! The loader has a switch against closing, read once, as the loader itself is loaded. So it is
//! loaded here with the switch set, is never unloaded, and the switch is taken out again: no program
//! the app starts is handed it. A loader that does not know the switch closes as before.

/// The loader's switch.
const SWITCH: &str = "VK_LOADER_DISABLE_DYNAMIC_LIBRARY_UNLOADING";

/// Loads the Vulkan loader so that it closes nothing. It writes the environment, so it comes first:
/// before the app's JavaScript thread and every thread of ours. A switch that someone has set
/// stays as it is, and stays. Without a loader, or off Linux, nothing happens.
pub fn keep_graphics_drivers() {
    #[cfg(target_os = "linux")]
    {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| {
            let is_given = std::env::var_os(SWITCH).is_some();
            if !is_given {
                // SAFETY: no thread of ours and none of the app's runs yet (above); Node's own,
                // which wait for work by now, read no environment.
                unsafe { std::env::set_var(SWITCH, "1") };
            }
            // SAFETY: the system's loader, by the name the renderer opens it by. The handle is kept
            // for the process's life, and RTLD_NODELETE keeps the library when the renderer lets
            // its own go: a loader loaded again would read an environment without the switch.
            unsafe { libc::dlopen(c"libvulkan.so.1".as_ptr(), libc::RTLD_LAZY | libc::RTLD_LOCAL | libc::RTLD_NODELETE) };
            if !is_given {
                // SAFETY: as above.
                unsafe { std::env::remove_var(SWITCH) };
            }
        });
    }
}

//! The executable the Embedded Framework starts for Chromium's other processes (renderer, GPU,
//! network, utility). `KIT_CEF_DIR` names the distribution's `Release` folder, as for the
//! engine; on macOS the framework is loaded from there.

use cef::*;

fn main() {
    #[cfg(target_os = "macos")]
    {
        let dir = std::env::var("KIT_CEF_DIR").unwrap_or_default();
        let lib = format!("{dir}/Chromium Embedded Framework.framework/Chromium Embedded Framework");
        let c = std::ffi::CString::new(lib).expect("path");
        // SAFETY: a NUL-terminated path.
        if unsafe { load_library(Some(&*c.as_ptr().cast())) } != 1 {
            eprintln!("kit-web-helper: cannot load the Embedded Framework from KIT_CEF_DIR");
            std::process::exit(1);
        }
    }
    let _ = api_hash(sys::CEF_API_VERSION_LAST, 0);
    let args = args::Args::new();
    let code = execute_process(Some(args.as_main_args()), None::<&mut App>, std::ptr::null_mut());
    std::process::exit(code.max(0));
}

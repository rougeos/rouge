//! What only the checks use: their variables, their options and the control socket
//! (control.rs). Without the feature `test-hooks` every variable reads as unset, the options
//! are unknown ones, and no name of either is in the program: test/plain-check.py, which reads
//! the names from this file, holds that.

use std::{ffi::OsString, path::Path, str::FromStr};

use smithay::reexports::calloop::LoopHandle;

use crate::{Args, Failure, socket_file::ControlFile, state::Comp};

macro_rules! hooks {
    ($($(#[$only:meta])* $hook:ident = $name:literal,)*) => {
        #[derive(Clone, Copy)]
        pub enum Hook {
            $($(#[$only])* $hook,)*
        }

        impl Hook {
            #[cfg(feature = "test-hooks")]
            fn name(self) -> &'static str {
                match self {
                    $($(#[$only])* Self::$hook => $name,)*
                }
            }
        }
    };
}

hooks! {
    AccountsList = "ROUGE_COMPOSITOR_TEST_ACCOUNTS_LIST",
    AliveMs = "ROUGE_COMPOSITOR_TEST_ALIVE_MS",
    AskMs = "ROUGE_COMPOSITOR_TEST_ASK_MS",
    Behind = "ROUGE_COMPOSITOR_TEST_BEHIND",
    Check = "ROUGE_COMPOSITOR_TEST_CHECK",
    CheckMs = "ROUGE_COMPOSITOR_TEST_CHECK_MS",
    CursorDebug = "ROUGE_CURSOR_DEBUG",
    DmabufNode = "ROUGE_COMPOSITOR_TEST_DMABUF_NODE",
    DrawMs = "ROUGE_COMPOSITOR_TEST_DRAW_MS",
    DumpMs = "ROUGE_COMPOSITOR_TEST_DUMP_MS",
    EarlyPicture = "ROUGE_COMPOSITOR_TEST_EARLY_PICTURE",
    Engine = "ROUGE_COMPOSITOR_TEST_ENGINE",
    Entering = "ROUGE_COMPOSITOR_TEST_ENTERING",
    FailRenders = "ROUGE_COMPOSITOR_TEST_FAIL_RENDERS",
    Fault = "ROUGE_COMPOSITOR_TEST_FAULT",
    Fences = "ROUGE_COMPOSITOR_TEST_FENCES",
    FirstClickMs = "ROUGE_COMPOSITOR_TEST_FIRST_CLICK_MS",
    FirstRefuse = "ROUGE_COMPOSITOR_TEST_FIRST_REFUSE",
    Flips = "ROUGE_COMPOSITOR_TEST_FLIPS",
    GuardMs = "ROUGE_COMPOSITOR_TEST_GUARD_MS",
    HeldNoWake = "ROUGE_COMPOSITOR_TEST_HELD_NO_WAKE",
    HoldMs = "ROUGE_COMPOSITOR_TEST_HOLD_MS",
    IdleAfterFile = "ROUGE_IDLE_AFTER_FILE",
    Input = "ROUGE_COMPOSITOR_TEST_INPUT",
    InputDevices = "ROUGE_COMPOSITOR_TEST_INPUT_DEVICES",
    InputRefuse = "ROUGE_COMPOSITOR_TEST_INPUT_REFUSE",
    KeyboardFolder = "ROUGE_KEYBOARD_FOLDER",
    KeyboardRefuse = "ROUGE_KEYBOARD_REFUSE",
    LateMs = "ROUGE_COMPOSITOR_TEST_LATE_MS",
    LauncherMs = "ROUGE_COMPOSITOR_TEST_LAUNCHER_MS",
    Leave = "ROUGE_COMPOSITOR_TEST_LEAVE",
    Memory = "ROUGE_COMPOSITOR_TEST_MEMORY",
    MemoryLookMs = "ROUGE_COMPOSITOR_TEST_MEMORY_LOOK_MS",
    MenuKeyMs = "ROUGE_COMPOSITOR_TEST_MENU_KEY_MS",
    LockStartsMs = "ROUGE_COMPOSITOR_TEST_LOCK_STARTS_MS",
    NoRoundProgram = "ROUGE_COMPOSITOR_TEST_NO_ROUND_PROGRAM",
    OpeningMs = "ROUGE_COMPOSITOR_TEST_OPENING_MS",
    PasteMs = "ROUGE_COMPOSITOR_TEST_PASTE_MS",
    PersonalSetupDrawsMs = "ROUGE_COMPOSITOR_TEST_PERSONAL_SETUP_DRAWS_MS",
    HeavyMb = "ROUGE_COMPOSITOR_TEST_HEAVY_MB",
    PicturesMb = "ROUGE_COMPOSITOR_TEST_PICTURES_MB",
    PictureHelper = "ROUGE_COMPOSITOR_TEST_PICTURE_HELPER",
    PingMs = "ROUGE_COMPOSITOR_TEST_PING_MS",
    PlacesMs = "ROUGE_COMPOSITOR_TEST_PLACES_MS",
    Pointer = "ROUGE_COMPOSITOR_TEST_POINTER",
    PressMs = "ROUGE_COMPOSITOR_TEST_PRESS_MS",
    ReaderKeeper = "ROUGE_COMPOSITOR_TEST_READER_KEEPER",
    ReaderKept = "ROUGE_COMPOSITOR_TEST_READER_KEPT",
    ReaderLateMs = "ROUGE_COMPOSITOR_TEST_READER_LATE_MS",
    ReaderPid = "ROUGE_COMPOSITOR_TEST_READER_PID",
    RecordMs = "ROUGE_COMPOSITOR_TEST_RECORD_MS",
    RecordWriteMs = "ROUGE_COMPOSITOR_TEST_RECORD_WRITE_MS",
    Refresh = "ROUGE_COMPOSITOR_TEST_REFRESH",
    RepeatLimitMs = "ROUGE_COMPOSITOR_TEST_REPEAT_LIMIT_MS",
    RestoreSpeed = "ROUGE_COMPOSITOR_TEST_RESTORE_SPEED",
    ScreensBusy = "ROUGE_COMPOSITOR_SCREENS_TEST_BUSY",
    ScreensDelayMs = "ROUGE_COMPOSITOR_SCREENS_TEST_DELAY_MS",
    ScreensPanic = "ROUGE_COMPOSITOR_SCREENS_TEST_PANIC",
    ScreensRefuse = "ROUGE_COMPOSITOR_SCREENS_TEST_REFUSE",
    Shift = "ROUGE_COMPOSITOR_TEST_SHIFT",
    SetupDrawsMs = "ROUGE_COMPOSITOR_TEST_SETUP_DRAWS_MS",
    ShortcutKeyFolder = "ROUGE_SHORTCUT_KEY_FOLDER",
    ShortcutKeyMs = "ROUGE_COMPOSITOR_TEST_SHORTCUT_KEY_MS",
    Shut = "ROUGE_COMPOSITOR_TEST_SHUT",
    Status = "ROUGE_COMPOSITOR_TEST_STATUS",
    StoreBytes = "ROUGE_COMPOSITOR_TEST_STORE_BYTES",
    SwitcherMs = "ROUGE_COMPOSITOR_TEST_SWITCHER_MS",
    TakenMs = "ROUGE_COMPOSITOR_TEST_TAKEN_MS",
    ToolkitMs = "ROUGE_COMPOSITOR_TEST_TOOLKIT_MS",
    GpuiMs = "ROUGE_COMPOSITOR_TEST_GPUI_MS",
    TypedMs = "ROUGE_COMPOSITOR_TEST_TYPED_MS",
    VoiceUnitDelayMs = "ROUGE_COMPOSITOR_TEST_VOICE_UNIT_DELAY_MS",
    VolumeTool = "ROUGE_COMPOSITOR_TEST_WPCTL",
    WallpaperPartMs = "ROUGE_COMPOSITOR_TEST_WALLPAPER_PART_MS",
    // How long a second of unused.rs's times is.
    ScreenSecondMs = "ROUGE_COMPOSITOR_TEST_SCREEN_SECOND_MS",
    // scanout_check.rs says what each of these orders does.
    #[cfg(feature = "scanout-check")]
    ScanoutCardNode = "ROUGE_SCANOUT_CHECK_CARD_NODE",
    #[cfg(feature = "scanout-check")]
    ScanoutFault = "ROUGE_SCANOUT_CHECK_FAULT",
    #[cfg(feature = "scanout-check")]
    ScanoutNoAsk = "ROUGE_SCANOUT_CHECK_NO_ASK",
    #[cfg(feature = "scanout-check")]
    ScanoutRefuse = "ROUGE_SCANOUT_CHECK_REFUSE",
    #[cfg(feature = "scanout-check")]
    ScanoutRemade = "ROUGE_SCANOUT_CHECK_REMADE",
    #[cfg(feature = "scanout-check")]
    ScanoutSee = "ROUGE_SCANOUT_CHECK_SEE",
    #[cfg(feature = "scanout-check")]
    ScanoutUntold = "ROUGE_SCANOUT_CHECK_UNTOLD",
    WokeByFile = "ROUGE_COMPOSITOR_TEST_WOKE_BY_FILE",
}

pub fn var_os(hook: Hook) -> Option<OsString> {
    #[cfg(feature = "test-hooks")]
    return std::env::var_os(hook.name());
    #[cfg(not(feature = "test-hooks"))]
    {
        let _ = hook;
        None
    }
}

pub fn var(hook: Hook) -> Option<String> {
    var_os(hook).and_then(|v| v.into_string().ok())
}

pub fn is_one(hook: Hook) -> bool {
    var(hook).as_deref() == Some("1")
}

pub fn parsed<T: FromStr>(hook: Hook) -> Option<T> {
    var(hook)?.parse().ok()
}

/// What the test options say, beside what they set in `Args`.
#[derive(Default)]
pub struct Options {
    #[cfg(feature = "test-hooks")]
    control: bool,
    #[cfg(feature = "test-hooks")]
    control_path: Option<std::path::PathBuf>,
}

/// Their part of the usage text.
#[cfg(not(feature = "test-hooks"))]
pub const USAGE: &str = "";
// (`--size WxH` stays in it: by these words the image's check knows a program that has the hooks, which
// the one for people has not.)
#[cfg(feature = "test-hooks")]
pub const USAGE: &str = "\nFor the checks: [--headless [--size WxH]] [--physical-size WxH [--internal]]\n\
    [--scale-way exact|shrink] [--control [--control-path PATH]]\n\
    With --headless no screen is taken, and --start is open where it is not said. The control\n\
    socket's order locks and opens.";

/// Whether `arg` is a test option; its value is taken and set.
#[cfg(not(feature = "test-hooks"))]
pub fn option(_: &mut Args, _: &str, _: &mut dyn FnMut() -> String) -> bool {
    false
}

#[cfg(feature = "test-hooks")]
pub fn option(a: &mut Args, arg: &str, val: &mut dyn FnMut() -> String) -> bool {
    use crate::usage;
    // A width and a height, each from 1 to `most`.
    let pair = |v: String, most: u32| {
        let (w, h) = v.split_once('x').unwrap_or_else(|| usage());
        let (w, h): (u32, u32) = (w.parse().unwrap_or_else(|_| usage()), h.parse().unwrap_or_else(|_| usage()));
        if !(1..=most).contains(&w) || !(1..=most).contains(&h) {
            usage();
        }
        (w, h)
    };
    match arg {
        "--headless" => a.headless = true,
        "--size" => {
            let (w, h) = pair(val(), 16384);
            a.size = (w as i32, h as i32);
        }
        "--physical-size" => a.physical = Some(pair(val(), 100_000)),
        "--internal" => a.internal = true,
        "--scale-way" => a.way = Some(crate::scale::Way::parse(&val()).unwrap_or_else(|| usage())),
        "--control" => a.test.control = true,
        "--control-path" => a.test.control_path = Some(val().into()),
        _ => return false,
    }
    true
}

impl Options {
    /// A control path outside `runtime` is refused.
    pub fn check_control_path(&self, runtime: &Path) -> Result<(), Failure> {
        #[cfg(feature = "test-hooks")]
        if self.control
            && let Some(path) = &self.control_path
        {
            crate::socket_file::inside_runtime(path, runtime).map_err(|e| format!("control socket {}: {e}", path.display()))?;
        }
        #[cfg(not(feature = "test-hooks"))]
        let _ = runtime;
        Ok(())
    }

    /// The control socket, where it was asked for: off otherwise, since it lets any process of
    /// the user read the screen (README, "Security notes"). Its path, and its file's guard.
    pub fn control_socket(
        &self,
        runtime: &Path,
        socket_name: &str,
        handle: &LoopHandle<'static, Comp>,
    ) -> Result<(Option<std::path::PathBuf>, Option<ControlFile>), Failure> {
        #[cfg(feature = "test-hooks")]
        if self.control {
            let path = self.control_path.clone().unwrap_or_else(|| runtime.join(format!("{socket_name}.control")));
            let file = crate::control::listen(&path, runtime, handle).map_err(|e| format!("control socket {}: {e}", path.display()))?;
            tracing::warn!("control socket on at {}: this build can be read by any process of the user", path.display());
            return Ok((Some(path), Some(file)));
        }
        #[cfg(not(feature = "test-hooks"))]
        let _ = (runtime, socket_name, handle);
        Ok((None, None))
    }
}

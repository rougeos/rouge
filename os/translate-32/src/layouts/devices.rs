//! Graphics and controllers.
use crate::border::plain::U64;
use crate::layouts;

layouts! {
    struct DriverVersion64: 64 "struct drm_version" in Header("drm/drm.h") {
        version: [i32; 3] = "version_major version_minor version_patchlevel",
        gap: u32 = "",
        name_length: u64 = "name_len",
        name: u64 = "name",
        date_length: u64 = "date_len",
        date: u64 = "date",
        description_length: u64 = "desc_len",
        description: u64 = "desc",
    }

    struct DriverVersion32: 32 "struct drm_version" in Header("drm/drm.h") {
        version: [i32; 3] = "version_major version_minor version_patchlevel",
        name_length: u32 = "name_len",
        name: u32 = "name",
        date_length: u32 = "date_len",
        date: u32 = "date",
        description_length: u32 = "desc_len",
        description: u32 = "desc",
    }

    struct DeviceName64: 64 "struct drm_unique" in Header("drm/drm.h") {
        length: u64 = "unique_len",
        name: u64 = "unique",
    }

    struct DeviceName32: 32 "struct drm_unique" in Header("drm/drm.h") {
        length: u32 = "unique_len",
        name: u32 = "unique",
    }

    struct GraphicsClient64: 64 "struct drm_client" in Header("drm/drm.h") {
        index: i32 = "idx",
        is_known: i32 = "auth",
        numbers: [u64; 4] = "pid uid magic iocs",
    }

    struct GraphicsClient32: 32 "struct drm_client" in Header("drm/drm.h") {
        index: i32 = "idx",
        is_known: i32 = "auth",
        numbers: [u32; 4] = "pid uid magic iocs",
    }

    /// Waits for the screen's next picture; answers when it came.
    struct NextPicture64: 64 "struct drm_wait_vblank_reply" in Header("drm/drm.h") {
        kind: u32 = "type",
        sequence: u32 = "sequence",
        seconds_or_signal: i64 = "tval_sec",
        microseconds: i64 = "tval_usec",
    }

    struct NextPicture32: 32 "struct drm_wait_vblank_reply" in Header("drm/drm.h") {
        kind: u32 = "type",
        sequence: u32 = "sequence",
        seconds_or_signal: i32 = "tval_sec",
        microseconds: i32 = "tval_usec",
    }

    struct ScreenBuffer64: 64 "struct drm_mode_fb_cmd2" in Header("drm/drm_mode.h") {
        id: u32 = "fb_id",
        rest: [u32; 16] = "width height pixel_format flags handles pitches offsets",
        gap: u32 = "",
        modifiers: [u64; 4] = "modifier",
    }

    struct ScreenBuffer32: 32 "struct drm_mode_fb_cmd2" in Header("drm/drm_mode.h") {
        id: u32 = "fb_id",
        rest: [u32; 16] = "width height pixel_format flags handles pitches offsets",
        modifiers: [U64; 4] = "modifier",
    }

    /// Intel's driver is asked for one number.
    struct IntelParameter64: 64 "struct drm_i915_getparam" in Header("drm/i915_drm.h") {
        which: i32 = "param",
        gap: u32 = "",
        value: u64 = "value",
    }

    struct IntelParameter32: 32 "struct drm_i915_getparam" in Header("drm/i915_drm.h") {
        which: i32 = "param",
        value: u32 = "value",
    }

    /// What a controller or keyboard tells.
    struct InputEvent64: 64 "struct input_event" in Header("linux/input.h") {
        seconds: i64 = "",
        microseconds: i64 = "",
        what: [u16; 2] = "type code",
        value: i32 = "value",
    }

    struct InputEvent32: 32 "struct input_event" in Header("linux/input.h") {
        seconds: i32 = "",
        microseconds: i32 = "",
        what: [u16; 2] = "type code",
        value: i32 = "value",
    }

    /// How a controller shakes. The last field holds an address when the shape is the program's own.
    struct Shake64: 64 "struct ff_effect" in Header("linux/input.h") {
        head: [u16; 7] = "type id direction trigger replay",
        gap: u16 = "",
        shape: [u32; 6] = "u..",
        custom: u64 = "u.periodic.custom_data",
    }

    struct Shake32: 32 "struct ff_effect" in Header("linux/input.h") {
        head: [u16; 7] = "type id direction trigger replay",
        gap: u16 = "",
        shape: [u32; 6] = "u..",
        custom: u32 = "u.periodic.custom_data",
    }

    /// The same, asked of a program that plays the controller.
    struct ShakeAsked64: 64 "struct uinput_ff_upload" in Header("linux/uinput.h") {
        request: u32 = "request_id",
        answer: i32 = "retval",
        effect: Shake64 = "effect",
        before: Shake64 = "old",
    }

    struct ShakeAsked32: 32 "struct uinput_ff_upload" in Header("linux/uinput.h") {
        request: u32 = "request_id",
        answer: i32 = "retval",
        effect: Shake32 = "effect",
        before: Shake32 = "old",
    }
}

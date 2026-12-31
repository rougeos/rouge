//! Who is offered what: one list of every global this compositor makes
//! (docs/proposals/security-context.md, section 2).
//!
//! It is asked when a client is told of the globals and again when it binds
//! one, so a client that guesses a hidden global's number is refused too. A
//! global that is missing here is offered to the shell only: a new one is
//! decided on before an app has it.

use smithay::reexports::wayland_server::Client;

use crate::{clients, shell, state::ClientState};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Rule {
    /// Every client.
    All,
    /// Every client but an app in a sandbox.
    NotApps,
    /// The shell's own pieces.
    Shell,
    /// The desktop's portal service, known by its unit.
    Portal,
    /// The image's Task Manager, by the unit it connected from (quit_orders.rs).
    TaskManager,
    /// Whose toolkit was tried with it, for a person who has added a typing method (toolkit.rs, `comes`).
    TakesText,
}
use Rule::*;

const TABLE: &[(&str, Rule)] = &[
    // What a window is made of (D190).
    ("wl_compositor", All),
    ("wl_subcompositor", All),
    ("wl_shm", All),
    ("wl_seat", All),
    ("xdg_wm_base", All),
    ("zwp_linux_dmabuf_v1", All),
    // T1151, D541: it quits running copies of apps.
    ("rouge_quit_manager_v1", TaskManager),
    // The owner, T511: every app may ask to come forward, and only the
    // person's last press lets it (activation.rs).
    ("xdg_activation_v1", All),
    // The owner, T781: every app is told that something is copied, and what it
    // is only right after the person's press in it (pasted.rs).
    ("wl_data_device_manager", All),
    // The owner, T609. (What is only selected is given to nobody: there is
    // no primary selection here.)
    ("rouge_material_manager_v1", All),
    ("zwp_pointer_gestures_v1", All),
    // The owner, T1672, D487: the window in front, once the person has pressed in it, holds the
    // pointer and reads the mouse's own movement (pointer_hold.rs).
    ("zwp_pointer_constraints_v1", All),
    ("zwp_relative_pointer_manager_v1", All),
    ("wp_presentation", All),
    ("wl_output", All),
    ("zxdg_output_manager_v1", All),
    ("wp_fractional_scale_manager_v1", All),
    ("wp_viewporter", All),
    ("wp_cursor_shape_manager_v1", All),
    ("zxdg_decoration_manager_v1", All),
    ("org_kde_kwin_server_decoration_manager", All),
    ("rouge_window_shape_manager_v1", All),
    // A surface, or parts of it, stays out of captures (T1139; capture.rs). It marks its own surfaces
    // only and learns nothing, so nobody is turned away.
    ("rouge_capture_manager_v1", All),
    // An app names its windows, and finds each where it was (T423; sessions.rs).
    // It learns nothing of another app, and what is kept for it has a bound.
    ("xdg_session_manager_v1", All),
    // An app asks which of its windows are to come back (T426; waiting.rs). It
    // learns of its own ones only. Whether another maker's app may is open
    // (kit/docs/proposals/restoring-apps.md, "Open"): without it, it is started as ever.
    ("rouge_restore_manager_v1", NotApps),
    // Where on the bus a window's menus are (T741; app_menus.rs). Whether an app in a sandbox may say
    // so is the owner's to rule (D184): until then it is not offered this.
    ("org_kde_kwin_appmenu_manager", NotApps),
    // The owner, T1541, D246: a window says that it is a dialog, and modal
    // (T664; dialogs.rs).
    ("xdg_wm_dialog_v1", All),
    // The owner, T1541, D246: a window's handle, for the portal to put a
    // dialog above it (T664; foreign.rs). An app in a sandbox gives its own out and uses none: it has
    // nothing to put above another app's window.
    ("zxdg_exporter_v2", All),
    ("zxdg_importer_v2", NotApps),
    // How its own popup leaves the screen (leaving.rs). The owner, T769, D244.
    ("rouge_popup_exit_manager_v1", All),
    // An app in a sandbox makes no sandbox: the protocol's own rule.
    ("wp_security_context_manager_v1", NotApps),
    // The owner, T764, D241: while the app is seen, with its name in the menu
    // bar and a way to stop it there (awake.rs, and its cap for one app).
    ("zwp_idle_inhibit_manager_v1", All),
    // The same, asked through the portal: what its service says (T1119).
    ("rouge_awake_manager_v1", NotApps),
    // Whether the person just pressed something in an app, asked by the portal service for a web
    // link (press_asked.rs).
    ("rouge_press_manager_v1", Portal),
    // Which window of an app a file dialog goes over, where the app named none, asked by the portal
    // service (parent_asked.rs).
    ("rouge_parent_manager_v1", Portal),
    // A surface above or below every window, and what the shell draws.
    ("zwlr_layer_shell_v1", Shell),
    ("rouge_painter_manager_v1", Shell),
    // Where the dock has the pictures of the minimized windows, which no client gets (pictures.rs).
    ("rouge_window_pictures_manager_v1", Shell),
    // How long a person has been away is private (D184; idle.rs). It has no
    // cap on what one client asks for, because only our own pieces can.
    ("ext_idle_notifier_v1", Shell),
    // Text put into its fields (T1922; text_input.rs).
    ("zwp_text_input_manager_v3", TakesText),
];

/// All that the piece that draws the locked screen is offered (lock_program.rs): a surface, what is in
/// it, and the pointer. Nothing of what is copied, of the person's being there, or of the other apps.
const OF_LOCK: &[&str] = &[
    "wl_compositor",
    "wl_subcompositor",
    "wl_shm",
    "wl_seat",
    "zwp_linux_dmabuf_v1",
    "wp_presentation",
    "wl_output",
    "zxdg_output_manager_v1",
    "wp_fractional_scale_manager_v1",
    "wp_viewporter",
    "wp_cursor_shape_manager_v1",
    "zwlr_layer_shell_v1",
    // The card of the question for a password is on the material (T2380). It learns nothing of
    // what is behind, and no material of the locked screen is drawn (render.rs, `asked`).
    "rouge_material_manager_v1",
    // Our framework does not start without it. A window of it ends the program.
    "xdg_wm_base",
];

fn rule(interface: &str) -> Rule {
    TABLE.iter().find(|(name, _)| *name == interface).map_or(Shell, |(_, r)| *r)
}

/// Whether the client is offered the global of this interface.
pub fn offered(interface: &str, client: &Client) -> bool {
    if shell::draws_lock(client) {
        return OF_LOCK.contains(&interface);
    }
    match rule(interface) {
        All => true,
        NotApps => clients::app_of(client).is_none(),
        Shell => shell::is_shell(client),
        Portal => client.get_data::<ClientState>().is_some_and(|c| c.is_portal),
        TaskManager => client.get_data::<ClientState>().is_some_and(|c| c.app.is_none() && c.app_by_unit.as_deref() == Some(crate::quit_orders::TASK_MANAGER)),
        TakesText => client.get_data::<ClientState>().is_some_and(|c| c.takes_text),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_global_is_listed_once_and_an_unknown_one_is_the_shells() {
        for (i, (name, _)) in TABLE.iter().enumerate() {
            assert!(!TABLE[..i].iter().any(|(n, _)| n == name), "{name} is listed twice");
        }
        for name in OF_LOCK {
            assert!(TABLE.iter().any(|(n, _)| n == name), "{name} is no global of ours");
        }
        assert_eq!(rule("not_a_global_of_ours"), Shell);
        assert_eq!(rule("zwlr_layer_shell_v1"), Shell);
        assert_eq!(rule("rouge_quit_manager_v1"), TaskManager);
        assert_eq!((rule("rouge_parent_manager_v1"), rule("rouge_press_manager_v1")), (Portal, Portal));
    }
}

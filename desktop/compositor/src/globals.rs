//! Who is offered what: one list of every global this compositor makes
//! (docs/proposals/security-context.md, section 2).
//!
//! It is asked when a client is told of the globals and again when it binds
//! one, so a client that guesses a hidden global's number is refused too. A
//! global that is missing here is offered to the shell only: a new one is
//! decided on before an app has it.

use smithay::reexports::wayland_server::Client;

use crate::{clients, shell};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Rule {
    /// Every client.
    All,
    /// Every client but an app in a sandbox.
    NotApps,
    /// The shell's own pieces.
    Shell,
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
    // The owner, T511: every app may ask to come forward, and only the
    // person's last press lets it (activation.rs).
    ("xdg_activation_v1", All),
    // Asked back by the owner (T609): what is copied is to be given at a
    // paste only, a task of its own.
    ("wl_data_device_manager", All),
    // What is copied, read and set with no window: wl-copy and wl-paste, for
    // editors, tmux and scripts (T1008). A program in no sandbox is the person
    // (D183). An app in one copies and pastes in its window only.
    ("ext_data_control_manager_v1", NotApps),
    // The owner, T609. (What is only selected is given to nobody: there is
    // no primary selection here.)
    ("rouge_material_manager_v1", All),
    ("zwp_pointer_gestures_v1", All),
    ("wp_presentation", All),
    ("wl_output", All),
    ("zxdg_output_manager_v1", All),
    ("wp_fractional_scale_manager_v1", All),
    ("wp_viewporter", All),
    ("wp_cursor_shape_manager_v1", All),
    ("zxdg_decoration_manager_v1", All),
    ("org_kde_kwin_server_decoration_manager", All),
    ("rouge_window_shape_manager_v1", All),
    // How its own popup leaves the screen (T769; leaving.rs). An app in a
    // sandbox is not offered it until the owner says so: its popups go at once.
    ("rouge_popup_exit_manager_v1", NotApps),
    // An app in a sandbox makes no sandbox: the protocol's own rule.
    ("wp_security_context_manager_v1", NotApps),
    // The owner, T764, D241: while the app is seen, with its name in the menu
    // bar and a way to stop it there (awake.rs, and its cap for one app).
    ("zwp_idle_inhibit_manager_v1", All),
    // A surface above or below every window, and what the shell draws.
    ("zwlr_layer_shell_v1", Shell),
    ("rouge_painter_manager_v1", Shell),
    // How long a person has been away is private (D184; idle.rs). It has no
    // cap on what one client asks for, because only our own pieces can.
    ("ext_idle_notifier_v1", Shell),
];

fn rule(interface: &str) -> Rule {
    TABLE.iter().find(|(name, _)| *name == interface).map_or(Shell, |(_, r)| *r)
}

/// Whether the client is offered the global of this interface.
pub fn offered(interface: &str, client: &Client) -> bool {
    match rule(interface) {
        All => true,
        NotApps => clients::app_of(client).is_none(),
        Shell => shell::is_shell(client),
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
        assert_eq!(rule("not_a_global_of_ours"), Shell);
        assert_eq!(rule("zwlr_layer_shell_v1"), Shell);
    }
}

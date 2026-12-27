//! The person's key for shortcuts (D257): the logo key, as Command, or Control. The desktop says it
//! through the settings portal, which the renderer's one worker follows for light and dark too: the
//! start waits for nothing, and until the answer the key is Command.

use rune::{AppHandle, DesktopSettingWatch};

use kit_core::protocol::Event;

use crate::host::Host;

const NAMESPACE: &str = "com.rougeos.desktop.keyboard";
const KEY: &str = "shortcut-key";

/// Follows the desktop's word while the watch lives. Only `command` and `control` count.
pub(crate) fn follow(app: AppHandle<Host>) -> DesktopSettingWatch {
    let mut was_control = false;
    rune::desktop_setting(NAMESPACE, KEY, move |value| {
        let is_control = match value.as_str() {
            Some("command") => false,
            Some("control") => true,
            _ => return,
        };
        if is_control == was_control {
            return;
        }
        was_control = is_control;
        // The renderer reads it at each key; the app's code asks the module again.
        rune_core::keys::set_command_is_logo(!is_control);
        kit_core::backend::choose_shortcut_key(is_control);
        crate::emit(Event::CommandKey);
        app.update(|_, _| {});
    })
}

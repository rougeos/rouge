# A key that switches between apps and windows (T2208)

**State: decided** ([D264](../../../decisions/D264-a-row-of-icons-switches-between-apps.md)). The keys
work (the compositor, `desktop/compositor/src/switcher.rs`). The row is drawn by the desktop's program
(`desktop/apps/shell-switcher`; [shell surfaces](../shell-surfaces.md), "The row of apps"); it was first drawn
in a design round (branch `kit/t2208-switcher`, `apps/prototypes/switcher`).

## What the others do

| | Mac | Windows | GNOME |
| --- | --- | --- | --- |
| The key | Command-Tab, between **apps**, the one used last first; Shift for the other way, arrows, Escape or period to cancel ([1], [2]) | Alt-Tab, between **windows**, with thumbnails ([3]) | Super-Tab, between apps, windows grouped under each ([4]) |
| One app's windows | Command-` ([1]) | no key of its own on the page read ([3]) | Super-` ([4]) |
| Other desktops | every app is listed | the desktop in sight only; Task View shows all ([3]) | its settings: apps from every workspace, windows from the one in sight ([5]) |
| Minimized windows | the app is listed, its window stays down; Option at the release brings one back ([6], [7]) | not confirmed | not said on [4] |

What people complain about:

- **Mac:** it goes to an app, not to a window, and a minimized window does not come back ([6], [8]).
  An app on another Space has sometimes changed the menu bar and not the Space ([9]).
- **Windows:** a browser's tabs listed among the windows, so much so that there is a setting to
  leave them out ([3], [10]).
- **GNOME:** a given window is hard to reach under its app, and people give Alt-Tab to windows ([11]).

## What we do

The classic macOS settles most of it ([D63](../../../decisions/D063-the-classic-macos-guidelines-are-the-ux-reference.md)).

- **Command-Tab goes between apps,** the one used last first. A quick tap goes back to the app before,
  with no panel.
- **Held for 150 ms, the panel is there,** whole, with nothing moving in. Tab steps on, Shift-Tab back,
  the arrows move, Escape or period cancels, letting go chooses. A press on an icon chooses it, a
  press outside cancels. The pointer resting on the panel changes nothing.
- **The chosen app comes forward with its windows.** If they are on another desktop, that desktop comes.
- **Command with the key above Tab goes to the next window of the app in front,** at once, with no
  panel; with Shift, back.
- **With Control chosen** ([D257](../../../decisions/D257-command-or-control-for-shortcuts.md)) the keys are
  Alt-Tab, Windows-Tab and Alt with the key above Tab ([command-key.md](command-key.md)).
- **Copy, then switch:** a Command-C with a Command-Tab at its heels still copies (the compositor's
  README).
- **Listed:** what has a window. An app of ours ends with its last window
  ([D225](../../../decisions/D225-an-app-may-outlive-its-last-window.md)); one kept running unseen is not listed.
- **Marks** as elsewhere: an app that does not answer is darkened with a spinner, one that asks for the
  person has its dot. Both can be chosen.
- **Many apps:** the icons of the row and their padding shrink together; when a row would bring an icon
  under 44 pt, the apps split evenly into two rows. One app: the panel holds it alone. None: the key
  does nothing.
- **Two screens:** the panel is on the screen that has the keyboard.
- **Minimized windows** (T780, T2390): an app whose windows are all minimized gets the one used last back, which
  the Mac does not do. If it has another, that one comes and the minimized stay.
- **Left out for now:** Q (quit) and H (hide) in the panel, as there is nothing yet for either to ask.
- **No thumbnails:** they would come late. The overview of windows is T801.

## What the owner chose

"A, and Alt-Tab goes between apps; Let's also support a CMD+` for between windows of the same app, and a
matching shortcut on the windows side." (2026-12-28). A was a row of large icons with the chosen
app's name below; B was a list with each app's front window beside it.

## How it would be built

| Part | Does |
| --- | --- |
| Compositor | Takes the key before any client; no app can ask for it, also not one in fullscreen, with the pointer locked or hung. Keeps apps and windows in the order last used. Steps the selection, switches at the release, does Command-` alone. Says nothing of it in its log |
| Desktop's program | Draws the panel on a layer surface that is kept off the screen and always drawn, as the launcher's is |
| Feed | To the panel: the list (app, windows, answers, asks) at each change, so it is drawn ahead; at a press, the selected place. From it: a choice by the pointer, counted only for a press on the panel |

**Speed.** The switch happens in the compositor, on the screen at the next refresh after the release.
The panel is shown 150 ms after the key, once it has drawn the selection: at a press the compositor
sends the place and waits for the panel's next picture.

**The program slow or gone.** No panel, or one that comes when it has drawn; never a blank or an old one.
The key steps and switches all the same.

**The mark of an app that does not answer:** the panel knows the state when it comes, so it shows the
spinner at once, without the Spinner's 0.3 s of delay.

**What a client sees of the keys:** Command (or Alt) going down, then the keyboard leaving it. It gets
no Tab, and no release of Command before it has the keyboard again.

**To find out when building the row:** that a picture answers the place just sent and no earlier one.

[1]: https://support.apple.com/102650
[2]: https://support.apple.com/guide/mac-help/mchlp2469/mac
[3]: https://support.microsoft.com/en-us/windows/how-to-multitask-in-windows-b4fa0333-98f8-ef43-e25c-06d4fb1d6960
[4]: https://help.gnome.org/users/gnome-help/stable/shell-windows-switching.html.en
[5]: https://raw.githubusercontent.com/GNOME/gnome-shell/main/data/org.gnome.shell.gschema.xml.in
[6]: https://discussions.apple.com/thread/2558444
[7]: https://www.macworld.com/article/1152366/os-x/commandtabminimizedwindows.html
[8]: https://alt-tab.app/cmd-tab-doesnt-switch-windows
[9]: https://discussions.apple.com/thread/3458920
[10]: https://learn.microsoft.com/windows/client-management/mdm/policy-csp-multitasking
[11]: https://bugzilla.gnome.org/show_bug.cgi?id=654645

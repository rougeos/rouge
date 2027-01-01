# 15. The desktop's guarantees to the user

The guiding principles of the desktop's user experience that the owner has given as guarantees: things a user can rely on whatever app is running. They bind the compositor, the shell and the app framework, and each one ends as a check that tries to break it. The principle behind them, in the owner's words: "It's all about predictability."

**Who holds these (owner, 2026-12-17):** "Actually yeah, all of these are meant more for the OS coordinator." They are principles of the operating system, not of the desktop or the app framework alone. The OS coordinator owns them, their open questions and their designs (tasks T114 and T113), and has adopted this file as the place where they are kept (2026-12-18): it is an OS spec, listed among the owner's refinements in the vision ([00-vision.md](00-vision.md)). The desktop's coordinator builds what falls to the compositor, the shell and the app framework (T107 to T111), following those designs.

## Decided

- **The way back to the desktop always works (D84, owner, 2026-12-17).** "I want a consistent way that users can use to always go back to the desktop. An app should never be allowed to fully steal full screen and be unresponsive. In the same way that on the iPad the home gesture ALWAYS works, I want to guarantee to users that they can NEVER get stuck in an app." One reserved action, handled by the compositor before any app sees input; no app can bind, receive or inhibit it; it releases full screen, a hidden or locked pointer and a keyboard grab; it works when the app in front has stopped responding. The action is Command-Escape, or a swipe up with three or four fingers on a touchpad; it shows the desktop itself, and the same again brings the windows back ([D575](../decisions/D575-command-escape-or-a-swipe-up-returns-to-the-desktop.md), owner, 2026-12-31). Record: [D84](../decisions/D084-the-way-back-to-the-desktop-always-works.md). Task T107.
- **No app runs in the background unseen (D85, owner, 2026-12-17).** "Apps cannot run fully in the background without some indicator to the user. That will most likely be a status bar icon at the very least. A user can never be surprised of 'oh there were 10 apps starting at login and running in the background'." The desktop shows the indicator, not the app; what starts at login is as visible as what is left running. Refined the same day: "The 'nothing runs unseen' rule doesn't apply to our own system apps, especially the Files app, as its such a core part of the DE." Record: [D85](../decisions/D085-no-app-runs-in-the-background-unseen.md). Task T108.
- **The desktop always takes priority (D86, owner, 2026-12-17).** "It's all about predictability. A single app should never be able to crash or take over the DE. The DE itself always takes priority." Record: [D86](../decisions/D086-the-desktop-always-takes-priority.md). Task T109.
- **The camera and the microphone never run unseen (D87, owner, 2026-12-17).** "We will also need camera/microphone indicators like on macOS. An app should never be able to silently listen without the user seeing it in some way." The desktop shows the indicator, over a full-screen app too, and no app can suppress it. Record: [D87](../decisions/D087-camera-and-microphone-use-is-always-shown.md). Task T110.
- **A message that something is in use names the app that holds it (D88, owner, 2026-12-17): a principle of the whole OS, listed here because the desktop is one place it shows.** "We should never present dialogs like X port is already in use or Y file is in use and cant be deleted without also naming the responsible app. These messages are useless to users and frustrating." The owner, the same day: "I meant this more as an OS principle than a kit principle." The principle and the system's answer to who holds a thing are the OS coordinator's (task T113); the framework's part is T111. Record: [D88](../decisions/D088-in-use-messages-name-the-responsible-app.md).

Related, decided elsewhere: an app chooses a pointer cursor by kind and supplies a picture only for a cursor that is not a standard one; it may always hide the pointer, and D84 releases it (D83, `specs/13-app-framework.md`).

## What they ask of each part (the desktop coordinator's first reading; the OS coordinator's to design)

The base system's part now has a proposed design: [32-guarantees-base-system.md](32-guarantees-base-system.md) (not decided, not built).

- **The compositor:** takes input first and keeps the reserved action for itself; never blocks on an app; can always draw its own frame; bounds what one app can ask of it.
- **The shell:** runs no app code; takes what apps contribute (menus, status icons) as data; shows what is running without a window and what starts at login.
- **The app framework:** offers an app no way to bind or suppress the reserved action, to set a picture for a standard cursor, or to hide from the indicator. It gives an app a way to ask who holds a file, a port or a device, and its standard error dialog says it (D88).
- **The base system** (the OS coordinator's): the app model that tells which processes belong to which app (`03-app-model.md`), the limits that put the desktop ahead of apps for processor, memory and graphics time, and the services through which an app reaches the microphone and the camera, which is where their use is seen. It also answers who holds a file, a port or a device (D88).

## How they are kept: decided 2026-12-18 (D173)

The owner settled eight choices in how the system keeps these guarantees: devices by permission, an automatic restart of a desktop that stops answering, a dialog when memory runs out, starting at sign-in only through a system dialog with "no" as the default, running with no window only with a status icon, the holder of a thing named by the system and not told to apps, plain names for system parts, and the indicator for screen recording and location too. The record is [D173](../decisions/D173-how-the-guarantees-are-kept-eight-choices.md); the design is [spec 32](32-guarantees-base-system.md), section 7.

## Open

- **Q99, what is left of it:** the action that always returns to the desktop on a touch screen, and how a person learns of Command-Escape (D575).
- **Q200:** what counts as running in the background, what the indicator is and where it sits, and what the user can do from it.
- **Q201:** the list of ways an app could crash, stall or take over the desktop, and what holds against each.
- **Q202:** what the indicator for the microphone and the camera is, where it sits, and whether screen recording and location are shown the same way.
- **Q203:** which "in use" messages are covered, how the holder is found and named, what the message offers, and what is said when there is no app to name.

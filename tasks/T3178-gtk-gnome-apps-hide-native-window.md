---
id: T3178
title: GTK / GNOME apps: hide native window controls and draw Rouge traffic lights on top
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T05:13Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T2535
preview: page Our window buttons in GNOME's apps
---

## Goal

Hide native GTK 3, GTK 4, and libadwaita window buttons while keeping their reserved headerbar room, and draw and handle Rouge's own compositor window controls (traffic lights) in their place.

The owner, 2027-01-01: "Where are we on the task to hide the gnome window controls so that we can display our own?" and "What's the task for Gnome? Create one if not already."

Context:
- Today desktop/portal/src/appearance.rs sets button-layout / gtk-decoration-layout to close,minimize,maximize: (D223), so GNOME/GTK apps show their own circular gray buttons on the top-left.
- Every app already receives our mounted gtk-3.0/gtk.css and gtk-4.0/gtk.css (D243), and GTK windows are rendered at 3/4 scale by the compositor (D235).
- T2535 already proved the CSS-hide + compositor-drawn overlay approach for Chrome and Firefox (waiting on owner preview). T2894 tracks the long-term custom Wayland protocol for exact compositor-drawn window controls.

Scope:
- Trial hiding GTK 3 / GTK 4 / libadwaita window buttons via our mounted gtk.css while keeping exact room (accounting for D235 3/4 scaling) and having the compositor paint and hit-test Rouge's own window controls in that space.
- Check key GNOME/GTK window shapes: standard AdwHeaderBar / GtkHeaderBar apps (light & dark, 1x & 2x), split-view sidebar apps, dialogs/modals with close-only (avoid showing minimize/maximize where absent or misplacing buttons on headerless windows), fullscreen/maximized states, and apps using SSD.
- Evaluate whether CSS-hide + compositor rules cover GNOME/GTK cleanly on their own or if pairing with T2894 (reporting exact button-box geometry & enabled buttons from a small GTK patch in Flatport's GNOME runtime) is needed to avoid misalignment on varied headerbar heights/dialogs.
- Bring real screenshots (Open Page, matching T2535) to the owner to confirm look and alignment before landing.

## Choice

Do we build our own window buttons into GNOME's apps, as on the page?

You asked when GNOME's gray window buttons go away so that ours can stand there. I tried it with the real Files, Text Editor, Calculator and Meld. Press Open Page to see them: our close, minimize and maximize buttons stand where GNOME's were.

In those apps it looks right. But our desktop cannot see inside another app's window, so for now it draws the buttons at one fixed place. In a window that has a Cancel button in that corner, ours cover it.

To solve that, we would change GNOME's library a little, in the copy that the apps from our Flatport store use. Each window then tells the desktop where its buttons are.

In both cases, a dialog that GNOME draws inside a window keeps its gray close button for now.

1. Build it: apps from Flatport get our buttons, in the right place. We carry our change along each time GNOME brings a new version, about twice a year. A GNOME app from anywhere else keeps its gray buttons.
2. Leave it: every GNOME app keeps its gray buttons, and there is nothing to maintain.

Lean: 1

## Done when

- [ ] Trial with real GTK 3, GTK 4, and libadwaita apps (standard headerbar, split sidebar, close-only dialog, fullscreen, light/dark, 1x & 2x) completed and shown to the owner via Open Page
- [ ] Compositor + gtk.css (and T2894 integration if needed) hides native GNOME/GTK window buttons and renders working Rouge traffic lights with accurate hit-testing, hover, inactive, and fullscreen behavior
- [ ] Automated compositor/GTK visual and interaction checks pass on both architectures and verified on real hardware

## Log

- 2027-01-02T04:17Z t3178-gnome-buttons: trial pushed (kit/t3178-gnome-buttons, 914899db05). Two hosted jobs running, 1x and 2x: GTK 3, GTK 4 and libadwaita apps, own buttons shown / hidden / ours drawn by one rule.
- 2027-01-02T04:44Z t3178-gnome-buttons: first runs passed at 1x and 2x (163 scenes each). Header bars of the usual height: our lights sit where GNOME's buttons were, and close and maximize work. Wrong with one fixed place: taller bars, bars without window buttons, windows with no bar, and dialogs drawn inside the window lose their Close. Second run: real dark mode and two fixes to try.
- 2027-01-02T05:02Z t3178-gnome-buttons: trial finished (kit/t3178-gnome-buttons, ceb92b4cb5), 1x and 2x, light and real dark, GTK 3, GTK 4 and libadwaita.
  - Usual header bars: our lights sit where GNOME's were; close, maximize, restore and a dialog's Close work; full screen shows none.
  - Opacity alone hides their buttons; dialogs drawn inside a window keep GNOME's Close by one more line.
  - Still wrong with one fixed place: taller bars (lights 13 points high), and windows with a frame but no window buttons (lights drawn over the app's controls or text). The compositor cannot tell these: T2894's report of place and buttons is needed for them.
  - Pictures are with the coordinator, not yet shown to the owner.
- 2027-01-02T05:12Z t3178-gnome-buttons: confirmed on GTK 3 and GTK 4 (head ae0ee04fe2): a press just right of our third light hits GNOME's hidden maximize button and fills the screen. A real build must take presses over the whole hidden room, or draw our lights with GNOME's spacing.
- 2027-01-02T05:13Z preview: page Our window buttons in GNOME's apps
- 2027-01-02T05:13Z Coordinator: looked at the trial's pictures of Files, Text Editor, Calculator, Meld, the dialogs and the two cases that go wrong. It looks right on ordinary bars. The fixed place is not built as it is: it covers a Cancel button in that corner, and GNOME's hidden maximize button still takes presses beside ours.
  - The way on is T2894: the window says where its buttons are. Its first piece is the written protocol
  - The trial's branch never goes to main
- 2027-01-02T05:13Z asked: Do we build our own window buttons into GNOME's apps, as on the page? You asked when GNOME's gray window buttons go away so that ours can stand there. I tried it with the real Files, Text Editor, Calculator and Meld. Press Open Page to see them: our close, minimize and maximize buttons stand where GNOME's were. In those apps it looks right. But our desktop cannot see inside another app's window, so for now it draws the buttons at one fixed place. In a window that has a Cancel button in that corner, ours cover it. To solve that, we would change GNOME's library a little, in the copy that the apps from our Flatport store use. Each window then tells the desktop where its buttons are. In both cases, a dialog that GNOME draws inside a window keeps its gray close button for now. (1: Build it: apps from Flatport get our buttons, in the right place. We carry our change along each time GNOME brings a new version, about twice a year. A GNOME app from anywhere else keeps its gray buttons.; 2: Leave it: every GNOME app keeps its gray buttons, and there is nothing to maintain.)

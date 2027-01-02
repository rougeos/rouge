---
id: T3178
title: GTK / GNOME apps: hide native window controls and draw Rouge traffic lights on top
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T01:18Z
parent: T2535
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

## Done when

- [ ] Trial with real GTK 3, GTK 4, and libadwaita apps (standard headerbar, split sidebar, close-only dialog, fullscreen, light/dark, 1x & 2x) completed and shown to the owner via Open Page
- [ ] Compositor + gtk.css (and T2894 integration if needed) hides native GNOME/GTK window buttons and renders working Rouge traffic lights with accurate hit-testing, hover, inactive, and fullscreen behavior
- [ ] Automated compositor/GTK visual and interaction checks pass on both architectures and verified on real hardware

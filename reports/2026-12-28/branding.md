---
date: 2026-12-28
area: branding
coordinator: branding-coordinator
---

# Branding, 2026-12-28

## In short

Open T1645 in Tasks to try the whole desktop, including the menu bar, window tiling and lock screen. The tour follows a postcard through an agent sorting its photos and a system rollback that leaves the work intact.

The most useful feedback now is where the tour still leaves you wondering why you would choose this operating system. The new homepage is in review. The public site has not changed to this design.

## Landed on main

- Website previews gained Back and Forward controls, keyboard shortcuts and history across page changes (T2350). The navigation checks passed.
- Tasks can show a hosted page or a separate local website beside its discussion (T2375). The off-screen checks passed. Kit still needs confirmation of Open Page in the running app.
- A slow preview gets two minutes for Vite to serve the first page and three minutes for the window to open (T2388). A 47-second test succeeded. A server that exited immediately reported failure within 15 seconds.
- The site now loads each page’s text separately and generates decision pages once per build (T2122). The homepage and guide each downloaded 34.6 KB less font data. The phone recovery screen looked identical with JavaScript disabled. The clean web build passed.

## In progress

- Branding put five Cosmos openings side by side in T1663. Compare any two at the same section. The sample browser windows still depend on the layout review in T2058.
- T2374 shows six proposed feature icons on the site and in a Settings example. The drawings passed the app icon checks. Native Settings is unchanged.
- The guide (T1649), audience pages (T1665) and decision archive (T1669) remain open for review. The Flatpak coordinator owns the FlatPort catalog preview (T2372).

## Waiting on the owner

- T1956 asks how to approach Epic about Easy Anti-Cheat. No message has been sent.
- T1675 asks which names to translate and what to call the focused agent mode.
- After the homepage, the most helpful design choices are a Cosmos opening in T1663 and which symbols are recognizable at sidebar size in T2374.

## Problems and bottlenecks

One homepage render took 6.5 seconds after connecting. The old launcher cancelled that request every 1.5 seconds. It now lets the first render finish and logs both times.

Four heavy builds ran together during testing. One hidden window still stalled after Vite responded. The lead asked the teams to run those builds in sequence. As load eased, the homepage and discussion opened in 18.5 seconds.

## Next

Apply the homepage feedback first. As each design joins the site, check that its styles, fonts and translations load only where needed (T2122).

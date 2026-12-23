---
id: T607
title: Review of Omarchy: what people love, and what we could bring
status: in-progress
owner: research agent
area: kit
created: 2026-12-23
updated: 2026-12-23T03:34Z
---

## Goal

The owner, 2026-12-22, to the coordinator:

"Let's do a review or Omarchy. What people love about it. And a list of things we could think of bringing. No actual faetures/code for now, just a task so that I can decide if there are things to pull."

Omarchy is an opinionated Linux setup built on a rolling distribution and a tiling compositor, with its own defaults, themes, key bindings and menus.

The work is a review from public sources only: what it is, what people who use it say they love, what they complain about, and from that a list of things we could think of bringing, each with what it would mean here and which area it would fall to (the desktop, the base system, the apps).

No feature and no code comes out of this task. Its result is a question in the owner's inbox, with the list, so that the owner decides what, if anything, to pull.

## Done when

- [ ] The review: what it is and how it is put together, from its own public documentation
- [ ] What people love and what they complain about, each point with where it was read
- [ ] The list of things we could bring: for each, what it is, why people like it, what it would mean here, which area, and whether it fits what is already decided
- [ ] The question is in the owner's inbox with the list; nothing is built

## Log

- 2026-12-23T03:27Z Part A done: what Omarchy is, from its own site, its manual (version 4, in its repository) and its last two release posts.
  - Built on Arch Linux, the Hyprland compositor and a shell of its own on Quickshell; version 4.6 of 2026-12-02 is current (4.0 on 2026-08-14, 4.5 on 2026-11-04).
  - Sources so far: omarchy.org and its news feed, 4.5 and 4.6 posts, 14 chapters of the manual, the repository page, one news search. Next: reviews and long discussion threads.
- 2026-12-23T03:29Z The coordinator, 2026-12-22: created on the owner's word and handed to a research agent. Public sources only, nothing of this project in any search; no code, no feature. The result comes back as a question in the owner's inbox.
- 2026-12-23T03:32Z Parts B and C read: what people love and what they complain about.
  - About 25 written reviews and blog posts (2025-08 to 2026-12), 11 discussion threads (Hacker News, Framework's forum, NixOS's and EndeavourOS's forums, Tildes, Lemmy and others), 6 discussions in the project's own repository.
  - Refused automated reading, not worked around: Reddit, DistroWatch, a paid gateway in front of The Register, Medium, Phoronix, one Lemmy instance, one French blog.
  - Next: the list of things we could bring, checked against the specs.
- 2026-12-23T03:33Z Result, 1 of 6: Omarchy in five lines.
  - Omarchy is a Linux distribution started in June 2025 by the creator of Ruby on Rails (David Heinemeier Hansson): Arch Linux, the Hyprland tiling compositor, a desktop shell of its own built on Quickshell, and a large set of chosen apps, themes and key bindings. MIT license.
  - It calls itself "omakase" (the chef chooses) and, since version 4, "the malleable OS for the age of agents". Current version 4.6, released 2026-12-02. A foundation pays for it, with about $24 million pledged according to its own site.
  - What people love most: it hands you a finished, good-looking, keyboard-driven system a few minutes after install, where a theme, a setting or a new app is one key or one menu away. A review on dev.to, 2026-05: it "picks good defaults and hands you a system that's ready to work a few minutes after boot."
- 2026-12-23T03:34Z Result, 2 of 6: what people love, by theme (how often met: many is 6 or more independent sources, a few is 3 to 5).
  - A finished system on day one (many). Reviews praise not having to configure anything: "it already did 95% of the path for me" (a blog, 2025-08); "I wasn't spending time configuring anymore" (a blog, coming from KDE, 2025-11); "a complete and opinionated config that demos a holistic example" (a user on the NixOS forum). Fast installs with Wi-Fi, Bluetooth and audio working are praised by Techaeris (9.1/10, 2026-08) and ArchBang. Reinstalling is easy too: "I can wipe the machine and have everything configured again in a few minutes" (dev.to).
  - Keyboard flow, and a system that teaches its keys (many). "Everything is just a keybinding away" (a blog, 2026-09). One key (Super+K) lists every shortcut, filters as you type and runs the one picked; the menu's search shows where each result lives (Starry Hope guide, 2026-09). The manual calls Super+K the one shortcut to memorize. The project's author, 2025-08: "everything is controlled through a single, unified system."
  - The look, and changing it in one action (many). "the look-and-feel of the operating system is superb" (dev.to, 2026-01); "the switch is instant" (dev.to, 2026-05); "Everything updates" across terminal, borders and bar (a blog, 2025-11); "Nothing feels tacked on" (Techaeris, 2026-12). One dissent: a commenter on a blog found the look garish.
  - Fun and ownership (a few). "wildly fun" (a blog, 2026-09); "I never thought that an OS can be customizable to my liking" (ssp.sh, 2025-08); community plugins are "arguably the best thing about Omarchy" (a review, 2026-09).
  - Developer defaults and agents in the system (a few). Neovim, language version manager and Docker ready (a blog, 2025-08). On Hacker News, 2026-12: "I haven't enjoyed a Linux distro this much in probably ever", liking that an agent changes key bindings and configs for them. A user on Tildes: "If the application you need doesn't exist, have your OS create it for you" is "a pretty cool approach". Counterpoint: some users refused version 4 because of the agents (It's FOSS, 2026-08).
  - A way into Linux, and a fast pace (a few). "all of this DHH pushing convinced me to try out Linux" (Hacker News, 2025-08); "a gateway drug for people using Windows or Mac" (quoted by Cloudzy from Reddit). Techaeris calls the change over eight months "a remarkable turnaround". It runs well on old hardware (dev.to, 2026-01).
- 2026-12-23T03:34Z Result, 3 of 6: what people complain about, or leave over.
  - Hardware and stability on real machines (many). A blogger's eight months: graphics crashes, a keyboard dead after resume, hibernation that fails, Wi-Fi slowed by a firmware update (ssp.sh, 2026-02). Wi-Fi did not work out of the box on three machines (a blog, 2026-04). Updates broke two machines out of two (dev.to, 2026-01). The project's most active discussion: the correct password rejected at the lock screen, 98 participants since 2025-09, still reported on 2026-12-17. The manual says suspend "may not work consistently on some hardware".
  - Updates that change what you set up (several). Key bindings changed and clashed with the user's own; new tools and AI agents installed without asking, "the straw that broke the camels back" (dev.to, 2026-01). "Opinionated updates" after an opinionated install (a user quoted by Cloudzy). A discussion in the project, 2026-11: defaults changed on existing installs; the new file manager lacks basics. The manual: an update can put a config back to the original, keeping the person's copy beside it.
  - Too much in the box, and no minimal install (several). A request for a minimal install had 70 votes; the author's answer, 2025-10: "Bare mode is not coming back", citing the principle "defaults over decisions". Others call the bundle bloat or "a showcase", and note proprietary and commercial apps in it.
  - Tiling, keys and a blank desktop (several). A blogger left after about 16 hours: "I just couldn't get my head around the tiling manager!" (2025-12). The empty desktop with no dock may intimidate Windows and Mac users (Techaeris). "questioned my decision multiple times" (a blog, 2025-11). Omarchy's own answer: floating windows, title bars and a dock in 4.5 (2026-11), "an on-ramp for anyone arriving from macOS or Windows".
  - Settings live in text files; it is for developers (several). A non-developer reviewer found editing config files in the terminal editor frustrating, and lost Caps Lock to a default mapping (2026-09). Hacker News: "not beginner friendly". The manual: no screen reader, on-screen keyboard or sticky keys.
  - Security posture (several). Until 4.0.1 (2026-08) the default user was in the Docker group, so any program of the user could become root; reported privately and fixed fast (the finder's write-up), with 548 comments on Hacker News. A forum thread at Framework (2025-11) listed a firewall not actually on before 3.1.0, SSH defaults, scripts piped from the web, and ad-hoc shell scripts instead of packages. "a vibe coded distro" (Hacker News).
  - The author's public statements and the money (many). Several writers and forums say they avoid it because of the author's politics (Tedium, Tildes, Lemmy, AlternativeTo comments, a Framework thread). Reported here as a reason people give, not judged.
  - "Not new" (a few): curation of existing parts, "not yet a paradigm shift" (a blog, 2026-09); "basically just a fancy install script" (quoted by Cloudzy).

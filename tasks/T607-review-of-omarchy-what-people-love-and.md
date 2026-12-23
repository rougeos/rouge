---
id: T607
title: Review of Omarchy: what people love, and what we could bring
status: done
owner: research agent
area: kit
created: 2026-12-23
updated: 2026-12-23T11:02Z
---

## Goal

The owner, 2026-12-22, to the coordinator:

"Let's do a review or Omarchy. What people love about it. And a list of things we could think of bringing. No actual faetures/code for now, just a task so that I can decide if there are things to pull."

Omarchy is an opinionated Linux setup built on a rolling distribution and a tiling compositor, with its own defaults, themes, key bindings and menus.

The work is a review from public sources only: what it is, what people who use it say they love, what they complain about, and from that a list of things we could think of bringing, each with what it would mean here and which area it would fall to (the desktop, the base system, the apps).

No feature and no code comes out of this task. Its result is a question in the owner's inbox, with the list, so that the owner decides what, if anything, to pull.

## Choice

The review of Omarchy is in (the six log entries of this task, with sources). Which of these, if any, do you want pulled in as tasks?

In brief. Omarchy is an opinionated Linux setup: a rolling distribution, a tiling compositor, its own shell, chosen apps, themes and key bindings. What people love most: minutes after install it is a finished, good-looking, keyboard-driven system, and any theme, setting or app is one key or one menu away. What they complain about most: hardware and update breakage, updates that change what they had set up, settings in text files, and security defaults.

The list, best first (the order is the research agent's; the numbers are for your answer):

(1) Updates never quietly change what a person chose: a changed value is never overwritten, a new default reaches an existing machine as one offer, an added app is announced. A rule for the base, the apps and Settings. Small as a rule.

(2) One key shows every shortcut, searchable, and runs what is picked; search says where each thing lives in the menus. Our command system already holds what it needs. Small to medium, with the launcher.

(3) A change of look is one action that reaches everything: accent, light or dark, wallpaper, other toolkits' colors, and the boot, sign-in and lock screens. Colors only, no restyled shapes. Medium.

(4) A power panel that tells the truth: battery health, what the last sleep used, a day of history, a charge limit. You asked for the graph and the health already; this adds the sleep report and the limit. Medium.

(5) Every desktop and Settings action reachable as a structured command, behind permissions, for agents and scripts. Large.

(6) Always show a state that lowers protection (remote control, screen recording). Small each.

(7) A hardware check anyone can run, and crashes that explain themselves. Medium.

(8) Hotel and airport Wi-Fi sign-in in its own window, closed once online. Small to medium.

(9) Screenshot extras: scrolling capture, text from a region, redaction. With the capture tool already decided.

(10) A layout per workspace (tiling, scrolling, floating), one key to switch. Large; a data point for the tiling mode.

(11) Try from the installer, install in seconds, set a machine up for someone else. Medium.

(12) Clipboard history with pictures, skipping password fields. Medium.

(13) Agent usage limits in one place, one instructions file for every harness. Medium.

(14) A website installed as an app. Would reopen a decision.

(15) A key that drops a terminal or agent console from the top of the screen, into a sandbox. Small.

(16) SSH keys held by the machine's security chip. Medium.

Considered and not to bring (reasons in the log): tiling and a blank desktop by default, settings as text files, a package manager, passwordless switches, agents with no stops, shell plugins that run code in the desktop.

The coordinator's own lean: (1), (2), (4), (8) and (12), and (3) as an Appearance page in Settings. Each would become a task in its area; nothing is built from this answer alone.

1. The coordinator's lean: 1, 2, 3, 4, 8 and 12 become tasks
2. I pick: I answer with the numbers
3. Nothing for now; keep the review for later

Lean: 1

## Answer

- 2026-12-23T10:58Z option 2: I pick: I answer with the numbers; 1. We will try not to disturb user's choices, but I would not make this a core principle. 2. One key shows shortcuts is nice to add to the framework. Having an app's menu items show in the quick launch is a nice add (let's try it!). 3. We might have some "look" packages like this, but not a requirement for launch. 4. Yes, let's have a comprehensive battery/power panel in settings. 5. We will need to have a system MCP that will expose some of this, but that will come with the agents app. 6. We had already planned system indicators for mic/camera and also screen recording and others, so yes, part of the same system. 7. Yes, but not in the critical path for launch. 8. Yes, like macOS. 9. We will need a comprehensive screenshotting tool. We can add these to the future task. We'll discuss the exact feature set when work starts on it. 10. We already planned on having tilling mode. So yes to quick switching between modes. Add to the spec for tilling/multi desktop. 11. We will try to have easy ways for people to test (VM on mac, bootable USB) but not in critical path. We will also ship our own tool to make bootable USB, made with our UI framework. 12. Yes eventually, not in the critical path for launch. Make a note of it. 13. Yes, we'll re-use the Studio system for the agent app. One more thing I'd like to do: offer load balancing between subscriptions (auto-switch when approaching limits). 14. Not for now. Might be part of the browser work at some point. 15. We will have quick modes to go into agent mode and even skydive mode (already mentioned in a file somewhere, find it). Let's also plan for maybe a quick new terminal and let's add more details about how Omarchy does it. 16. That would be great yes. Like I can use the keychain for SSH passwords. But will be part of dev envs. Background agents: openclaw lite, yes. Part of the agents app. Not in critical path. Settings as text files: already part of the plan. Shell plugins: not for now.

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
- 2026-12-23T03:34Z Result, 4 of 6: things we could bring, best first (the order and the fit are the research agent's judgment).
  - Why the top five are on top: 1 answers the commonest reason people leave and costs little; 2 and 3 are the most praised things, and pieces we already have (the command system, the accent and D223's colors) hold most of what they need; 4 serves our one non-negotiable, sleep and power (D119); 5 is the agent-first desktop of the vision.
  - 1. Updates never quietly change what a person chose. In Omarchy an update sometimes resets settings, moves key bindings or adds apps; its 4.6 began giving new defaults to new installs only, with a one-time offer to existing ones. Here: a written rule for the base, the core apps (D191) and Settings: a value the person changed is never overwritten, a new default reaches an existing machine as one offer, an added app is announced. Area os, kit, apps. Fits as is; near D185 in spirit. Small as a rule; later cost depends on settings knowing which values the person set.
  - 2. One key shows every shortcut, searchable, and runs what is picked; search shows where a thing lives. Here: the command system (T094, D220) already holds each command's shortcut and menu place; the launcher (D99) or a help panel could search the system's and the focused app's commands and show the menu path, as Settings search will. Area kit. Fits; belongs in the launcher's open design (Q168). Small to medium once the launcher exists.
  - 3. A change of look is one action, and reaches everything. An Omarchy theme recolors shell, terminal, editor, browser, lock, sign-in and boot screens, icons and wallpaper at once; someone else's theme is installed as color files only, never code. Here: one Appearance choice joining the accent (D62), light or dark, wallpaper and other toolkits' colors (D223), reaching the lock and sign-in screens and Terminal. Area kit (os for boot and sign-in screens, apps for Terminal). Fits as an option; D223 rules out restyling shapes, so colors, accent, wallpaper, not full themes. Medium.
  - 4. A power panel that tells the truth. Omarchy 4.6 shows battery health, what the last sleep used, 24 hours of battery and screen time, a charge limit with a one-time full charge for travel, and power profiles for battery and mains. Not much praised yet (new); chosen for D119. Here: the sleep spec (22) already reads what the last sleep did; Settings and the Control Center (D210) would show it. Area kit, os, mac. Fits; check against the Settings design (T372). Medium; depends on what each laptop exposes.
  - 5. Every desktop and settings action reachable as a structured command, for agents and scripts. Omarchy states that everything its menu and keys do is a command, many with JSON output, and agents use it. Here: not a shell (no host terminal, pillar 6) but an interface behind permissions, built on Settings' stable page and control ids (spec 18) and the command system. Area kit, os. Fits the vision; agents reaching config needs the permission the vision names. Large.
  - 6. Always show a state that lowers protection. Omarchy's bar marks in red passwordless modes and a remote-control session; a camera mark appears while it is in use. Here: extends D87 (camera, microphone) to remote control, screen recording and any switch that weakens protection; part of Q202. Area kit, os. Fits. Small per mark once the bar exists.
  - 7. A hardware check anyone can run, and crashes that explain themselves. Omarchy's rollcall reports pass or fail for Wi-Fi, Bluetooth, audio, backlight, touchpad, graphics and battery, and a menu item reloads a device that stopped; a crash notice offers to have the person's agent read the dump. Here: a check page in Settings (useful for the lab and the Mac variant too); crash help tied to error reporting (D138, Q129) with consent. Area os, kit, mac. Fits. Medium.
  - 8. Hotel and airport Wi-Fi sign-in: the network is marked, the sign-in page opens in its own window and closes when online, a VPN exit node is paused meanwhile. Area os, kit. Fits; not planned that I found. Small to medium.
  - 9. Capture extras, as a checklist for D161: scrolling capture, text from a region, redaction, numbered marks, a pinned preview, color picker, QR read; recording with a choice of audio, a webcam overlay, loudness evened out. Area kit or apps. Already planned (D161); these are candidates beyond macOS. Each small to medium.
  - 10. A layout per workspace (tiling, scrolling or floating), switched by one key and shown in the bar. Tiling is loved by those who stay and is the first reason others leave. Here: a data point for the tiling mode's open scope (D172, Q167 e). Moving windows by key in tiling would need D202 reopened or scoped. Area kit. Fits as an option. Large.
  - 11. Try from the installer without installing, install in seconds from an image, and set a machine up for someone else (name, password and keyboard left to the new owner's first start). Area os, apps (Onboarding, Q502). Fits. Medium.
  - 12. Clipboard history with pictures, skipping password fields. Area kit. Not decided anywhere I found. Medium.
  - 13. For people with several agents: usage limits in one place, one personal instructions file shared by every harness, account switching. Area: the agent manager's (pillar 7; the coordinator's call which). Fits. Medium.
  - 14. Install a website as an app with its own window, icon and shortcut. Here: a browser feature later (D69); listing such sites as apps in the dock and launcher would need the "no web apps as a kind of app, for now" line (spec 13, D69 refined) reopened. Area apps, kit. Medium, after the browser.
  - 15. A key that drops down a terminal or an agent console from the top of the screen. Here: an option of Terminal (D502, Q150), into a sandbox, never the host. Area apps. Small.
  - 16. SSH keys held by the machine's security chip, usable but never copied off it. Here: the keychain (Q180) and the developer environments. Area os. Fits as an option. Medium.
- 2026-12-23T03:34Z Result, 5 of 6: things considered and not to bring (the research agent's judgment).
  - Tiling and a blank desktop by default. Conflicts with D80 and D63; Omarchy itself added floating windows and a dock in 4.5 for newcomers.
  - Settings as text files edited by hand, and "reinstall the configs" as the way back. Against our Settings direction and pillar 6 (no host terminal); a non-developer reviewer's main frustration.
  - A package manager with an update script that blocks the real one. Conflicts with D18 (no package manager in the image); our image updates already roll back whole, which Omarchy's snapshots do not (its configs and migration records sit outside them).
  - Snapshots on the same disk as the only safety net. Its manual says it does no backup; for us off-machine backup is a launch feature (D100).
  - Passwordless login (the disk key put in the boot image) and passwordless root switches. Against the integrity guarantee and per-user encryption of the vision.
  - The user in the Docker group by default. It made any program root until 4.0.1; D400 already chose per-user Podman.
  - Agents started in "don't stop to ask" mode with reach into system configuration. The vision gives agents the user's files, not config or apps, unless permitted.
  - Commercial services bound to keys and shipped as default web apps. A product for others should not tie its keys to particular vendors.
  - Shell plugins that run code inside the desktop. Against D86 (the desktop always takes priority) and the integrity guarantee; any extension model would be a decision of its own.
  - Removing a feature from everyone because it fails on some machines (Suspend left the menu in 2025-12 and came back as an opt-in). For us sleep is fixed per machine, not hidden (D119).
  - Four-modifier key chords (for example Super+Shift+Ctrl+Alt+C). Classic Mac guidelines (D63) favor few, memorable shortcuts.
- 2026-12-23T03:34Z Result, 6 of 6: what could not be confirmed, and the sources.
  - Not confirmed: the exact date of 4.0 (mid-August 2026; the 2026-08-14 in the first log entry came from a search summary, not a page read); the date of 4.6.2; how many questions the installer asks (the site says five, the manual does not say); the number of themes (site 22, manual 23, the older manual eleven); whether every menu item has a command (the manual implies it); how Bluetooth pairing and printing work (not in the chapters read); the snapshot filesystem (not named in the manual); adoption (no reliable numbers, the site claims 1.5 million downloads); funding figures, which differ by date.
  - Key bindings changed between versions 3 and 4 (Super+Space was the launcher, is now the menu), so third-party guides disagree.
  - Not read, refused automated reading and not worked around: Reddit, DistroWatch, The Register (a paid gateway), Medium, Phoronix (release dates come from search summaries), korben.info, one Lemmy instance. The Lobsters thread on the root flaw was not read. No video was watched.
  - Sources read: about 60 pages. 33 of the project's own (site, news feed, two release posts, 21 manual chapters, the repository, two of its author's posts, six discussions); 24 written reviews, blog posts and articles; 11 discussion threads, several of them short.
  - Project: https://omarchy.org/ ; https://omarchy.org/news/2026/12/omarchy-4-6 ; https://omarchy.org/news/2026/11/omarchy-4-5 ; https://github.com/omacom/omarchy/tree/quattro/manual ; https://learn.omacom.io/2/the-omarchy-manual ; https://world.hey.com/dhh/omarchy-is-out-4666dd31 ; https://world.hey.com/dhh/omarchy-is-on-the-move-8f848fa4
  - Project discussions: https://github.com/omacom/omarchy/discussions/1155 ; /1469 ; /3871 ; /18415 ; /2247 (same address, other numbers)
  - Reviews and articles: https://www.ssp.sh/blog/linux-omarchy-the-good-bad-and-fixable/ ; https://www.ssp.sh/blog/macbook-to-arch-linux-omarchy/ ; https://techaeris.com/2026/08/25/omarchy-quattro-review-year-linux-desktop/ ; https://techaeris.com/2026/12/15/omarchy-linux-theming/ ; https://jaspermacleod.bearblog.dev/omarchy-quattro-review/ ; https://world.hey.com/zwilke/one-week-on-omarcy-quattro-728a477d ; https://world.hey.com/merovex/omarchy-is-history-it-is-not-yet-a-paradigm-shift-0a434ae8 ; https://dev.to/fstrube/is-omarchy-any-good-3069 ; https://dev.to/guilherme44/why-i-traded-my-custom-opinionated-linux-for-omarchy-5i ; https://dev.to/vikkio88/omarcacca-2g8p ; https://vkhangpham.github.io/the-omarchy-experience/ ; https://scottspence.com/posts/switching-to-endeavouros-from-omarchy ; https://blog-hero.pages.dev/posts/2025-11-01-migrating-manjaro-kde-to-omarchy/ ; https://archbang.org/2025/09/27/omarchy-review-arch-linux-hyprland-iso/ ; https://akitaonrails.com/en/2025/08/29/new-omarchy-2-0-install/ ; https://www.layer3labs.io/guides/omarchy-explained ; https://tedium.co/2025/10/13/omarchy-linux-distro-commentary ; https://mjtsai.com/blog/2026/08/26/omarchy-and-omacom-foundation/ ; https://itsfoss.com/news/omarchy ; https://itsfoss.com/news/omarchy-ai-agent-focus.md ; https://cloudzy.com/de/blog/why-omarchy-is-hyped-and-hated/ ; https://www.starryhope.com/linux/omarchy-first-keys/ ; https://www.starryhope.com/linux/omarchy-floating-windows-dock/ ; https://0xcc.io/posts/omarchy-root-creds/
  - Threads: https://news.ycombinator.com/item?id=45001434 ; https://news.ycombinator.com/item?id=49499854 ; https://news.ycombinator.com/item?id=50671007 ; https://news.ycombinator.com/item?id=49900381 ; https://community.frame.work/t/omarchy-is-not-a-secure-distribution-and-should-be-taken-off-the-linux-installation-options/77363 ; https://discourse.nixos.org/t/omarchy-and-nixos/69851 ; https://forum.endeavouros.com/t/omarchy-and-updates-package-installs/82432 ; https://tildes.net/~tech/1we2 ; https://lemmy.world/comment/25786255 ; https://alternativeto.net/news/2026/11/omarchy-4-5-adds-floating-desktop-mode-apple-silicon-support-and-major-ai-agent-upgrades ; https://lunduke.substack.com/p/omarchy-20-released-arch-hyprland/comments
  - The research agent has finished; nothing was built and no file outside the board was changed. The question to the owner is the coordinator's to put.
- 2026-12-23T03:36Z The coordinator, 2026-12-22: the review is in, as the six entries above; read by the coordinator, and the decisions and questions it cites checked against the index.
  - One correction from the agent: the date it gave for version 4.0 in its first entry came from a search summary, not a page it read; it is unconfirmed.
  - About 60 pages read, the project's own and independent ones; several sites refused automated reading and were not worked around, and no video was watched. Every figure about Omarchy is as those pages gave it.
  - Nothing was built. The question is put to the owner.
- 2026-12-23T03:36Z asked: The review of Omarchy is in (the six log entries of this task, with sources). Which of these, if any, do you want pulled in as tasks? In brief. Omarchy is an opinionated Linux setup: a rolling distribution, a tiling compositor, its own shell, chosen apps, themes and key bindings. What people love most: minutes after install it is a finished, good-looking, keyboard-driven system, and any theme, setting or app is one key or one menu away. What they complain about most: hardware and update breakage, updates that change what they had set up, settings in text files, and security defaults. The list, best first (the order is the research agent's; the numbers are for your answer): (1) Updates never quietly change what a person chose: a changed value is never overwritten, a new default reaches an existing machine as one offer, an added app is announced. A rule for the base, the apps and Settings. Small as a rule. (2) One key shows every shortcut, searchable, and runs what is picked; search says where each thing lives in the menus. Our command system already holds what it needs. Small to medium, with the launcher. (3) A change of look is one action that reaches everything: accent, light or dark, wallpaper, other toolkits' colors, and the boot, sign-in and lock screens. Colors only, no restyled shapes. Medium. (4) A power panel that tells the truth: battery health, what the last sleep used, a day of history, a charge limit. You asked for the graph and the health already; this adds the sleep report and the limit. Medium. (5) Every desktop and Settings action reachable as a structured command, behind permissions, for agents and scripts. Large. (6) Always show a state that lowers protection (remote control, screen recording). Small each. (7) A hardware check anyone can run, and crashes that explain themselves. Medium. (8) Hotel and airport Wi-Fi sign-in in its own window, closed once online. Small to medium. (9) Screenshot extras: scrolling capture, text from a region, redaction. With the capture tool already decided. (10) A layout per workspace (tiling, scrolling, floating), one key to switch. Large; a data point for the tiling mode. (11) Try from the installer, install in seconds, set a machine up for someone else. Medium. (12) Clipboard history with pictures, skipping password fields. Medium. (13) Agent usage limits in one place, one instructions file for every harness. Medium. (14) A website installed as an app. Would reopen a decision. (15) A key that drops a terminal or agent console from the top of the screen, into a sandbox. Small. (16) SSH keys held by the machine's security chip. Medium. Considered and not to bring (reasons in the log): tiling and a blank desktop by default, settings as text files, a package manager, passwordless switches, agents with no stops, shell plugins that run code in the desktop. The coordinator's own lean: (1), (2), (4), (8) and (12), and (3) as an Appearance page in Settings. Each would become a task in its area; nothing is built from this answer alone. (1: The coordinator's lean: 1, 2, 3, 4, 8 and 12 become tasks; 2: I pick: I answer with the numbers; 3: Nothing for now; keep the review for later)
- 2026-12-23T10:58Z answered: option 2 (I pick: I answer with the numbers); 1. We will try not to disturb user's choices, but I would not make this a core principle. 2. One key shows shortcuts is nice to add to the framework. Having an app's menu items show in the quick launch is a nice add (let's try it!). 3. We might have some "look" packages like this, but not a requirement for launch. 4. Yes, let's have a comprehensive battery/power panel in settings. 5. We will need to have a system MCP that will expose some of this, but that will come with the agents app. 6. We had already planned system indicators for mic/camera and also screen recording and others, so yes, part of the same system. 7. Yes, but not in the critical path for launch. 8. Yes, like macOS. 9. We will need a comprehensive screenshotting tool. We can add these to the future task. We'll discuss the exact feature set when work starts on it. 10. We already planned on having tilling mode. So yes to quick switching between modes. Add to the spec for tilling/multi desktop. 11. We will try to have easy ways for people to test (VM on mac, bootable USB) but not in critical path. We will also ship our own tool to make bootable USB, made with our UI framework. 12. Yes eventually, not in the critical path for launch. Make a note of it. 13. Yes, we'll re-use the Studio system for the agent app. One more thing I'd like to do: offer load balancing between subscriptions (auto-switch when approaching limits). 14. Not for now. Might be part of the browser work at some point. 15. We will have quick modes to go into agent mode and even skydive mode (already mentioned in a file somewhere, find it). Let's also plan for maybe a quick new terminal and let's add more details about how Omarchy does it. 16. That would be great yes. Like I can use the keychain for SSH passwords. But will be part of dev envs. Background agents: openclaw lite, yes. Part of the agents app. Not in critical path. Settings as text files: already part of the plan. Shell plugins: not for now.
- 2026-12-23T11:00Z After the owner's answer (point 15): how Omarchy does the quick terminal, and where our agent mode is written down.
  - Omarchy has four separate ways in, from its manual (version 4) and its 4.5 release post.
  - The drop-down console: Super and the key above Tab. It comes down over a dimmed desktop, at half the screen's height, on whatever workspace the person is on.
  - The first time, it starts the person's default agent, or asks them to pick one. The same key puts it away, and "your session is right where you left it".
  - With one window it is a centered panel. With a second one it takes the full width and the two sit side by side. Adding Shift to the key sends the current window there.
  - A new terminal: Super+Return. If a terminal has the focus, the new one starts in that terminal's folder (Starry Hope guide, 2026-09).
  - A terminal that survives being closed: Super+Alt+Return opens a session named Work, and the same key returns to it.
  - A scratchpad: Super+S lays a full-size extra workspace over the current one, for a terminal or controls to use quickly.
  - Not found: the folder the console starts in, what it does with several monitors, and what changes its height.
  - Our agent mode is D89, "SkyDive mode": the record in decisions/, spec 00 (vision), question Q204 and task T116 (queued). Still open there: which project the owner meant by "OpenSkydive".
  - The quick terminal has no place of its own yet. The nearest are Terminal's open question (Q150, D502) and its tasks T458 and T507.
  - Sources: https://raw.githubusercontent.com/omacom/omarchy/quattro/manual/08-navigation.md ; the same folder's 10-hotkeys.md, 25-terminal.md and 32-ai.md ; https://omarchy.org/news/2026/11/omarchy-4-5 ; https://www.starryhope.com/linux/omarchy-first-keys/
- 2026-12-23T11:00Z After the owner's answer (point 13): what Omarchy does near a subscription's limit, beside the owner's wish for load balancing.
  - The manual: a notice comes when the active account passes 95% of a limit (the figure can be changed). Pressing it switches to the account with the most room left, and "It never switches on its own."
  - The 4.5 release post says otherwise: it can also move new sessions to that account by itself. The two disagree and I could not settle which is true today.
  - What happens to a session already running differs by provider: Claude's moves at its next message; Codex, Grok and Gemini sessions stay on the account they started with.
  - So switching by itself, as the owner asks, is at least not what Omarchy's manual describes, and a session under way is the hard part.
  - Not checked: whether each provider's terms allow spreading work over several subscriptions. It should be read before this is designed.
  - Two of my "not to bring" judgments are overruled by the owner's answer: settings as text files are already part of the plan, and background agents are wanted, in the agents app, later. The answer stands over entry 5 of 6.
- 2026-12-23T11:00Z Correction to the entry above: on background agents I said the owner overruled my judgment, which goes further than the answer.
  - The owner wrote: "Background agents: openclaw lite, yes. Part of the agents app. Not in critical path."
  - That says background agents are wanted. It does not say whether they may run without asking, or reach config and apps, which was my objection. That part is still open.
- 2026-12-23T11:02Z done

## Result

The review is done and answered. The owner picked point by point (2026-12-23, 10:58Z); their words are in the answer above.

New on the desktop's side:
- T741: one key shows every shortcut, and the quick launcher finds an app's menu items.
- T742, later: one key into the agent mode, the skydive mode, and maybe a new terminal.
- T743, later: a clipboard history.

Added to what exists: T122 and T629 (a quick switch between tiling and floating, also in Q167 and the vision), T110 (screen recording and remote control in the same indicators), T372 (the battery and power page), T143, T116.

Passed on with the owner's words: to the base system (Wi-Fi sign-in window, hardware check, ways to try it, SSH keys, the sleep report and charge limit) and to the apps (system MCP, screenshot tool, usage limits with automatic switching, background agents, the bootable USB tool).

Not taken: a rule on updates and choices as a core principle; websites as apps, for now; shell plugins, for now.

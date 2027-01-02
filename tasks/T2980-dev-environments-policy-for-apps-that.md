---
id: T2980
title: Dev environments: policy for apps that request host command execution (org.freedesktop.Flatpak)
status: done
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-02T07:43Z
parent: T826
priority: high
---

## Goal

Research how Rouge should handle Flatpak apps that declare host command execution (org.freedesktop.Flatpak / flatpak-spawn) when Developer Mode is off or when the app is not linked to a dev environment (re-evaluating D420 and D457 with real catalog data).

Owner, 2026-12-31:

"We need to have a task to track what to do with apps that request host exec. Either we block that portal when not linked to an env, and hope the app is still usable without, or we prevent app use (even maybe app install) if dev mode not enabled, and if enabled we force link to at least one env. have an agent do some research."

Research and measure against real Flathub / Flatport apps:
- Catalog audit: how many Flathub apps declare --talk-name=org.freedesktop.Flatpak (or similar host-exec portals), and what kinds of apps are they? Separate pure developer tools (VS Code, Zed, JetBrains, GNOME Builder, etc.) from non-dev or hybrid apps that declare it optionally.
- Behavior test / evidence: for key examples from both groups, what actually breaks or still works when host-exec is refused (today's behavior under D420/D457)?
- Compare the concrete policy options (user experience, surprise factor for non-developers, security, and Software/Desktop/OS implementation cost):
  1. Keep blocking the portal silently when Dev Mode is off or unlinked (hoping the app remains usable without host-exec, prompting to link on first attempt when Dev Mode is on).
  2. Allow install, but block launch (or warn) when Dev Mode is off; when Dev Mode is on, require linking to at least one environment on first launch.
  3. Gate at install time in Software when Dev Mode is off ("Requires Developer Mode") and force linking to at least one environment when Dev Mode is on.
  4. Hybrid (e.g., gate only Development apps or use catalog/Flatport metadata where host-exec is essential vs optional).

Coordinate findings with Apps (Software install UX), Kit (launch/link dialog), and Flatpak (catalog metadata), then post a cold-reader-checked decision question in the owner's Tasks inbox with concrete Flathub examples and a recommendation.

## Choice

What should happen when an app wants to run commands on the computer itself, and the person has not set anything up for that?

Apps run in a closed box. Some ask for a way out of it, to start other programs on the computer. Rouge always refuses that, since such an app could do anything to the computer.

Rouge has a replacement for developers. In Settings, an administrator can turn on Developer Mode. They then get a development environment: a small Linux in a container, kept apart from the computer. They can link an app to it, and the commands the app wanted to run on the computer run in there.

You asked about every other case, where the app is not linked and its commands are refused: do we let it open and hope it is useful without them, or do we prevent its use?

What we found:
- 165 of the 3,451 desktop apps on Flathub, the big public app catalog, ask for this. They are 12 % of last month's installs there.
- Refused, most still do something useful. From reading their code we expect 25 to lose what they are for (2 % of installs) and 42 to lose a part of it (6 %). Of the rest, 22 lose only an extra. 76 are rarely installed and were not judged.
- We tried eight of them on our test PC. Not linked, the code editor VS Code opens and edits. The terminal Konsole crashes. The system monitor Mission Center shows "A fatal error has occurred".
- Linking helps only some. Of the 25, about a third are terminals and code tools, which should then work, as Konsole did. The others want to see or change the computer itself, and a container is not the computer: Mission Center failed there too.
- You also asked about apps like Claude's desktop app. The Claude and ChatGPT apps in our own catalog do not ask for this today, so no choice below changes anything for somebody who chats. If a later version asks, for its coding agent, it would count as an app that works without it.

The choices:

(1) Explain, never block. Every app can be installed and opened.
- Before the install, our app store says in plain words that the app asks for this and that some features may not work.
- For the 25 that are useless without it, the store says so clearly. The first opening says it again, and shows the way to Developer Mode where a link helps. Who is not an administrator reads that an administrator has to turn it on.
- As today, the link is offered when an app first tries to run a command, if Developer Mode is on.
- What it costs: we keep the list of those apps up to date, and somebody can still install one that does not work.

(2) Block the 25, explain for the rest. Those on the list open only when they are linked.
- Nobody opens an app that then crashes like Konsole, as long as it is on the list.
- What it costs: two thirds of them would have to be linked to open, and would still not work. People who are not administrators could not open any of them. And an error in our list locks out an app that works.

(3) Block all 165 until they are linked.
- The simplest rule, with no list to keep.
- What it costs: without Developer Mode nobody could open VS Code to edit a file, or the video recorder OBS, which only loses its virtual camera.

We recommend (1). It spares people the surprise, which is the real harm here, and it locks nobody out of an app that works. Going from (1) to (2) later is easy if people still stumble.

1. Explain, never block: a plain sentence in the store, a clearer one for the 25, and the way to Developer Mode at the first opening
2. Block the 25 that are useless without it until they are linked, explain for the rest
3. Block all 165 until they are linked

Lean: 1

## Answer

- 2027-01-02T07:40Z option 2: Block the 25 that are useless without it until they are linked, explain for the rest; I think we should add a flatpak attribute that flatport can add to mark as app as "I know it requires spawn, but it can still work without". In that case, we allow install. In the other case, we grey out the app in the store, and in explain that it cannot be installed without dev mode.

## Done when

- [x] Audit real Flathub/Flatport apps that request org.freedesktop.Flatpak, categorizing pure dev tools vs non-dev/optional-usage apps
- [x] Assess usability impact of refusing host-exec on representative apps from each category
- [x] Compare options (block portal only vs block launch/install without Dev Mode + force-link when Dev Mode is on vs hybrid) across OS, Software, Kit, and Flatpak
- [x] Post a cold-reader-checked decision question in the owner's Tasks inbox with measured catalog numbers and a recommendation

## Log

- 2027-01-01T01:48Z started
- 2027-01-01T01:48Z assigned: t2980-host-commands
- 2027-01-01T01:48Z Coordinator: started. An agent audits Flathub's apps that ask for this right, by their manifests and sources; the coordinator then tries the telling ones on the test PC, with and without a link.
- 2027-01-01T01:48Z Research agent: started. Counting Flathub's apps anew from its published index, then reading sources.
- 2027-01-01T01:48Z Coordinator: first answers from the teams.
  - Flatpak: four of the 135 apps in our own catalog ask for it: VS Code, Cursor, Zed and the terminal Ghostty. The editors open and edit without it; a terminal has no shell at all.
  - Apps: Software says nothing readable about it before an install today. Developer Mode is for administrators only, so a gate would leave other people with nothing to press.
  - Both lean to a mix: no gate by itself, and a stronger step only for apps marked as unable to work without it. The audit and the trials come first.
- 2027-01-01T01:52Z Owner question, 2026-12-31: raised desktop AI/agent apps like Claude Desktop (ordinary chat runs cleanly inside the Flatpak sandbox, while an integrated coding mode like Claude Code needs a dev environment via optional host-exec) — include hybrid AI/coding desktop apps explicitly in the T2980 policy analysis.
- 2027-01-01T01:52Z The owner adds a case (2026-12-31, passed on by the lead coordinator): apps that do both, like the Claude desktop app. Its chat needs no Developer Mode; a coding agent inside it could run commands in a linked dev environment. It becomes a case of its own in the audit and in the question.
  - Also asked: Software says this right in plain words, not by its technical name.
- 2027-01-01T01:56Z Research agent: counted anew from Flathub's index. 165 of 3451 desktop apps (4.8 %) ask to run commands on the computer; they are 12 % of last month's installs.
- 2027-01-01T01:56Z Research agent: sources read for the most installed. The apps differ widely when refused: some work, some lose a part, some do not start. A link does not help every app. Nothing has been run yet.
- 2027-01-01T01:56Z Research agent: findings, options and a list of eight apps to try are ready for the coordinator.
- 2027-01-01T01:58Z assigned: os-coordinator
- 2027-01-01T01:58Z Coordinator: the audit is read. By the apps' sources and packages, none run yet:
  - 165 of Flathub's 3,451 desktop apps ask for it, 12 % of last month's installs. 45 are developer tools, 50 are about the computer itself, 61 use it for an extra, 9 show no use.
  - Without it about 25 apps lose what they are for (1.9 % of installs) and 42 a real part (6.5 %).
  - An environment does not help an app that wants to see the computer: it would see the container instead.
  - Eight telling apps are being tried on the test PC now.
- 2027-01-01T02:07Z asked: What should happen when an app wants to run commands on the computer itself, and the person has not set anything up for that? Apps run in a closed box. Some ask for a way out of it, to start other programs on the computer. Rouge always refuses that, since such an app could do anything to the computer. Rouge has a replacement for developers. In Settings, an administrator can turn on Developer Mode. They then get a development environment: a small Linux in a container, kept apart from the computer. They can link an app to it, and the commands the app wanted to run on the computer run in there. You asked about every other case, where the app is not linked and its commands are refused: do we let it open and hope it is useful without them, or do we prevent its use? What we found: - 165 of the 3,451 desktop apps on Flathub, the big public app catalog, ask for this. They are 12 % of last month's installs there. - Refused, most still do something useful. From reading their code we expect 25 to lose what they are for (2 % of installs) and 42 to lose a part of it (6 %). Of the rest, 22 lose only an extra. 76 are rarely installed and were not judged. - We tried eight of them on our test PC. Not linked, the code editor VS Code opens and edits. The terminal Konsole crashes. The system monitor Mission Center shows "A fatal error has occurred". - Linking helps only some. Of the 25, about a third are terminals and code tools, which should then work, as Konsole did. The others want to see or change the computer itself, and a container is not the computer: Mission Center failed there too. - You also asked about apps like Claude's desktop app. The Claude and ChatGPT apps in our own catalog do not ask for this today, so no choice below changes anything for somebody who chats. If a later version asks, for its coding agent, it would count as an app that works without it. The choices: (1) Explain, never block. Every app can be installed and opened. - Before the install, our app store says in plain words that the app asks for this and that some features may not work. - For the 25 that are useless without it, the store says so clearly. The first opening says it again, and shows the way to Developer Mode where a link helps. Who is not an administrator reads that an administrator has to turn it on. - As today, the link is offered when an app first tries to run a command, if Developer Mode is on. - What it costs: we keep the list of those apps up to date, and somebody can still install one that does not work. (2) Block the 25, explain for the rest. Those on the list open only when they are linked. - Nobody opens an app that then crashes like Konsole, as long as it is on the list. - What it costs: two thirds of them would have to be linked to open, and would still not work. People who are not administrators could not open any of them. And an error in our list locks out an app that works. (3) Block all 165 until they are linked. - The simplest rule, with no list to keep. - What it costs: without Developer Mode nobody could open VS Code to edit a file, or the video recorder OBS, which only loses its virtual camera. We recommend (1). It spares people the surprise, which is the real harm here, and it locks nobody out of an app that works. Going from (1) to (2) later is easy if people still stumble. (1: Explain, never block: a plain sentence in the store, a clearer one for the 25, and the way to Developer Mode at the first opening; 2: Block the 25 that are useless without it until they are linked, explain for the rest; 3: Block all 165 until they are linked)
- 2027-01-01T02:07Z checked: Audit real Flathub/Flatport apps that request org.freedesktop.Flatpak, categorizing pure dev tools vs non-dev/optional-usage apps
- 2027-01-01T02:07Z checked: Assess usability impact of refusing host-exec on representative apps from each category
- 2027-01-01T02:07Z checked: Compare options (block portal only vs block launch/install without Dev Mode + force-link when Dev Mode is on vs hybrid) across OS, Software, Kit, and Flatpak
- 2027-01-01T02:07Z checked: Post a cold-reader-checked decision question in the owner's Tasks inbox with measured catalog numbers and a recommendation
- 2027-01-01T02:07Z Tried on the test PC with image 36, from Flathub, the mode off and then linked.
  - Not linked: VS Code opens and edits. OpenCode opens, but misses a program that its package does not bring. Konsole crashes. Zed and Bootqt show no window. Mission Center ends with 'A fatal error has occurred'. Warehouse shows an empty list. Ghostty, from our catalog, has no shell.
  - Linked: Konsole has a shell in the environment, Bootqt opens. Mission Center and Warehouse still do not work.
  - Ghostty 1.4.0 has a fault of its own, already repaired by its project; our catalog takes the repair over.
  - Where an app ends without a window, the desktop says so by its name.
  - The question to the owner was read by Apps, Kit and Flatpak, and twice by a reader who knew nothing of it.
- 2027-01-01T02:41Z Ghostty again on the test PC, with the repair of our catalog.
  - Not linked: it is refused for the right reason now, and the system's question Link to an Environment comes by itself. Ghostty's own window speaks of configuration errors, which is not true.
  - Linked: its request is taken, but it asks for the shell of an account that the environment does not know, gets nothing and closes. With a shell named by hand it opens in the environment, in Projects.
  - The part that is ours is a task of its own.
- 2027-01-01T16:16Z Found on the way (image 41, x86_64, 53162661916): Software installs the Flatport package of Visual Studio Code, whose request to start programs outside is shown as refused, and Settings still offers to link it. Whether that package works once it is linked is asked of its packagers.
- 2027-01-01T17:22Z Flatport's Visual Studio Code 1.151.1, installed from Software and linked, on an x86_64 VM with image 41 (run 53169426590, 14 of 14).
  - Before the install Software says 'Request Refused' for ssh-auth, devel and org.freedesktop.Flatpak. Linked by its switch in Settings, it does run commands in the environment: its terminal, before and after Open Folder, and a shell task of tasks.json gave Debian 13, user root, in ~/files/Alpha. A file edited and saved there, and a file the terminal wrote was seen in Files. ssh-auth and debugging (devel) were not tried.
  - Unlinked with the app open: the running terminal ends and a new one does not start. The person reads only 'The terminal process "/run/flatpak/environment-shell" terminated with exit code: 137' and '... failed to launch (exit code: 1)', and the card Link to an Environment comes. The sentence 'this app is not linked to a dev environment' is what a command with no terminal gets; no terminal showed it.
  - Quit and opened again: the terminal is the app's own sandbox shell, with no words, and ~/files/Alpha is not in it. The Explorer still lists the folder: the app keeps the read and write grant that Open Folder's dialog gave (seen in flatpak documents); that it reads through that grant is inferred.
  - For comparison, the earlier check of a linked VS Code (run 53142853048, image 40) was Flathub's package, installed by command.
- 2027-01-01T17:23Z Flatport’s package, the one that Software installs, works once it is linked (14 of 14, 53169426590), and the packagers have been told. So “Request Refused” for org.freedesktop.Flatpak on the page before the install is not the whole truth: the app gets commands in an environment, and only there, when a person links it. The words of T3053 should say that.
- 2027-01-01T19:30Z priority: high
- 2027-01-02T07:40Z answered: option 2 (Block the 25 that are useless without it until they are linked, explain for the rest); I think we should add a flatpak attribute that flatport can add to mark as app as "I know it requires spawn, but it can still work without". In that case, we allow install. In the other case, we grey out the app in the store, and in explain that it cannot be installed without dev mode.
- 2027-01-02T07:43Z done

## Result

Researched, asked and decided. An app that is useless without running commands on the computer needs Developer Mode, and opens only when it is linked to a dev environment. Every other app that asks is only explained. It is recorded as D585.
- T3202 builds the system's half, T3201 is Software's.
- A package says by a mark that it works without. Flathub's apps are told by a list of ours, which begins with 25.

---
id: T826
title: Dev environments: how a person links an app to one, designed before it is built
status: done
owner: os-coordinator
area: os
created: 2026-12-23
updated: 2026-12-28T23:43Z
---

## Goal

A short design, one to two pages, of how a person links an app to a dev environment, agreed with the apps coordinator before anything is built.

The owner chose the way on 2026-12-23 (T475, D409): the app stays a sandboxed app and is given the environment's own container engine; an engine per app stands beside it; programs inside an environment with a window on the desktop come later.

The trial's scripts are in the untracked build/t475/scripts (rebuilt on 2026-12-23 from the agent's record, after I had deleted the folder by mistake).

## Choice

Linking an app to a dev environment: three points left, now that your answers are in the design.

What your answers gave: you make every link, offered at install and at the app's first host command. Each environment runs a server for terminal sessions, and our Terminal shows them all. Nothing is built yet.

a) The dialog at the first host command.
- Today an app's request to run a command on the computer is thrown away before any program of ours hears of it. So we could not show your dialog.
- With dev mode on, we would let that one request through to our own service. It runs nothing: it answers "not linked", and the desktop shows the dialog. Only apps that declare they need this can send it, and only on accounts with dev mode.
- Recommended: yes. It is a change to what apps may do, so it is yours to allow.

b) What does the app's own icon open, once you linked it?
- Example: you linked your editor to "work". Recommended: its icon opens the editor in "work". Otherwise it would open without a terminal, and you would look for "Editor in work" each time.
- With a second environment there is an extra entry, "Editor in home".

c) May a linked editor see your terminals of that environment?
- The sessions run inside the environment, so that nothing they print can reach the system. A linked editor works in there too. It could read those terminals and type into them.
- It can already change every file and program in that environment, so this adds little. The dialog would say it.
- Recommended: yes. Keeping them apart means a larger program of our own, outside the environment.

1. All three as recommended
2. I answer point by point

Lean: 1

## Answer

- 2026-12-28T08:55Z option 1: All three as recommended; I don't fully understand what "see your terminals in that environment mean"... What does it "see"? What API does it use?

## Thread

- 2026-12-28T08:56Z agent: You asked what an editor would "see" of your terminals, and with what API. There is no API for it, and it is shown nothing by itself. The wording was mine, and it was poor.
  - What it is about: a terminal in our Terminal app is a shell that runs inside the environment, for example the one where your web server runs. When you link an editor to that environment, the commands that the editor runs run in there too, side by side with your shells and as the same user.
  - So it is as with tmux on a Mac today: any program you run as yourself can ask tmux for the text on the screen, or send keys to it. In the same way, a command run by the editor, or by one of its extensions, could read the text of your terminals in that environment and type into them. We would not offer it to editors and would not list it for them. We only do not build a wall inside the environment.
  - What it can never reach this way: terminals of another environment, other apps, the screen, or anything outside the environment.
  - Where it matters: if you type a password into a terminal there, a bad extension of a linked editor could read it. For things that should not know of each other, use two environments.
  - A wall between them would mean a larger program of ours outside the environment, and the editor could still change the programs your shells start. So I keep to your choice, option 1. If this changes your mind, say so here; nothing of it is built yet.
  - The dialog will say it better: "Editor can read and change everything in work, including what you type in its terminals."

## Done when

- [x] One helper of the base is described: what starts an engine, what it sees, where its socket is placed, what ends it, and what cleans it up when the app or the environment is removed
- [x] One app open on two environments at once: what happens, for an app that can and for one that cannot
- [x] Taking a link away says what happens to a connection that is already open
- [x] What the person sees is agreed with the apps coordinator: where a link is made, its entry in the apps menu, how a window and a terminal show their environment
- [x] A link follows the environment through a rename and a restart
- [x] The permission the person gives is written for the ceiling, and goes to the owner as D190 asks

## Log

- 2026-12-23T14:15Z started
- 2026-12-23T14:15Z Coordinator: a first draft of the design is written (untracked, build/t826/design.md) and goes to the apps and desktop coordinators.
  - One service of the base for each signed-in person holds the environments and the links, and passes the app's bytes on to the engine itself. So taking a link away closes what is open, which the trial could not do.
  - A link belongs to the app, not to a window: an app linked to two environments can reach both. A running app has one environment at a time.
  - A link is kept in the app's own record under the environment's id, so it survives a rename and goes with the app.
  - Three questions for the owner come after the coordinators' answers: which apps can be linked, what the switch says, and whether an account starts with one environment.
- 2026-12-23T14:17Z Coordinator: the desktop coordinator agrees with the draft; four points are taken in (draft 2): a link has an id that never changes, so that it can be pinned; the service answers for a running copy, not for an app; the dialog offers to close and reopen instead of only refusing; nothing more is said when a link is taken away. Waiting for the apps side.
- 2026-12-23T14:19Z asked: Linking an app to a dev environment: four choices before we build it. You chose that an editor stays a sandboxed app and is given the container engine of one environment. The apps and desktop coordinators have agreed on how it would look. Nothing is built, and nothing waits for this today. How it would work: - An environment has a name, the folders you gave it (Projects/site, say) and its own containers. - You link the editor to "work". The apps menu then has "Editor" and "Editor in work", and the menu bar shows "work" beside the app's name. - Taking the link away cuts the connection at once. The editor stays open, and the containers go on. - An editor is open in one environment at a time. Opening "Editor in home" while it is open in "work" offers "Close and open in home". The four choices, each with my recommendation: a) Where do environments live for a person? In Settings: a page for each environment, with its folders, its linked apps and what is running. Terminal can lead there. The other way is an app of its own. b) Which apps can be linked? Only apps known to work with containers, such as code editors. Their package says so, or a list of ours does. Any other app would gain nothing and only reach more of your files. c) What does the person read before a link is made? "Editor can read and change everything in work: its folders (Projects/site) and what runs there." With a second link, one more line: the editor can then reach both, whichever way it is opened. d) Does every account start with one environment? Yes, made when it is first needed, with Projects as its folder, so that the Terminal and an editor work without setting anything up. The other way is that a person always makes the first one. (1: All four as recommended (Recommended); 2: I answer point by point)
- 2026-12-26T08:07Z answered: a. We can start by having it in settings. We'll see how that feels and whether a dedicated app is needed. Not visible by default: need to enable "dev mode" first. Only for admins. b. I think part of the thing is going to allow apps to call "host" commands (which they can't in normal Rouge), but when linked to a dev env, host commands will go to the container. It's how apps can interface with docker, terminal commands, and so on. c. Sure. d. Yes, but only after enabling dev mode. And I think we'll have by default a rex-protocol server that exposes the environment to rex clients, making it possible to have a single terminal that can access multiple environments (without needing to start a terminal per env).
- 2026-12-26T08:09Z The owner's answer is recorded as D420, refining D409, D400 and D152. What changes in the design:
  - Environments live in Settings, hidden until an administrator turns on dev mode. With it on, an account's first environment makes itself.
  - A linked app's host commands run inside the environment's container. So which apps can be linked can be read from the app itself, and no list of ours is needed (the coordinator's reading).
  - Each environment is meant to offer a server that speaks the Rex protocol, so that one terminal reaches several.
  - The sentence before a link stays as proposed.
  - Next: the design is written anew with these in it, tried on our image, and shown to the owner before anything is built.
- 2026-12-26T08:09Z assigned: t826-dev-env
- 2026-12-26T08:09Z Draft 4 started: reading the decisions, draft 3 and Flatpak's source for host commands. A small trial in a virtual machine follows.
- 2026-12-26T08:12Z Read: host commands are answered today by Flatpak's session helper under org.freedesktop.Flatpak, which also serves what flatpak run needs. Flathub: 196 of 4,224 apps ask for host commands or an engine socket, many of them no editors. Setting up a virtual machine for the trial.
- 2026-12-26T08:30Z Trial on the aarch64 test image in a virtual machine, with a stand-in service that holds Flatpak's bus name:
  - A linked app from Flathub ran its host commands in a rootless container. Paths, input, exit codes, signals, Ctrl-C and terminal size worked.
  - An app with no link, a sandboxed session request, a sub-sandbox and a program in no sandbox were refused.
  - Attempts to reach the host, through variables, arguments, and a stopped, removed or unlinked environment, all failed.
  - Not tried: a real editor's window, an environment's own limited engine, x86_64.
- 2026-12-26T08:30Z Draft 4 of the design is written (untracked, build/t826/design.md), for the coordinator. Found on the way: the Rex client and server protocol is not published and its server may not be shipped by us, so the design proposes a session holder of our own. Three questions remain for the owner; nothing is built.
- 2026-12-26T08:35Z Coordinator: the new design and its trial are read, the trial's code and output included.
  - Tried in a virtual machine, with a stand-in service: a linked app's host command runs in the environment's container. Folders, input, exit codes, signals and a terminal's size work.
  - Refused, or never reached the real system: an app with no link, a program in no sandbox, an app's inner sandbox, and commands sent while the environment was stopped, removed or unlinked.
  - Changed by me: which apps are offered (everything filed under Development, and the others that ask to run commands), and the part about Rex.
  - Not tried yet: a real editor's window, an environment's own limited engine, two environments, x86_64.
  - Three choices go to the owner. The apps coordinator reads the design next.
- 2026-12-26T08:35Z asked: Linking an app to a dev environment: three choices before we build it. Your answer is recorded, and the risky part has been tried in a virtual machine. An app from Flathub asked to run commands "on the host", and they ran inside the environment's container. An app without a link was refused. None of our tries to reach the real system through it worked. a) What does an app's own icon open, once it is linked? We had said that "Editor" opens with no environment, and "Editor in work" with one. But an editor with no environment has no working terminal, and so has a file you open from Files. Recommended: the plain icon opens the environment you linked first. "Editor in home" is there for a second one. b) What do we do about Rex? - Anyone may install it in their own containers, for free. We may not ship it without a yes from its makers. - How it sends a terminal's live output is not published. Its terms also do not allow using it to make something that could compete with it, which our Terminal might. - Its app for Linux is announced and not out, so a Rex server would have nothing to connect to on Rouge today. Recommended: our own Terminal opens several environments in one window, first. It keeps nothing running once its window is closed. We offer Rex for each environment when its Linux app is out. Meanwhile you could ask its makers whether we may ship it. c) Is dev mode for one account or for the whole computer? Recommended: for one account. Each administrator turns it on for themselves, and nobody else sees a change. (1: All three as recommended; 2: As recommended, but build our own way to keep terminal sessions running now; 3: I answer point by point)
- 2026-12-27T01:22Z answered: A. We could maybe categorized such apps in the store so that we offer an env linking dialog on install? I'm not sure I want to automatically link, that wouldn't help users understand what's happening. We could also display a dialog the first time an app tries to run a host command without being linked. B. Isn't the protocol itself open? We don't need to use any of their actual code, I was wondering if the protocol itself would be open so that by default we could have a server running in each env, and our own terminal app, only installed when dev mode is enabled, would automatically have all the environments populated (+ option to add remote environments). That would also make it possible for the official Rex app on other platforms to connect to our environments if the user also has the tailscale container installed (we have another track for VPN support). C. For one account.
- 2026-12-27T01:26Z The answer is recorded as D432.
  - Every link is made by the person: offered when such an app is installed, and when an app first tries to run a host command. Nothing is linked by itself.
  - Each environment runs a server by default. Our terminal app comes with dev mode, shows every environment and can add remote ones.
  - Dev mode is one account's.
  - On the question whether the Rex protocol is open: its public pages were read again. Published as open are only conventions between a program and its terminal; the control interface is documented; how an app and a server first talk, and the live stream of a screen, are not described anywhere we found.
  - So the server and the terminal start with a protocol of our own, kept apart so that a second one can be added. Asking the makers of Rex is the owner's.
  - Next: draft 5 of the design.
- 2026-12-27T01:28Z Draft 5 started: the owner's answers (D432). Reading, then a survey of open session keepers. No trial planned.
- 2026-12-27T01:40Z Draft 5 of the design is written (untracked), for the coordinator.
  - A link is offered after an install and at the first host command. A call with no link is refused at once, and dev mode grants the name per account so that it can be heard.
  - The session server is proposed to be zmx (MIT) inside each environment's container, so none of our own to write. Measured in a throwaway container: 3.7 MB for an idle session, 12 MB with a full history.
  - Interfaces for Apps and Kit and the order of building are at the end. Three questions for the owner. Nothing is built.
- 2026-12-27T01:48Z asked: Linking an app to a dev environment: three points left, now that your answers are in the design. What your answers gave: you make every link, offered at install and at the app's first host command. Each environment runs a server for terminal sessions, and our Terminal shows them all. Nothing is built yet. a) The dialog at the first host command. - Today an app's request to run a command on the computer is thrown away before any program of ours hears of it. So we could not show your dialog. - With dev mode on, we would let that one request through to our own service. It runs nothing: it answers "not linked", and the desktop shows the dialog. Only apps that declare they need this can send it, and only on accounts with dev mode. - Recommended: yes. It is a change to what apps may do, so it is yours to allow. b) What does the app's own icon open, once you linked it? - Example: you linked your editor to "work". Recommended: its icon opens the editor in "work". Otherwise it would open without a terminal, and you would look for "Editor in work" each time. - With a second environment there is an extra entry, "Editor in home". c) May a linked editor see your terminals of that environment? - The sessions run inside the environment, so that nothing they print can reach the system. A linked editor works in there too. It could read those terminals and type into them. - It can already change every file and program in that environment, so this adds little. The dialog would say it. - Recommended: yes. Keeping them apart means a larger program of our own, outside the environment. (1: All three as recommended; 2: I answer point by point)
- 2026-12-27T01:48Z Draft 5 is read by the coordinator.
  - Agreed: a refused request with a dialog instead of a held one; one dialog at a time; the session server inside the environment.
  - Open until that piece starts: which session server. The one found needs a compiler our base does not have. It builds against the LLVM our base has, but its own source brings a compiled seed that has to be looked at first. The other way is a small one of ours in Rust with an MIT terminal library.
  - Apps and Kit read the design and its interface next.
- 2026-12-27T01:57Z Draft 6 and the interface file are written (untracked), with Kit's and Apps' points; the file passes varlinkctl's check.
  - Every start of a linked app gets its first environment, so no start waits for a call; the desktop asks only for another one. The copy's id is the compositor's too.
  - Session keeper: two ways, to be decided by an afternoon's trial that is not run yet.
- 2026-12-27T01:59Z Two points for the first stage, from Apps:
  - The apps service remembers which installation a finished job made, so that the offer after an install names the right one.
  - Apps that come with the system cannot be linked: they have no installation, and none of them runs commands. The Terminal has its own way in.
  - Settings hears of a refusal and of a change of state also when the list of linked apps stays the same.
- 2026-12-27T02:20Z Draft 6 is read by the coordinator, Apps and Kit: yes from all three. Two sentences added to the interface for Kit:
  - What starts an app in an environment are options put right before the app's id, one string an argument, never through a shell; a folder with a space in its name is the test.
  - An environment that is gone and an app that is no longer linked are two different answers.
  - The dialogs are one design round with the permission dialog (T1734). Nothing starts before the switch for dev mode.
- 2026-12-28T02:01Z From T172, for whoever builds the environments and their terminal: a container gets none of the person's language variables by itself (LANG, LANGUAGE, PANGO_LANGUAGE, LC_*).
  - Podman does not pass them on, and the plain Debian and Fedora images have only the locales C and C.UTF-8.
  - Handing them in is not enough: an LC_ variable that names a locale the container lacks turns whole programs to plain English. The locale has to be in the container too.
- 2026-12-28T08:55Z answered: option 1 (All three as recommended); I don't fully understand what "see your terminals in that environment mean"... What does it "see"? What API does it use?
- 2026-12-28T08:57Z The owner's answer (all three as recommended) is read. Next: the design updated, the effect of one network per person (T2143), the session keeper trial, and task texts for the build pieces.
- 2026-12-28T09:24Z The design says what one network per person (T2143) changes: no forwarding of ports of our own; the engine starts inside the person's network. The keeper trial is running; its first pass is being repeated after two faults in the test itself.
- 2026-12-28T09:43Z Session keeper trial done, in a container, against tmux, cell by cell with history.
  - A small keeper of ours on the vt100 library loses curly underline, blink, strike-through, links and line drawing, and a fixed status line breaks after attaching again.
  - zmx kept nearly everything, with three small faults.
  - So the design now says zmx, if its Zig build passes the look at the compiled seed.
- 2026-12-28T09:43Z The owner's answers (D457) and the effect of one network per person (T2143) are in the design. Task texts for the eight build pieces are written for the coordinator. Nothing else is built.
- 2026-12-28T09:43Z Design and task texts are with the coordinator. Nothing left running.
- 2026-12-28T09:48Z checked: The permission the person gives is written for the ceiling, and goes to the owner as D190 asks
- 2026-12-28T09:48Z The program that keeps an environment's terminals running is chosen by a trial: zmx, on one condition.
  - It kept nearly everything that was on the screen; a small program of our own lost more.
  - It uses the same engine as the owner's candidate for our Terminal.
  - The condition: it needs the Zig compiler in the build, whose own first step has to be looked at (D179). A page on that comes next.
- 2026-12-28T09:51Z A page on Zig's compiled seed is written for the coordinator. New from it: Zig wants an LLVM with every target, so it does not build against our base's LLVM as it is. The two parts of the design that changed are sent to Apps and Kit; waiting for their answers.
- 2026-12-28T09:53Z Apps and Kit agree with the two changed parts of the design. Taken in from them:
  - Settings and Terminal can read why sessions ended, also after reconnecting.
  - A link or unlink on an open app says what counts only from its next start.
  - A terminal's last line gives the reason when the helper ends it.
  - The interface file passes its check. Done-when 4 is the coordinator's to tick.
- 2026-12-28T10:04Z Its eight pieces are tasks now: T2352 to T2359, T2357 of them Kit's.
  - Our Terminal's sessions need a compiler named Zig, and Zig starts from one ready-compiled file. By our rule on building from source that is the owner's to allow (D179). A trial build comes first, so that the question has numbers.
- 2026-12-28T10:06Z Started the trial build on hosted runners (branch trial/z-a1): Zig without LLVM plus the system's clang, and beside it LLVM 22 with all targets. The shared short-job runner stops at 45 minutes, so the branch carries its own workflow with a five-hour limit.
- 2026-12-28T10:44Z The design and interface no longer have the helper say whether dev mode is on; it is read from the account's file (T2352).
  - The first trial run had two faults of the test itself (packages placed where this Zig refuses them, and failed steps counted as passed). Fixed; both ways are running again.
- 2026-12-28T11:53Z Way 3 of the Zig trial works, on a hosted x86_64 runner: Zig without LLVM, then zmx and libghostty-vt as bitcode, compiled by clang 22.1.8. zmx keeps a shell and gives the screen back, and one of the library's own examples runs. About ten minutes of building. The build with our own LLVM is still running.
- 2026-12-28T12:42Z Both ways of the Zig trial work.
  - Without LLVM in Zig, the base's kind of clang last: about 10 minutes, with patches of ours and no SIMD.
  - With our own LLVM with all targets: about 1 h 53 min (LLVM 88, Zig 19), no patch.
  - The page for the owner's question is brought up to date (untracked). The throwaway branch trial/z-a1 can be deleted.
- 2026-12-28T12:43Z Whether our build may start from Zig's one ready-compiled file is put to the lead coordinator, with the recommendation to allow that one file by name, pinned and used only while building. The environments themselves do not wait for it.
- 2026-12-28T12:44Z Allowed by the lead coordinator (D468): Zig's one ready-compiled file, by name, pinned by its hash and used only while building.
- 2026-12-28T14:24Z The design is finished and accepted: every point above is answered in it, and its eight pieces are tasks (T2352 to T2359).
  - Left before this task is closed: the design becomes a page of the repository, with the twentieth landing. Until then the piece at work (T2355) has a copy of it.
- 2026-12-28T14:24Z checked: One helper of the base is described: what starts an engine, what it sees, where its socket is placed, what ends it, and what cleans it up when the app or the environment is removed
- 2026-12-28T14:24Z checked: One app open on two environments at once: what happens, for an app that can and for one that cannot
- 2026-12-28T14:24Z checked: Taking a link away says what happens to a connection that is already open
- 2026-12-28T14:24Z checked: What the person sees is agreed with the apps coordinator: where a link is made, its entry in the apps menu, how a window and a terminal show their environment
- 2026-12-28T14:24Z checked: A link follows the environment through a rename and a restart
- 2026-12-28T16:04Z Nobody is at work on this task, on purpose: the design is finished. Its page is ready and goes into the repository with tonight's last landing, as specs/43-dev-environments.md; then this task is closed.
- 2026-12-28T16:04Z assigned: os-coordinator
- 2026-12-28T17:45Z blocked: The design is finished; its page goes into the repository with the twentieth joint branch, whose tests run now. Then this task is closed.
- 2026-12-28T19:14Z done
- 2026-12-28T23:43Z For whoever builds the grant of specs/43 section 3 (found while T2352 was tested): when the right of an administrator is taken, the account service takes the grant away in the same change. The helper does not go by the person's file alone, which follows a moment later.

## Result

The design is a page of the repository (c679471ad): specs/43-dev-environments.md. The pieces are T2352 to T2356.

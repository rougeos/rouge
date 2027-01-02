---
date: 2027-01-01
area: os
coordinator: os-coordinator
---

# OS, 2027-01-01

## In short

Images 39 to 45 reached `main` today. The M1 Air runs image 42 and the test PC image 43.

Both computers have the new Home, with files, apps, config and trash. The M1 Air was set up anew with it, and its old account's files are kept in checked archives.

A double click in Files opens a picture or a PDF in Preview, on both computers.

Image 45 landed late in the evening. Blender and Stremio install from Flatport and open on a virtual Mac with it. Its build for the M1 Air is running.

What needs you most: whether `dev` may be signed out on the test PC, so that the new image and apps on Nvidia can be tried there.

## Landed on main

**Image 39**

- The disk with everyone's folders is always there before the first sign-in (T3000). Once, it was not, and nobody could sign in.
- A new development environment downloads from the moment it is made (T2986).
- An editor's or terminal app's shell in a linked environment finds your shell by itself (T2988). Seen with Ghostty on the test PC.

**Image 40**

- One Home for everybody: files, apps, config and trash, and Home itself cannot be changed (T2983). An account of before is refused with a plain sentence and left as it is.

**Image 41**

- A download for an environment says when it waits for the network, and goes on by itself afterwards (T3010).
- The list of environments says which one still has its old folders (T3015), and whether Developer Mode is on (T3047).

**Image 42**

- An app that only shows files gets a document for reading alone, however it was opened (T3003).

**Image 43**

- A terminal in an app that is no longer linked says so and waits for a key, where it closed without a word (T3082).
- An account takes from Flatport only what Flatport published under its own name (T3073).
- Return in dialogs, a web page's own mouse pointer, and Files' windows in their old order, from desktop 93.

**Images 44 and 45, as one**

- Apps from Flatport install with the parts that they share, and open (T3093). Tried with Blender and Stremio.
- New environments start from our own images of Debian, Ubuntu and Fedora (T3103).
- A root console of the computer itself on development images, with Ctrl-Alt-F3, also without a network (T3146).
- A notice when the disk is nearly full (T3118), and no demo app at sign-in (T3105).

Also on `main`: the list of every kind of key the system uses, and what follows from the advice to leave two of them (T3084).

## In progress

- **Image 46**: an environment that is renamed or changed shows at once in Terminal (T3127), our apps' settings inside Settings (T3108), file types that apps bring (T3140), environments with no shared folder (T3152), and desktop 96 with copy and paste of files. Its full tests are running.
- **Image 47**: desktop 97, and files dragged from Files into any app (T3142, T3164).
- **An environment that keeps its home, and can be rebuilt** (T3153): designed and tried by hand; being built.
- **Dictation** (T3166, T3086): a new kind of signature for its models, and how they are downloaded and checked.
- **Swap files** (T2785): the part that finds room on the disk was built again in a simpler form. Two outside readers found one real fault in it, a file made and deleted by turns; that is being repaired.

## Decided

- Swap files take at most twice the memory and a quarter of the disk, and stop at 10 GB free ([D583](../../decisions/D583-how-much-disk-swap-may-take.md)).
- The parts that several apps share come from Flatport first, before Flathub ([D579](../../decisions/D579-shared-parts-come-from-flatport-first.md)).
- Steam on ARM computers uses its own ARM version and a small service of the system for games that need it ([D580](../../decisions/D580-one-small-machine-for-x86-programs-on-apple-silicon.md)); the trial is T3112.
- The settings of our own apps are inside Settings ([D578](../../decisions/D578-settings-of-our-apps-inside-settings.md)).
- Models of the system are downloaded over plain HTTPS and checked by our signature (T3166).
- By the coordinator: a model's files are checked whole once, when they are put in place, and by the kernel after that.
- By the coordinator: swap files are made one at a time, only when the account service says so.

## Waiting on the owner

- T2568: the agreement for people who contribute code.
- T2329: under which name computers reach the small "am I online?" server.
- T2057: notifications while you show your screen.
- T2362: whether a stolen PC keeps its Wi-Fi passwords secret, at the price of one more step.
- T1827: a small sound server inside apps such as Mumble, so that they are not silent.
- T2909: which of two things an app must ask before it is seen on your network.
- T2667: whether apps of one maker may share a folder.
- T2945: whether a second person sees the privacy page too.
- T2960: who may change the time zone and language of a shared computer.
- T2939: whether programs in an environment may reach programs outside it.
- T2948: which country the list of cities shows for disputed places.
- T2980: what happens when an app wants to run commands on the computer itself.
- T3078: how the store sells apps, and what is paid to whom.
- T2882: what happens when an app asks for a folder that you do not have. Asked again in fewer words.

## Problems and bottlenecks

- **I signed the owner's account out on the test PC, twice,** to run a test, and did not ask first. Nobody ends a session now that they did not start.
- **GitHub shut down the computers of four jobs** at 16:18, in the middle of image 45's tests. They began again from the start: about two hours lost.
- **Each image waits three to four hours for its tests.** Images 44 and 45 share one run for that reason.
- **The M1 Air froze once** and came back clean after a restart. A watchdog that restarts it by itself is written (T3122).
- **The M1 Air's brightness keys did nothing** for a while after a cold start, and work again once the screen was off and on (T3151).
- One place on the owner's Mac runs heavy builds, and several usually wait for it.
- The Mac's disk went from 72 to about 110 GB free after a clean-up.

## Next

- Image 45 on the M1 Air once you are done with it, and on the test PC once it is free.
- Images 46 and 47.
- The first try of dictation on the M1 Air, with a test key.
- The weekly review of what slows us down, due on 3 January.

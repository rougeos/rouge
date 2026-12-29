---
id: T482
title: Other toolkits' apps: our settings through the portal, and our colors in libadwaita apps behind a switch
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-22
updated: 2026-12-29T07:44Z
---

## Goal

Build what the owner chose on T378 (D223): other toolkits' apps take our settings everywhere, and libadwaita apps take our colors behind a switch that starts off.

The owner, 2026-12-22: "Settings everywhere, plus our colors in libadwaita apps behind a switch, off at first", and: "Color is fine to propagate."

The study (desktop/docs/proposals/other-toolkits-look.md) says what that needs: a backend for the settings portal, which our session lacks today (GTK apps wait for it at start), carrying our font and size, light or dark, the accent and the window buttons' side and order; a file Qt reads for its font and colors; and a stylesheet of about 45 lines made from our tokens for libadwaita, off by default and stepping aside under high contrast.

Queued behind the size study, whose answer may change how settings such as the font size and the scale are sent.

## Done when

- [ ] The settings portal's backend runs in our session and answers the settings every toolkit reads; a GTK app no longer waits for it at start (measured before and after).
- [ ] A libadwaita, a plain GTK 4, a GTK 3 and a Qt 6 app under our compositor show our font, our light or dark and the window buttons on our side, in pictures, Flatpak apps included (tried, not argued).
- [ ] The recoloring stylesheet is generated from kit/design's tokens, installed where libadwaita reads it only when the switch is on, off by default and off under high contrast.
- [ ] What the image must ship, as a task of area os or elements of our own, agreed with the base system's coordinator; read by both outside readers if any part can be reached by another local process.
- [ ] Checked by the coordinator on the image; on main.

## Log

- 2026-12-22T13:19Z From the base system's coordinator, 2026-12-22, read on the development image:
  - The portal's frontend is in the image, with no backend and no configuration, so every interface that needs one (Settings among them) is absent.
  - Nothing is in the way of a backend of ours as an element: a binary, a user unit activated on the session bus, a .portal file naming its interfaces, and one portals configuration matched by the desktop's name, which the session must then export.
  - It is on the session bus and not privileged, so the two outside readers are not required by the rule unless it talks to a system service.
  - A Settings backend serves sandboxed apps too, and what it returns is readable by every app: nothing private goes through it.
  - Where a file generated at run time may live (the person's folder, never /usr) is settled with that coordinator when this task starts.
- 2026-12-24T05:23Z What a trial of the font's name showed (gh-51514729584, arm64, apps from Flathub).
  - A sandbox gets our font files but not our font rules, so the name "Rouge System" is not found there. The portal goes on naming Inter.
  - So Thai and Korean in other makers' GTK apps fall to other fonts, while ours are used in our own apps.
  - A list of our three names cures that in GTK and Qt, but Firefox then loses Inter in its interface.
  - A way for later: one font file of ours that carries the name itself. It would change D232's form.
  - Qt apps take no font from the portal at all: KCalc draws in DejaVu Sans in its sandbox. That needs the file that Qt reads.
- 2026-12-26T23:30Z Seen by the base's side on a real machine, with a sound recorder from Flathub built on GTK 3 (through wxWidgets): its closed drop-down lists cut their text at the bottom, and everything else in the window looks right.
  - Not known whether it is ours. Its bars give the lists a height of their own, and our font or its size may need more than they give. First step: the same app with the toolkit's own font, and with ours.
- 2026-12-29T02:29Z assigned: t2395-grid-frame
- 2026-12-29T02:29Z Handed to t2395-grid-frame. The settings portal's backend is on main (desktop/portal); what is left is Qt's font and colors, the switch for our colors in libadwaita apps, the lists cut in a GTK 3 app, and pictures of real apps.
- 2026-12-29T02:31Z started
- 2026-12-29T02:36Z Begun: what is there today is looked at first, with real apps (hosted job gh-52434357857, arm64, kit/t482-trial, which never lands)
  - Ten apps from Flathub on libadwaita, GTK 4, GTK 3 and Qt 6, under our compositor, with our portal and the two style files as on the image.
  - Each is started in light, turned to dark while it runs, and started again in dark with another accent: pictures, the fonts it has open, its colors, who draws its frame.
  - A GTK app's time to its first window, with nobody behind the settings portal and with ours.
  - Read in KDE's and Qt's public sources: the platform theme in KDE's runtime takes font and colors through the settings portal (org.kde.kdeglobals.*), so Qt may need no file and no permission, only two variables in the session. The same job tries it, with a stand-in for our portal.
  - The cut lists of GTK 3 (the entry of 2026-12-26) were repaired in T1844, on main.
- 2026-12-29T03:04Z The colors for libadwaita's apps were seen in real apps from the store (gh-52435239313, arm64), under our compositor with our portal.
  - A small libadwaita app and GNOME's Calculator show our white, chrome and yellow; they turn dark while they run, give way to high contrast, and come back.
  - An app that is always dark gets our dark ones. An app with an accent of its own keeps it.
  - Unchanged, as expected: a plain GTK 4 app (pavucontrol), a GTK 3 one (gedit) and an app on GNOME's runtime 48.
  - The text editor's page keeps the colors of its own scheme, between bars in ours.
  - Found while looking: our file would have put our yellow over an accent that a person chose (T1530). The lines of the accent are now left out then, and libadwaita shows its nearest (54431eb96e). Its check runs in gh-52438022231.
  - Not judged there: the unit that writes the file again on a change (test/style.py), since the job had no service manager of a user. The same job now has one.
- 2026-12-29T03:19Z Our colors for libadwaita's apps are handed in (kit/t482-toolkits, b2e7d3d824), off at first.
  - The unit that writes the file again on a change is green in a real user manager, 9 lines, and its two faults are red (gh-52438022231). Portal and helper unit tests and clippy are green there too.
  - A person's own accent is libadwaita's to show: seen with blue, in light and in dark.
  - The row for Settings is a canvas entry, looked at in light and dark (gh-52437947262). It is not asked of the owner yet.
  - Not judged: npm test as a whole (my job ran it before the native module was built), x86_64, and the units in an image.
  - Asked of the base's coordinator: whether a service may have a user unit of kind .path, which its check does not allow today. Without it the colors change at the next sign-in.
  - The survey's first run (gh-52434357857) broke on its own script, except for the start times: a GTK app opens in 0.25 to 0.5 s with our settings portal and as fast with none, three starts each, twice. The rest runs again in gh-52439514331.
- 2026-12-29T03:28Z Our colors are in the desktop's 69th joint branch, read by the coordinator.
  - The base's side is on base/gtk-colors, for the base's coordinator to read: a service may have a .path unit of the person's, the portal's element installs ours, and the image's test asks for the colors while the session runs and takes them back.
  - The rule's self-test: 269 passed, and six of its seven new rows are red with the old rule. The step in an image has not run.
  - It goes with the image that takes the 69th.
- 2026-12-29T03:28Z The base's part is read and approved (base/gtk-colors): the style files are written again as soon as the person changes the colors, by a unit that watches one file and no process that waits. It goes into the image with the desktop's sixty-ninth version.
- 2026-12-29T03:34Z What other makers' apps take of our settings today, seen: ten apps from the store in their sandboxes, under our compositor with our portal, light and dark and with a purple accent (gh-52439514331, arm64, 57 pictures; read with each toolkit's own word for what it was told).
  - libadwaita (GNOME Calculator 51.1, Text Editor 51.0). Font: ours. Light and dark: yes, also while it runs. Accent: the nearest of its nine. Window buttons: its own, on our side and in our order.
  - GTK 4 without libadwaita (pavucontrol 6.1, Transmission 4.1.5). Font: ours. Light and dark: yes, also while it runs. Accent: none. Window buttons: ours, in our frame.
  - GTK 3 (gedit 51.1; Tenacity 1.3.5, on wxWidgets). Font: ours, but for Tenacity's own small labels. Light and dark: yes, also while it runs, but the apps do that themselves: a bare GTK 3 window stays light. Accent: none, its blue stays. Window buttons: on our side, gedit's its own and Tenacity's ours.
  - Qt 6 widgets, and KDE's apps of widgets (qBittorrent 5.3.2, KCalc 26.12, Dolphin 26.08). Font: NOT ours, DejaVu Sans 9. Light and dark: right as it starts, and wrong when it changes while the app runs: it stays light. Accent: none. Window buttons: ours, in our frame.
  - KDE's apps on Qt Quick (KClock 26.08). Font: NOT ours, Noto Sans 10. Light and dark: always light. Accent: none. Window buttons: ours, in our frame.
  - Start: a GTK app opens in 0.25 s (Calculator) and 0.5 s (gedit), with our portal's program and with none behind the front end (gh-52434357857, six starts each). So nothing waits now; the wait that the study saw did not come back here without ours, so this is no before and after.
  - The lists that cut their text (the entry of 2026-12-26) are repaired by T1844: Tenacity's lists show their words whole in these pictures.
  - Nothing is ticked: the first two items ask for Qt too, and Qt has neither our font nor a change of light and dark while it runs.
- 2026-12-29T03:34Z Qt, a first try (the same run): KDE's own theme asked for by two variables of the session (QT_QPA_PLATFORMTHEME=kde, PLASMA_INTEGRATION_USE_PORTAL=1), and a stand-in for our portal that also answers KDE's names.
  - What works: Qt itself takes our font, our colors, the accent, and light and dark while it runs, with no file and no permission.
  - What does not: KDE's libraries read their colors from a file of their own beside that. Without it KCalc's keys and Dolphin's list are dark words on dark, or light ones on white. The variables alone, without the names, lose the dark altogether.
  - So this is not to be built as it stands. Tried now (gh-52441939561): the same with that file, which a sandbox reads only when it is let; the file alone; and our font given as the sandbox's own sans-serif, with no variable.
  - Seen beside it: with KDE's theme the compositor no longer knows an app of widgets (it says unknown), so a finger would scroll it six times too far. That is to be repaired with it, if it comes.
- 2026-12-29T04:19Z Qt and KDE's apps: which way gives our font and readable colors (gh-52441939561, arm64, passed; KCalc, qBittorrent, Dolphin, KClock). Nothing of it is built; it waits for kit-coordinator's answer, and the permission in it is the owner's.
  - Works: two session variables (QT_QPA_PLATFORMTHEME=kde, PLASMA_INTEGRATION_USE_PORTAL=1), KDE's names for fonts and colors from the portal, and the same values in the file kdeglobals, readable in the sandbox. All four start in our font and colors, light and dark, and words are readable.
  - Turned while running: KCalc, qBittorrent and KClock follow. Dolphin stays half light and its file names cannot be read until it is opened again; the cause is not known.
  - The permission it needs: xdg-config/kdeglobals, read only, a third file beside the two of D243. All four apps ask for it in their own manifests.
  - Without a permission: our font alone, by the sandbox's font settings. Three of the four take it and keep their own colors; KClock does not, and stays light.
  - The file alone, without the variables: only KClock takes it, and only at its start.
  - Not seen: the image, the portal's own program (a stand-in answered KDE's names), high contrast, x86_64, Qt apps outside KDE's runtime.
- 2026-12-29T04:20Z Pictures of gh-52441939561: 21 of 39 looked at, among them all twelve of the way that works. qBittorrent showed only its first notice, a small window with one button; its main window is not seen.
- 2026-12-29T04:24Z assigned: kit-coordinator
- 2026-12-29T04:24Z Waits for a fresh agent: what is known so far is written down, and the work goes on with one piece at a time.
- 2026-12-29T04:25Z assigned: t482-qt
- 2026-12-29T04:31Z In the desktop's 69th build (kit/joint-69), which is being tested whole. It waits for that landing.
- 2026-12-29T04:37Z Qt and KDE, trial gh-52448820468: a file of ours works in place of the person's own.
  - It holds only our font and colors, in a folder that every sandbox already sees, named by XDG_CONFIG_DIRS. No new permission, and no app read the person's file.
  - KCalc, qBittorrent and KClock turn while running; Dolphin still only half. Not tried in an image.
- 2026-12-29T04:39Z Qt and KDE's apps have a way with no new permission. The desktop's half is T2534, started; the base's three lines follow it.
- 2026-12-29T04:40Z The base's coordinator read our three lines against its own rules: nothing of theirs stands in the way. Not tried yet with our own Flatpak, which only an image can show.
- 2026-12-29T06:04Z On main in 74d797e860 (the 69th joint branch); it comes to the test computer with the base's image 25.
- 2026-12-29T07:44Z assigned: kit-coordinator

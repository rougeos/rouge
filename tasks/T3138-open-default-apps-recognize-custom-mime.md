---
id: T3138
title: Open & Default Apps: recognize custom MIME extensions exported by installed Flatpaks
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-02T03:45Z
---

## Goal

Support app-defined custom file extensions (Flatpak exports/share/mime/packages/*.xml) when opening files in Files / Default Apps, so double-clicking a custom project file (e.g. EffectCraft's .ecproj or any creative/pro app's custom format not in base shared-mime-info) finds and opens the installed app instead of showing 'No installed app can open...'.

Root cause verified today (2027-01-01):
1. kit/crates/core/src/opens.rs:26 & apps.rs:789 hardcode MimeDb to read only /usr/share/mime/globs2 once at startup, ignoring Flatpak-exported custom MIME packages in ~/config/flatpak/exports/share/mime/packages/ (and /var/lib/flatpak/exports/share/mime/packages/).
2. os/elements/rouge/not-opened.bst strips update-mime-database from the image (os/docs/desktop-entries.md:47), so Flatpak cannot compile exports/share/mime/globs2 at install time — reading exported packages/*.xml directly in Rust (or via rouge-apps) avoids needing update-mime-database on the image altogether.

Security invariants (coordinate with os-coordinator):
- Base /usr/share/mime always wins: an app-exported MIME XML must never override, alias, or shadow an existing system glob/type, never honor __NOGLOBS__, and never register or match executable/library/desktop kinds (application/x-executable, application/x-sharedlib, application/x-desktop, etc.).
- Strict size/count limits on exported XML files; invalid XML in one app never breaks other apps; refresh dynamically when apps are installed/updated/removed.

The owner, 2027-01-01: "Other problem: I saved the project and it created an ecproj file. When I double click on it I get a 'No installed app can open...' dialog. Is that a Rouge problem or an EffectCraft flatpak problem?"

## Done when

- [ ] Files and Default Apps recognize custom file extensions exported by installed Flatpaks (exports/share/mime/packages/*.xml) alongside /usr/share/mime, refreshing dynamically on app install/update/remove
- [ ] Security invariants enforced & tested with os-coordinator review (system /usr/share/mime always takes precedence; untrusted app XML cannot shadow system globs/types or register executable/desktop kinds)
- [ ] Verified end-to-end on both architectures: double-clicking a custom project file (like .ecproj) opens the installed Flatpak app

## Log

- 2027-01-01T23:30Z OS reads the apps' descriptions once, in the apps service, and hands out a checked list; Kit puts it behind the system's own table. The design is being written against that form
  - EffectCraft's package describes no file type at all today, so it needs its own repair beside ours; the Flatpak side has it ready. Eleven other apps of that maker with their own project files describe them already
- 2027-01-01T23:35Z started
- 2027-01-01T23:35Z Design written for the coordinator (stage 1, no product code):
  - The apps service reads each installed app's own file-type definitions; Kit asks it only when the system's table does not know a name, and the system's table always wins.
  - Tried on four real apps' definitions against the image's shared-mime-info 2.5.1. One rule as first drafted would refuse JSON project files; a change is proposed.
  - Waiting for the coordinator before any code.
- 2027-01-01T23:36Z The design is read by Kit's coordinator and with OS for reading. Kit asks for an app's types only where the system's table does not know the name; the system's types cannot be changed by an app. Next: OS fixes the form of the call, then both halves are built at the same time
- 2027-01-01T23:43Z Kit's half written on branch kit/t3138-app-kinds (e907f15f6a): Files, the dialogs' filters and the list of kinds take an installed app's own kinds from the apps service, behind the system's table. Unit tests and a behaviour check are running on hosted runners, against a stand-in for the service.
- 2027-01-02T00:02Z Kit's half is on kit/t3138-app-kinds (0568e5431f), in the form of OS's interface text:
  - Unit tests pass on a hosted arm64 runner (602, the seven new ones among them).
  - Behaviour check against a stand-in service: a double press in Files starts the stand-in app and the list of kinds has the name and endings; with the change taken out, all three steps fail.
  - A full kit run with the x86_64 jobs is going. OS's service itself is not in it, so nothing is yet checked against the real one.
  - The Default Apps page is not built in Settings yet, so the check reads the same list through the call that page uses.
- 2027-01-02T02:14Z Our half is read by the coordinator and in the branch for Desktop 97. Its whole run on both processors: 25,524 checks, no failure (53225694749). It acts once the base system's half (T3140) is in the same image; then a project file of EffectCraft's is opened from Files on a real computer before this is done
- 2027-01-02T02:22Z Full kit run 53225694749 on 6fde49409f is green on both processors, no FAIL line; the three behaviour steps for an app's own kind pass on both. Checked against a stand-in service only: OS's half is for image 46, and an end-to-end double press on an image is still to do. Ready for the coordinator to read and land.
- 2027-01-02T02:22Z assigned: kit-coordinator
- 2027-01-02T02:22Z Two limits to know: a file dialog's filter for a whole group, such as all images, finds an app's own kinds only if the same dialog also names one that the system lacks; and a kind's name is cut at 64 characters, as the system's are
- 2027-01-02T03:45Z On main with desktop 97 (6dded88ba7), for image 47. Left: seen on a real computer with that image

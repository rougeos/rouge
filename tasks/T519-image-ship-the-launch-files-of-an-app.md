---
id: T519
title: Image: ship the launch files of an app that runs without a window, the system apps' list, and their test (D225)
status: done
owner: os-coordinator
area: os
created: 2026-12-22
updated: 2026-12-23T13:30Z
---

## Goal

Asked by the desktop, from the design the owner accepted on 2026-12-22 (D225, task T486).

What the image needs (kit/docs/proposals/app-lifetime.md, section 8, "The base system"):

- for each app of ours that declares it runs without a window (Files first): its desktop entry with DBusActivatable=true, its D-Bus service file and its user unit, generated at build time from the app's declaration. The framework's command writes them (kit-react service-files, step 2 of the build, not written yet); the element installs them;
- the image's list of our own system apps that may run with no window and no indicator: Files alone today (D225, point 2), read by the session's background service;
- a check in the image's tests: an activated app runs in its unit in app.slice; a second activation reaches the same process; a Flatpak app's Activate works the same way; a sandboxed caller is refused by one of ours.

It waits for the framework's launch step; the desktop's coordinator says when the command exists.

## Done when

- [x] The three files installed for Files from its declaration
- [x] The list of system apps in the image, with Files alone
- [x] The image test passes on both architectures

## Log

- 2026-12-22T14:45Z Coordinator: from the desktop coordinator (its measurement in T486's first step), for the unit of an app that runs without a window: Environment=MALLOC_ARENA_MAX=2. Without it the launcher starts itself once more to set it (about 14 ms of each cold start); with it a kept process holds about 33 MB of private memory, not 88. Since the framework's command writes the unit, this is a line of the generated unit; the image only installs it. A wider form (the same setting for every app of ours) is the desktop's T522, to come with measurements
- 2026-12-22T18:21Z Coordinator: the framework's launch step is on main (8f26d575: the launch interface and the command that writes the three files, as the apps coordinator verified). Still to come before this can be built: Files' own declaration and activation (apps T552, in work), the fix that lets the image's resolver read the apps folder (apps T559, with the desktop's check T257), and a desktop pin that holds all three. Then the image agent prepares the element's change and I read it
- 2026-12-22T19:09Z Coordinator: what Files in the image waited for is nearly all on main now, as the apps and desktop coordinators report: the offline build fix (apps T559, ecfa615d), Files staying ready after its last window (apps T552), and an app's window size and title bar from its package file (kit T561, 266e8305). Still to come: apps T562 (Files moved to the declared window), then a pin of the desktop's elements that holds them, and the element itself. The pin in the combined run (base/next) is older than all three
- 2026-12-22T19:48Z started
- 2026-12-22T19:48Z Coordinator: started. Everything it waited for is on main (apps T552, T559 and T562 at 9b431d41; kit T561 at 266e8305). One agent builds it on base/files, on top of base/next: the desktop's elements pinned to a commit that holds them, the Files element with its three generated launch files, the list of system apps, the start at sign-in (T518's second item), and the tests. Nothing is pushed before the combined run is green
- 2026-12-22T19:49Z started
- 2026-12-22T19:55Z Worktree base/files made from origin/base/next (upstream unset, nothing pushed). Read: apps/files/README.md, app-lifetime.md sections 4, 6 and 8, changes.md since 3f948386, the generator (kit/packages/cli/node/service-files.mjs at 9b431d41), play.bst, launcher.bst, G7.
  - The pin stays 9b431d41 (main's later commits are task files only).
  - The generated unit has no ordering on the session: the image adds a wants link and a drop-in (After= and PartOf=graphical-session.target, as spec 34 asks of the desktop's units), the generated file unchanged.
  - Node is not in any local BuildStream cache, so the Files element cannot be built here without building Node from source: the build commands will be run outside BuildStream on the pinned tree instead, and the element itself only in CI.
- 2026-12-22T19:58Z Commit e369b245 (signed, not pushed): the desktop's five elements pinned to 9b431d41. node-host's vendored crates follow (rune-dbus and wayland-protocols-misc added to the lock): digest ed163ac7, read from a bst source fetch on rouge-base (aarch64); the compositor's lock and tree unchanged. apps.list and G7 drop --size/--title-bar where the package files declare the same; the tall Messages keeps --size 980x1400.
- 2026-12-22T20:03Z Elements written: os/elements/apps/files.bst (the app, the three generated files, the start at sign-in) and os/elements/apps/system-apps.bst (/usr/lib/rouge/system-apps.list, Files alone, each id checked against the image's apps). The play set's Files is now the real one; the prototype is no longer built.
  - bst show loads both on rouge-base (aarch64); product-absent check of oci/image.bst passes (11 listed); own-elements check passes (54 listed).
  - Node is not in the local cache (rouge/nodejs.bst buildable), so the element was not built by BuildStream here. Its build steps were run outside BuildStream on a git archive of 9b431d41, with the tools from the main checkout's node_modules: they pass; the bundle is the same on a second build (sha256 ddaac96d...); the generator wrote the three expected files.
  - Finding for the desktop coordinator: kit-react build and service-files both print 'kit.id com.rougeos.Files is outside io.rouge, our apps' namespace' (T533 not landed), so every start of Files on the image will log it too.
- 2026-12-22T20:03Z checked: The three files installed for Files from its declaration
- 2026-12-22T20:03Z checked: The list of system apps in the image, with Files alone
- 2026-12-22T20:03Z unchecked: The three files installed for Files from its declaration
- 2026-12-22T20:03Z unchecked: The list of system apps in the image, with Files alone
- 2026-12-22T20:03Z Items 1 and 2 unticked again: written and checked outside BuildStream only; they are true once a CI build of the image holds them.
- 2026-12-22T20:11Z Commit ce50614f (signed, not pushed): Files in the image.
  - apps/files.bst: the app at /usr/lib/rouge/apps/files; the three generated files at /usr/share/applications/com.rougeos.Files.desktop, /usr/share/dbus-1/services/com.rougeos.Files.service, /usr/lib/systemd/user/app-com.rougeos.Files.service, unchanged; a wants link from graphical-session.target and a drop-in (After=, PartOf=) for the start at sign-in.
  - apps/system-apps.bst: /usr/lib/rouge/system-apps.list, Files alone, checked at build time (its check run against a stand-in root: passes, and fails on an unknown id). Nothing reads it yet.
  - G8 in t_play (graphics group, x86_64): the files byte for byte against the image's own generator, at sign-in with no window owning its name, two Activate calls and the strip's opener reaching the same process, the data folder 700, stopped with the session. Its static script was run against a stand-in root on rouge-base.
  - Docs: os/docs/apps.md, os/README.md, os/docs/ci.md, spec 34 section 3.
  - Not done: the Flatpak Activate and the sandboxed caller's refusal (app-lifetime.md section 8, base system items 3 and 4); the accounts suite's test app is not D-Bus activatable, so it is not small.
  - Self-tests pass: ci-plan, test_harness (40), lab-tag, own-elements (54), service-check-test (110), test_node_modules, the integrity groups' plan; bst show of the new elements on both architectures; product-absent on oci/image.bst.
- 2026-12-22T20:12Z Coordinator: read the agent's two commits on base/files (e369b245 the pin of the desktop's elements to 9b431d41, ce50614f Files in the image; 19 files, +547 -33; signed, not pushed).
  - Files is built offline by its own element (os/elements/apps/files.bst) from the same commit as the framework's module, and installed under /usr/lib/rouge/apps/files with the three launch files exactly as the framework's command writes them.
  - Start at sign-in: a link from the session's target and a drop-in of ours that orders the unit after the target and stops it with it; the generated unit is untouched.
  - The list of system apps: /usr/lib/rouge/system-apps.list, Files alone, an element of its own; nothing reads it yet.
  - TEST and dev images only, as the framework itself.
  - A new check, G8 (integrity, graphics, x86_64): the files byte for byte, the unit active in app.slice with no window after sign-in and owning its bus name, an Activate opening one window in that same process, a second one reaching it, the data folder, and nothing left after the session stops.
  - Not built: Node is in no local cache, so the element was not built by BuildStream here; its build steps were run by hand outside it and gave the three files. Nothing has started on an image.
  - Left out: a Flatpak app's Activate and the refusal of a sandboxed caller (the accounts test app is not bus-activatable).
  - Confirmed by me: elements under os/elements/apps, the list's place and form, sign-in wired in the app's own element, TEST and dev only.
  - Waits for: the desktop's early-close fix (kit T569) on main, then one more pin move; and main's x86_64 cache entries, before its run
- 2026-12-22T20:13Z Coordinator: a hole in the new check, found by the apps coordinator's review of ce50614f and confirmed in the code: the helper that lists windows returns an empty list when its reading fails, so G8's two 'no window of Files' assertions could pass without having seen anything. Sent back to the agent: the reading must be known to have succeeded, with a known window of the session in the same reading; G7 is checked for the same hole
- 2026-12-22T20:14Z Commit 5 of the review fix (signed, not pushed): G8's window readings come from windows.py's new 'checked' form ({ok, error, windows}); a failed reading fails the check, and each 'no Files window' needs another session window in the same reading. G7's windows() is unchanged: no G7 assertion passes on a failed reading (its empty-list cases fail or get stricter). Python parse, test_harness (40) and the stand-in run of G8's static script pass; windows.py run against stand-in sockets: no socket, a good reply and a refusal give ok false, true, false, and the plain form still prints the list or [].
- 2026-12-22T20:14Z The review fix above is commit 433a19d1 on base/files (the previous entry's 'Commit 5' should read that).
- 2026-12-22T20:15Z Coordinator: read the fix commit 433a19d1 (the test file only, +66 -25, signed): G8's window readings go through a checked reading that is true only when the compositor answered ok with its list; the two no-window assertions also need another window of the session in the same reading; the comparisons after the launches need good readings and exactly one Files window. I checked the one thing that could make it always fail: the compositor at the pinned commit does answer the windows command with ok true (control.rs). G7 did not have the hole, by the agent's reading
- 2026-12-22T20:46Z Coordinator: the desktop's early-close fix is on main as 2eaf47ee (kit T569, read by the desktop coordinator in its run 51158887700). The agent moves the branch's pin to it, one commit on top. After that the branch waits only for main's x86_64 cache entries (main's run 51089909796, attempt 2, in its build step since about 20:15Z)
- 2026-12-22T23:26Z Stalled about 2.5 hours after the pin commit 8b2ef15d (20:51Z), with the ExecStart check's change in apps/files.bst uncommitted and nothing logged; stopped and resumed by the coordinator. Now: the tolerant checks, then the pin to dda277c7.
- 2026-12-22T23:26Z Coordinator: the agent stalled at 20:51Z, eleven seconds after its pin commit (8b2ef15d), with a change to the Files element uncommitted and nothing logged; nothing of its was running in the build machine. Found at 23:25Z, when I checked on it instead of waiting for its report: two and a half hours lost, and my watch's limit for this task (180 minutes) was too long to catch it. Stopped and resumed with its context. Its remaining work: the tolerant checks, and the pin once more to dda277c7, the desktop's launch-unit fix (kit T579: the generated unit is a bus service with its bus name), on main since 23:25Z
- 2026-12-22T23:28Z Commit 52e0451a (signed): Files' element reads the unit's ExecStart by its parts (start, --app, --bundle, --windowless as a word; other arguments are the generator's), asks for no Type=, and requires a BusName= line, if any, to be com.rougeos.Files.
  - Checked on the generated unit and 11 altered copies: as generated, --from-bus appended, and Type=dbus with BusName=com.rougeos.Files pass; a wrong or doubled BusName, no --windowless, --windowless=yes, two or no ExecStart, an app elsewhere and another program fail.
  - G8's wait after sign-in now ends on owner == MainPID and active/running. Parse and test_harness (40) pass.
  - Next: the pin to dda277c7.
- 2026-12-22T23:29Z Pin to dda277c7: git refs of the six elements moved; now the Cargo sources' digests through bst source fetch in the OrbStack machine, under the shared lock (a few minutes expected).
- 2026-12-22T23:32Z Commit 0627cc9f (signed): the six elements pinned to dda277c7.
  - Cargo digests unchanged (no lock changed in the range; fetch and a fresh vendoring through track gave the same values; git refs set back).
  - By-hand build at dda277c7 passes every step; the desktop entry and the bus file are byte-identical to before; the unit now says Type=dbus and BusName=com.rougeos.Files, and the element's new check accepts it.
  - The menu bar's piece file now carries 'keys = system' (T555); launcher.bst checks it. The bar's surface is 126 pt with 28 reserved and clear below: G7's reading of the bar (first non-black row in the middle column, windows' tops under it) is unchanged by that.
  - Self-tests pass (test_harness 40, own-elements 54, ci-plan, service-check-test 110/2 skipped, test_node_modules, lab-tag); bst show of the new elements resolves on aarch64 and x86_64.
- 2026-12-22T23:32Z Coordinator: read the two last commits on base/files (52e0451a the checks made tolerant of the generator's unit, 0627cc9f the six elements pinned to dda277c7; both signed, not pushed). The branch is complete as far as it can be without a run:
  - Files' unit at this pin is a bus service with its bus name (the generated unit quoted in the agent's report); the element accepts any unit type and checks the bus name when present; G8 waits for the name's owner to be the unit's main process with the unit active and running.
  - The menu bar's piece gains 'keys = system' at this pin (the bar takes the system keys); the launcher element checks that line.
  - A finding about our crate source, for later: 'bst source fetch' does not recompute a crate digest when the vendored crates are already cached, so a stale digest can pass; the pin move used 'bst source track' and set the refs back.
  - Waits for main's x86_64 cache entries; then one full run. For that run to show: G8 under the new unit type (running at sign-in, a launch reaching the same process, nothing left after the session stops), and G7's reading of the bar unchanged
- 2026-12-22T23:37Z Commit 8a537aa6 (signed): G7 reads the menu bar's bottom at a quarter of the screen's width (x 320 of 1280), clear of the bar's pill under its middle 368 points (T555); criterion and evidence say so.
  - Safe at that column: the bar's text is its start (menu and app name, short for Tasks and the demo) and its end; nothing under its 28 points there; below it, the background's gradient (no wallpaper on the image; darkest #3d4a5c) or a window's light top; the strip is at the bottom.
  - Parse and test_harness (40) pass.
- 2026-12-22T23:38Z Coordinator: read 8a537aa6 (G7 reads the bar's bottom at a quarter of the screen's width, clear of the bar's pill; signed, not pushed). Accepted. The branch's head for its run is 8a537aa6
- 2026-12-23T02:22Z Coordinator: the combined branch's full run 51215608652 (base/next 44ab366e) is green on every job: both images, the product images, lint on both architectures, the five account jobs, the five update jobs, the six integrity jobs and the two product ones; read job by job, and the graphics job's log for G7, G8 and G9. G8 passed all its checks: the generated files are the installed ones (root's, 644), the unit is of type dbus under BusName=com.rougeos.Files, Files runs at sign-in in its unit in app.slice with no window and owns its name, an Activate opens one window in the same process, a second Activate reaches the same process and the one window, a folder outside its Home is declined with no window, a folder of its Home opens one window and one saved row. G7 passed with the menu bar read at a quarter of the width. Merged to main as its own merge; spec 32 says where the list of system apps is
- 2026-12-23T02:26Z checked: The three files installed for Files from its declaration
- 2026-12-23T02:26Z checked: The list of system apps in the image, with Files alone
- 2026-12-23T02:26Z Coordinator: items 1 and 2 ticked from G8's evidence. Item 3 stays open: G8 ran on x86_64 only (no integrity job runs on aarch64); on aarch64 the image and lint are green and the element's own build checks passed. To close it: the same checks by hand on the aarch64 dev image in a VM on the Mac, with the next dev image
- 2026-12-23T04:07Z Coordinator: seen on the lab PC, on the published dev image of main at 4ae16f1f (x86_64, the real screen): Files active from sign-in with no window, its process owning com.rougeos.Files; folders' default app is com.rougeos.Files.desktop; gio open of the account's user folder opened one Files window in the same process, no restart. The system apps list is in the image with Files alone. Left for the third item: the same on the aarch64 image, by hand in the Mac's VM, since no integrity job runs there
- 2026-12-23T04:08Z Coordinator: how the third item gets done: os/tools/mac-vm already runs integrity.py's graphics tests (G1, G2) on the aarch64 TEST image under the Mac's hypervisor. Extended to take a test's name, it can run G7 there, which records G8 (Files), G9 (the system helper) and G10 (the sandboxed caller): the first reading of any of them on aarch64. Given to the pin's agent when the pin has landed, since it knows those tests; one VM of 4 GB on the Mac, through the shared lock
- 2026-12-23T04:38Z Pin agent: started the aarch64 reading of G7 to G10 in the Mac's VM (os/tools/mac-vm), on branch base/mac-vm-g7 from base/desktop-pin2's head, in the worktree build/worktrees/mac-vm-g7.
- 2026-12-23T04:38Z Pin agent: making the aarch64 disk from main's run 51227671453 into build/mac-vm-g7 (SSH port 2291). The sealing and install run in rouge-base through the shared lock. Meanwhile mac-vm gains a named test.
- 2026-12-23T04:45Z Pin agent: downloading image-aarch64 of run 51227671453. Meanwhile os/tools/mac-vm has gained 'test ID' (G1, G7); the test's VM holds a slot of the shared lock while it runs.
- 2026-12-23T04:51Z Pin agent: the aarch64 disk is made (424 s download, 24 s load, 114 s seal, 112 s install; 5.3 GiB). Its first start reached SSH in 22 s, the system running, the framework at 0b640296. Now running 'mac-vm test G7' (4 GB, 4 processors, HVF, llvmpipe).
- 2026-12-23T04:55Z Pin agent: mac-vm test G7 on the aarch64 TEST image of main's run 51227671453 (framework 0b640296), 4 GB, 4 processors, HVF, llvmpipe: G7, G8, G9 and G10 all PASS in 231 s.
  - G10 passes on this older image too: com.rougeos.Launch.Sandboxed has been in kit/crates/core/src/launch.rs since 8f26d575, before 0b640296. Only Stalled (T584) is new at aaa818af.
  - G9: the helper is 1,842,792 bytes. sound gave a value (Dummy Output, volume 1.0, not muted): PipeWire answers in this VM.
  - G7: windows drawn on llvmpipe (gpu-software). Console switch answered in 0.3 s.
  - Writing the docs next.
- 2026-12-23T04:56Z Pin agent: committed and pushed e68793a1 on base/mac-vm-g7 (signed; the branch is not on base.yml's trigger, so no run). It holds mac-vm's 'test ID', the docs in os/docs/mac-vm.md and os/docs/apps.md, and the aarch64 results. The VM is stopped. build/mac-vm-g7 holds 5.4 GB (the disk, its TPM, and test-g7's pictures and results). Next: a second run for G10 at an aarch64 image of the new pin, when the coordinator gives its run id.
- 2026-12-23T04:59Z Coordinator: the agent's report on aarch64 is read. In the Mac's VM under the hypervisor (4 GB, llvmpipe), on the aarch64 TEST image of main's run 51227671453: G7, G8, G9 and G10 all pass, in 231 s. G8: folders' default app is com.rougeos.Files.desktop, gio open of a folder outside Home opens no window and Files stays the same process, both Activates and the opener reach one process, a child folder opens one window. G10 passes there too: the refusal of a sandboxed caller was already in the framework at the pin before (only the stalled-caller refusal is new), so no second run is needed for it. The tool change (os/tools/mac-vm test ID) is on base/mac-vm-g7, one commit, to be read and merged by me. With the x86_64 runs and the lab PC, the third item holds: on aarch64 by hand, since no integrity job runs there
- 2026-12-23T04:59Z checked: The image test passes on both architectures
- 2026-12-23T04:59Z Pin agent: mac-vm test G7 is running; pictures up to G7's spelling were written within the first minute.
- 2026-12-23T05:03Z Coordinator: the tool's commit (e68793a1, os/tools/mac-vm test ID) is read whole: a named test on a copy of the disk, a slot of the shared lock held while its VM runs, the download's temporary file under the VM's folder. On the combined branch base/next-1223; it changes nothing a workflow runs
- 2026-12-23T05:16Z Coordinator: a measurement for the desktop's T590, on the lab PC (dev image 1.20261223.3262, a running session, KIT_TRACE_LAUNCH=1 by a runtime drop-in, removed after): Files' unit from systemd's start to the bus name owned, 84 and 80 ms with the page cache dropped, 36 ms warm. Nothing prints the first commit or first frame; the desktop adds a trace line, and G8 prints it once it is in a pin
- 2026-12-23T06:05Z Coordinator: the Mac VM tool's named tests (test G1, G7) land on main as their own merge (fde8d401)
- 2026-12-23T13:30Z done

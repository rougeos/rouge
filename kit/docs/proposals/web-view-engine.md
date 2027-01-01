# The web engine: how Chromium is embedded, built and kept up to date (proposal, T1659)

2026-12-26. A paper study with two small trials on prebuilt binaries; nothing of Chromium was built. Part of T1656. What a developer writes is T1658, the way of a frame is T1660, and what the system carries is T1662.

How claims are marked: **[src]** read in the public page that is linked. **[code]** read in public source, with the file; "main" is Chromium's main branch on 2026-12-26. **[run]** measured for this page, on hosted machines. **[ours]** from our own documents and trials. **[inf]** my inference: nobody has checked it.

## The answer in ten lines

1. **Layer:** our own embedding on Chrome's upper layer (`chrome/`), with a window class of ours that draws nothing. Chrome already has two such classes side by side, and its extensions work with no window at all **[run]**.
2. **Process:** the engine is a program of its own, one for each app that shows a page, inside that app's sandbox. It hands over pictures. A crash leaves the window standing.
3. **The line:** the messages between the framework and that program carry the interface number. Everything of Chromium's is on the engine's side.
4. **Sandbox:** the way today's Flatpak browsers use, made stricter with two things we already use for pictures: no network, and the kernel's own file and signal rules for each page. It widens nothing. On x86_64 our image gives all it needs, with no permission added. **Chromium itself has not been tried in the stricter way, and that is still the point most likely to change this plan** (section 3).
5. **Size:** about 400 MB unpacked, and a weekly repair rewrites four fifths of it **[run]**. It should be shared between accounts before the browser is public.
6. **Build:** 40 to 55 minutes on 64 rented processors for Linux, 3.5 hours for a Mac. A free hosted runner cannot do it in one job.
7. **Cost of machines:** about $18 a release for Linux, $53 for four targets, at published prices. Chromium had 68 stable releases in the last twelve months.
8. **Updates:** the engine updates on its own, never with the image, from the stable channel, within two days of a repair.
9. **Ordinary apps** use the same engine as the browser. A second one doubles the holes to close and saves nothing on the disk.
10. **First:** the rest of the sandbox trial, then the engine moved out of the app's process, both with prebuilt binaries. A build machine is rented only after those two.

**What I am least sure of,** worst first:

1. **The sandbox.** Chromium runs in Flatpak on our image in today's way, and a probe shows that the stricter place holds, both on x86_64. That Chromium's own page processes work in that place is my inference, and nothing was run with 16 KiB memory pages yet.
2. **The work.** "Tens of patches, not hundreds" is a guess, and so is what an upgrade costs us, until step 6 of the first month.
3. **Memory for each app.** 220 to 310 MB is a sum from the desk study, not a measurement of this design.
4. **Licenses and terms.** The codec fees come from a search result, and I have not read Google's terms for the extension store and the list of dangerous sites.

## 1. Which layer

| | On `chrome/` (recommended) | On `content/` with the extension layer | The ready-made framework (CEF), patched |
| --- | --- | --- | --- |
| Extensions | All of Chrome's | A part: Electron supports a subset and calls full support a non-goal **[src]** ([Electron](https://www.electronjs.org/docs/latest/api/extensions)) | All, but only in its windowed mode |
| The extension store | Chrome's own flow | Ours to write | Windowed mode only |
| Developer tools | Yes, also as a page we can place **[run]** | Yes | Yes |
| Downloads, print, PDF | Yes | The download yes; print and PDF are parts to wire up | Yes |
| Autofill, saved logins, updates of parts | Yes | Ours to write | Partly |
| Off-screen pictures | By a public call of the engine | The same | Yes, but not in its windowed mode |
| What we replace | Chrome's window and its dialogs | Little to replace, much to write | The wall between its two modes |
| What we carry | Our patches | Our patches and the missing features | Its 120 patch files (700 KB) and ours **[code]** |

Cells with no mark are my reading of the three sources, not trials **[inf]**.

**Why not the ready-made framework.** Its two modes still exclude each other: the source refuses with "Chrome style does not support windowless rendering" **[code]** (`libcef/browser/browser_host_create.cc`, master, 2026-12-26).

What changed there since the desk study of 2026-12-15 is small, and one thing is against us. It now follows only every second Chromium version, so none exists for 159, the current one **[src]** ([its branches](https://chromiumembedded.github.io/cef/branches_and_building)). Nearly all recent commits are by one person **[code]**.

**Why `chrome/` is possible without Chrome's window.** Three things in the tree already do it **[code, main]**:

- `BrowserWindow::CreateBrowserWindow` is the one place that picks the window. It has two production classes to choose from; ours would be the third (`chrome/browser/ui/views/frame/browser_window_factory.cc`). The interface has about 70 functions; Google's second class has 53 places marked as not written.
- Chrome's own mode without a window shares the whole `chrome/` layer (`chrome/browser/headless/README.md`).
- Extension code is being moved off the desktop window for Android (`extensions/buildflags/buildflags.gni`, `enable_extensions_core`).

**The trial [run].** Chrome for Testing 159.0.8154.112, Linux x86_64, no window, one small extension of ours, and the same page without it as the control.

| | With the extension | Without |
| --- | --- | --- |
| Its script in the page | ran, and turned the picture green | did not run; the picture stayed red |
| Its background worker | answered | no answer |
| A script its rule blocks | blocked | ran |
| Its popup, opened as an ordinary page | opened | (no extension) |
| Typed text, a download, developer tools as a page | worked | worked |
| Pictures handed over in 2 s of motion | 120 | 120 |

Not shown: the popup opened by the extension's own call gave no clear answer. The run had Chromium's sandbox off, since that container allows none, and it did not touch the store.

### Where our patches go

What a page's picture and input pass through, and the pieces of Chrome's interface to replace **[code, main]**. "Hook" means a place made for it, with no patch.

| Piece | Where | How |
| --- | --- | --- |
| The window | `BrowserWindow`, its factory | One line patched, a class of ours |
| The picture | `RenderWidgetHostView::CreateVideoCapturer`, viz's `FrameSinkVideoCapturerImpl` | Hook. One copy on the graphics card a frame. The frame is ours until we say done |
| The picture with no copy, later | viz's `OutputSurfaceProviderImpl`, `SkiaOutputDeviceBufferQueue` | A real patch. CEF's own touches 18 files |
| The beat of our display | `ExternalBeginFrameController` | A small patch where the compositor is made |
| Pointer, wheel, keys, input methods | `RenderWidgetHostImpl`, `blink::WebInputEvent` | Hook |
| A page's list (select) | A `RenderWidgetHostView` of its own | A small patch |
| File chooser, page dialogs, new windows | `SelectFileDialogFactory`, `WebContentsDelegate` | Hook |
| Permission, extension install, extension popup, menu, autofill list, downloads | `PermissionPrompt`, `ExtensionInstallPrompt`, `ExtensionViewHost`, `RenderViewContextMenu`, `AutofillPopupView`, `ChromeDownloadManagerDelegate` | A small patch each |
| The key for saved logins | `BrowserProcessImpl`, `SecretPortalKeyProvider`, `PosixKeyProvider` | A small patch (section 3) |
| Low memory | `MultiSourceMemoryPressureMonitor::SetSystemEvaluator` | Hook. That folder has no reader of Linux's own signal |
| The sandbox | `ZygoteHostImpl`, `sandbox/linux/services` | A patch. The one Flathub's Chromium carries is 19 files, about 900 lines |

I expect tens of patches, not hundreds **[inf]**. Step 6 of the first month counts them.

### Others who did it

| Who | What they carry | What is known of the work |
| --- | --- | --- |
| Vivaldi, on `chrome/` | Not published | One upgrade "just over two weeks"; about 10% of patched files conflict; repairs "a few hours"; every four-week release would need "at least two full teams" (2022) **[src]** ([Vivaldi](https://vivaldi.com/?p=441493)) |
| Brave, on `chrome/` | At least 1,672 patch files and 1,941 replaced files **[code]** | A repair ships in about a day (section 5) |
| Helium, on `chrome/` | 472 patches **[code]** | A repair shipped in a day (November 2026) |
| OpenAI's Atlas | Not published | Engine in a process of its own, driven over messages; "Atlas builds take minutes not hours", on a prebuilt engine **[src]** ([OWL](https://openai.com/index/building-chatgpt-atlas/)) |
| Electron, on `content/` | About 140 Chromium patches **[code]** | Follows every eight weeks **[src]** |

No team size that I found is published beside these. Vivaldi's figures are from before the two-week rhythm.

## 2. Which process

| | Inside the app's process (the proof) | A program of its own for each app (recommended) | One program for the whole account |
| --- | --- | --- | --- |
| The engine crashes | The app is gone, with unsaved work | The page shows "This page stopped"; the app goes on and starts it again | Every page of every app stops |
| Our JavaScript and the engine's loop | Share one main thread. The proof already froze once on this **[ours]** | Apart | Apart |
| Cookies and passwords | In the app's process, beside its code and packages | In the engine's process, in the app's own folder | One process holds those of all apps |
| A new engine without the app | Must match how the app was compiled | Only the messages must match | The same |
| Permissions | The app's | The app's | No longer the app's own: one program serves apps that may do different things |
| Memory: a browser and five apps, one small page each | About the same as the next | About 1.1 to 1.6 GB for the five **[inf]** | About 0.3 to 0.4 GB for the five **[inf]** |

The memory line is a sum from the desk study's figures: an engine with no page is 193 to 286 MB, a small page 24 to 28 MB. It was measured in a Linux virtual machine with no graphics card, not on our image.

**Recommended: a program of its own for each app.** One engine for the whole account would save about 1 GB with five such apps open. But one process would then hold every app's cookies and sign-ins, one crash would stop them all, and what it may do would no longer be what the person allowed that app.

Microsoft's web view does the same: a browser process apart from the app, one for each data folder, a `ProcessFailed` event, and updates without the app **[src]** ([process model](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/process-model)).

To hold the memory down **[inf]**: the program starts with the first page and ends some time after the last one closes. A sign-in page then costs its 250 MB for a minute and not all day.

"Password in the engine's process" is a wall against accidents, not against a hostile app: both are in one sandbox, and the app can read its own folder.

### What crosses, by name

| From the framework | From the engine |
| --- | --- |
| Hello (interface number, what I can do) | Hello (the same) |
| Open profile, close profile, clear data | Profile opened, profile failed |
| New page, adopt page, close page | Page made (held until adopted), page closed, page gone (crashed) |
| Go, back, forward, reload, stop, find, zoom, mute, sleep | State changed (one record, numbered) |
| Size, scale, visible, focus | Cursor, focus leaves the page, theme color |
| Beat (time, deadline, interval) | Picture (handle, changed part, order), list opened, list closed |
| Picture done | |
| Pointer, wheel, key, input method, drag | Key not used, drag started, text field's place |
| Declared shortcuts | Shortcut pressed |
| Answer (to a question) | Question (dialog, file, permission, sign-in, download, menu, leaving) |
| Send to page | Sent by page |
| Extension: install, remove, press its button | Extension: list changed, wants a popup |
| Memory is short | Pages put to sleep |
| Accessibility action | Accessibility tree changed |

Two answers cannot wait, so they are given in advance. A new window is always made and held until we adopt or close it. Shortcuts that go before the page are declared **[code]** (`WebContentsDelegate`).

### Where the numbered line runs

- **The framework's side** is a small library in `com.rougeos.Platform.Kit`. It finds the engine's program, starts it, speaks the messages, and gives pictures to our scene. No word of Chromium's is in it.
- **The engine's side** is the program and everything else.
- **The number is the extension's branch.** A new message or field is not a new number: each side says at the start what it can do, and ignores what it does not know. Taking something away, or changing its meaning, is a new number.
- When the number changes, both branches are published until no app in our source needs the old one. During that time every repair is built twice, so the number should change rarely.

## 3. The sandbox

**The problem.** Chromium shuts each page's process in twice: first an empty place of its own (kernel namespaces), then a filter on what it may ask of the kernel. Flatpak forbids the first to everything inside it, so an app cannot fake its own identity **[code]** (`common/flatpak-run.c`, 1.18.6).

**What Flatpak browsers do today [code].** Chrome's and Chromium's Flathub packages ask Flatpak's portal for one smaller sandbox. Chromium's "zygote", the process that copies itself for each new page, lives in there ([zypak](https://github.com/refi64/zypak); [Chromium's package](https://github.com/flathub/org.chromium.Chromium)). Firefox does without the first wall and calls it "(additional) defense in depth, not a required component to have sandboxing" **[src]** ([bug 1756236](https://bugzilla.mozilla.org/show_bug.cgi?id=1756236)).

**What it costs in safety [inf, from the code].** The filter stays whole. The person's files and the bus are out of reach. But pages' processes share one place instead of having one each, and by the flags Chromium's package sets, that place keeps the app's network. If the filter has a hole, a page finds more behind it than in ordinary Chrome.

Chromium declined to take this upstream in 2019 **[src]** ([its list](https://groups.google.com/a/chromium.org/g/security-dev/c/KlJ0XpVMrLE)). Flatpak's request for inner sandboxes is open since August 2024 **[src]** ([5921](https://github.com/flatpak/flatpak/issues/5921)).

### What our system can offer

| | What | A page's process is held by | Widens anything? |
| --- | --- | --- | --- |
| A | The way of today's packages | One shared smaller sandbox, the filter | No |
| **A+ (recommended)** | A, asked for **without network**, and each page's process also puts itself under the kernel's Landlock rules | The same, and: opens no file, cannot signal, trace or read another page's process | No |
| B | A smaller sandbox for each page | A place of its own, the filter | No, but about 20 to 40 ms and 12 MB or more a page, and see the trap below |
| C | A patch of ours to Flatpak: the engine's signed files alone may make namespaces | Chromium's own two walls, as in ordinary Chrome | **Yes. The owner's ruling** |

A+ is not a new idea here. Our picture helper runs exactly so inside Flatpak: a smaller sandbox, no network, Landlock, a filter. A probe in it reached no file, no port, no bus and no other process **[ours]** (`os/docs/picture-helper.md`). It has not been tried with Chromium.

It needs every part. With the helper's own walls, Landlock alone still lets a process reach a bus, a socket that is a file, and UDP; the filter alone still lets it open files **[run]** (T1676). The smaller sandbox takes away the bus and the network around both.

What A+ still lacks beside ordinary Chrome: an empty file tree and a process list of each page's own.

**A trap for B, and for restarts [code].** The portal starts a smaller sandbox with the app's and the runtime's build that the app began with, but it holds no extension's build (`portal/flatpak-portal.c`, `common/flatpak-dir-utils.c`, 1.18.6). So a smaller sandbox asked for after an update gets the **new** engine's files under the old program. Chromium cannot mix versions, which is one reason its zygote exists **[src]** ([zygote](https://chromium.googlesource.com/chromium/src/+/main/docs/linux/zygote.md)). A and A+ meet this only if the zygote has to be started again.

### The trial that settles it

It needs no build. The base system's coordinator runs it (T1674) with Flathub's prebuilt Chromium 159, under our permission ceiling with nothing added. The first steps were made on 2026-12-26 on an x86_64 test computer with main's image of that day **[ours]**.

| # | What is done | Passes when | x86_64 |
| --- | --- | --- | --- |
| 1 | Chromium starts under the ceiling, `chrome://sandbox` is read | It starts without `--no-sandbox`, and names both the Flatpak sandbox and the filter as on | **Passed** |
| 2 | For each page's process, `/proc/PID/status` and `/proc/PID/ns` are read from outside | The filter is on, no privilege is left, and mount and process namespaces are not the app's | **Passed.** All pages share one such place |
| 3 | A probe takes the zygote's place: one portal call without network, 20 copies, each under Landlock and a filter | From one copy: no file of the person's or the app's, no network, no bus, no signal to, trace of or memory of another copy | **Passed:** 14 tries, all refused, and each seen to succeed where the walls are left out (T1676) |
| 4 | Chromium is killed 200 times while pages open | No process is left after 5 seconds | **Passed** |
| 5 | The package is replaced by the next build while a window is open, then ten new pages are opened | All open, all of the old version | **Passed.** The next start had the new one |
| 6 | Time to a new page's process | Under 100 ms | **Passed** |

Left: all six on the image with 16 KiB pages.

Memory beside the same build outside Flatpak is not compared: nothing is run outside a sandbox for it.

**What step 5 does not show.** There the engine was the app's own package, and the portal holds that build. As an extension it is not held (the trap above). The third step of the first month tries that.

**What step 3 does not show.** The probe stood in the page's place, not Chromium. Its pages must still work with no network and under Landlock. Asking for both is a change to Chromium, so the first build of ours tries it (step 5 of the first month).

**What it means.** On x86_64 the plan stands: A+. If the 16 KiB image fails where x86_64 passed, that is a fault to find, not another plan. If Chromium's pages cannot work under A+, C goes to the owner, with what it opens, beside A alone, which is what today's Flatpak browsers give. If both are refused, a web view shows only an app's own pages and known sign-in sites, and the browser waits.

### What the trial showed about today's way

**The pages' network is the app's.** Chromium's own page says "Yes" to a network of its own, and read from outside it is not so. So our checks read the kernel's own answer, never the engine's page.

**Two helpers stay in the app's own sandbox,** beside the pages' smaller one: the graphics process and the network service. Ordinary Chrome on Linux does not shut them in either **[code, main]**. The graphics process has only its filter (`content/browser/gpu/gpu_process_host.cc`), and the network service's sandbox is off by default (`sandbox/policy/features.cc`).

For A+ this means:

- **Pages can lose the network.** They load through the network service, by messages, and that one keeps it **[inf]**.
- **A+ shuts in pages, not these two.** A page that breaks into one of them reaches at most what the app has: its saved sign-ins, its network, and the person's own files. Every app of ours gets `~/files` (D24, D26), and the probe read a file there from the app's sandbox. From a page's place it was not there.
- **For an app with one sign-in page** that is little. For the browser it is every site's sign-ins, as in ordinary Chrome on Linux.
- **Shutting them in further is later work:** the network service has a sandbox that can be switched on, and the graphics process could take file rules of its own **[inf]**. Neither holds up the first month.
- **Or the browser gets less.** It could go without `~/files` and reach a file only when the person picks it, a switch that the app model already names (`specs/03-app-model.md`). That changes a default of the owner's (D26), so it is question 8.

### In both places

An app of another maker is always in Flatpak. The browser may be one of the system's own programs, and there Chromium's own two walls work as in ordinary Chrome, if the browser's unit lets it make namespaces **[inf]**.

I would still run the browser in Flatpak, as A+. Then there is one way to test, and the browser's own faults are held in too.

### Four smaller things

- **The key for saved logins.** Chromium has a reader for the secret portal, but does not encrypt with it by default, and falls back to a fixed key that is in its public source **[code, main]** (`chrome/browser/browser_features.cc`, `posix_key_provider.cc`). Our patch turns the first on and takes the fallback out: with no key, a login is not saved, and the person is told. It needs T1536.
- **Low memory.** Chromium drops hidden pages when told that memory is short. Flatpak apps have a portal for that signal **[src]** ([MemoryMonitor](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.MemoryMonitor.html)). The framework passes it on. Nothing the person sees is ended (D197).
- **16 KiB memory pages.** The arm64 files of Chrome and of CEF are laid out for up to 64 KiB, so they load **[run]**. Chromium's allocator reads the page size at start **[code]** (`page_allocator_constants.h`). A crash on such machines was repaired in 133 **[src]** ([Asahi](https://asahilinux.org/docs/sw/broken-software/)). I did not read the JavaScript engine, and nothing was started there: the trial does.
- **Video decoding by the graphics hardware** does not work in our sandbox today, on any machine (T603). Without it video is decoded by the processor: it plays, and costs battery.

### Where the files live

| Measured **[run]** | x86_64 | arm64 |
| --- | --- | --- |
| Chrome 159.0.8154.112, unpacked | 481 MB | 470 MB |
| Of that, the main program | 312 MB | 302 MB |
| CEF 158.0.7, without debug symbols | 398 MB | not measured |
| Rewritten by a repair (159 .107 to .112) | 395 MB, 82% | 386 MB, 82% |
| Rewritten by a new version (158 to 159) | 459 MB, 95% | 450 MB, 96% |
| Download of a repair, the four largest changed files: whole, and as a difference | 148 MB, 80 MB | 145 MB, 76 MB |

Chrome's figure includes about 70 MB of Google's own parts that we would not have, so I count ours as 400 MB **[inf]**.

- **Within an account** the browser and all apps use one copy: one extension, the same files. The kernel keeps one copy of its code (about 240 MB) in memory for all of them **[inf]**.
- **Between accounts** nothing is shared today. Each holds 400 MB, and twice that while an old engine is open. At 68 releases a year, each writes about 27 GB a year.

**So, for the OS coordinator's question:** sharing between accounts is not needed for the first month, but should come before the browser is public. Almost nothing carries over from one release to the next, so sharing within an account's own history saves little.

## 4. The build

**What Google asks for:** 8 GB of memory at least and more than 16 recommended, 100 GB of disk; for Windows, "64 GB is not excessive" **[src]** ([Linux](https://chromium.googlesource.com/chromium/src/+/main/docs/linux/build_instructions.md), [Windows](https://chromium.googlesource.com/chromium/src/+/main/docs/windows_build_instructions.md)).

**What public builds take,** read from their own logs:

| Target | Machine | Time | Whose, when |
| --- | --- | --- | --- |
| Linux x86_64 | 64 processors | 39 min | Helium, 2026-12-16 ([runs](https://github.com/imputnet/helium-linux/actions)) |
| Linux arm64 | the same x86_64 kind | 55 min | the same |
| Linux x86_64 | 16 to 32 processors | 209 min | Flathub's Chromium, 2026-12-18 ([runs](https://github.com/flathub-infra/vorarbeiter/actions)) |
| Linux arm64 | 16 to 32 processors | 343 min | the same |
| Linux x86_64, arm64 | Debian's, 6 at a time | 15 h, 13 h 45 | 2026-12-20 ([logs](https://buildd.debian.org/status/logs.php?pkg=chromium)) |
| macOS arm64, x86_64 | 8 processors, 20 GB, a Mac | 3 h 33, 5 h 23 | Helium, 2026-12-09 ([runs](https://github.com/imputnet/helium-macos/actions)) |
| Windows x86_64, arm64 | 64 processors | 71 min, 98 min | Helium, 2026-12-04 ([runs](https://github.com/imputnet/helium-windows/actions)) |
| Windows arm64 | GitHub's free runner | 12 jobs one after another, over 2 days | ungoogled-chromium, 2026-12-03 |

These differ in how far they optimize, so they compare only roughly. **After a small patch:** I found no published time. The compiler's work is short, but a release build links the whole program again. Step 4 measures it.

**What a free hosted runner cannot do.** It has 4 processors, 16 GB, 14 GB of disk and 6 hours for a job. The source with its history is about 30 GB. One project gets through by chaining twelve jobs (the last line above): two days for a repair is too slow.

**What the build machine must be [inf].**

| | For releases | For working on patches |
| --- | --- | --- |
| Processors, memory | 64 and 128 GB or more | 32 to 64 and 128 GB |
| Disk | 200 GB, thrown away each time | 1 TB, fast, kept |
| Which | Linux x86_64 builds both Linux targets, and Windows with limits ([cross](https://chromium.googlesource.com/chromium/src/+/main/docs/win_cross.md)); a Mac for macOS | Linux x86_64 |

**Prices, read 2026-12-26, before tax:**

| Way | Price | What it gives |
| --- | --- | --- |
| Rented by the minute, for the builds above ([Depot](https://depot.dev/docs/github-actions/runner-types)) | Linux 64: $0.192; Mac 8: $0.08; Windows 64: $0.256 | $7 + $11 a Linux release, $17 a Mac one, $18 a Windows one |
| GitHub's larger runners, a paid plan needed | Linux 64: $0.162; arm 64: $0.098; Mac 12: $0.077 a minute | The same place as our other builds; 6 hours a job |
| Amazon, by the hour | 64 processors and 128 GB: $3.45; arm: $2.55 | A machine of ours while it runs; the disk is extra |
| Hetzner AX162, by the month | €614, and €304 once | 48 cores, always there: about €7,700 the first year |
| A machine of our own, bought ([System76 Thelio Major](https://system76.com/desktops/thelio-major)) | From $7,999 with 24 cores. With 64 cores about $11,500 **[inf]**, before more memory | Always there, for releases and patch work. macOS needs a Mac beside it, from $2,499 ([Mac Studio](https://www.apple.com/shop/buy-mac/mac-studio)) |

I take the Linux runner those builds name to be the 64-processor one in the price list. At 68 releases a year that is about **$1,200 for Linux and $3,600 for four targets** by the minute, each built once. Failed and trial builds come on top; I would plan for double.

The shop does not show its price for 64 cores. I added the difference between the two processors' launch prices, $4,999 and $1,499 **[src]** ([Tom's Hardware](https://www.tomshardware.com/pc-components/cpus/threadripper-9000-cpus-will-revive-the-hedt-market-on-july-31-starting-at-usd1-499-for-24-cores-the-flagship-64-core-chip-will-set-you-back-usd4-999)).

**What a machine of our own does to a release:**

- **Time.** That 64-core processor built Chromium in 48 minutes in a test on Windows **[src]** ([Gamers Nexus](https://gamersnexus.net/cpus/amd-threadripper-9980x-64-core-cpu-review-benchmarks), August 2025; not a release build). One machine builds the targets one after another: about an hour and a half for both Linux ones, where two rented machines take under an hour **[inf]**. Both fit the two days.
- **Money.** For releases alone it takes about nine years to pay for itself with Linux only, and about four with a Mac and all targets; half that if we build everything twice **[inf]**. It pays sooner if someone works on patches every day.
- **Risk.** When it is off or broken, no repair goes out. So renting has to stay ready as the second way.

**Caches.** Chromium's build tool can keep each compiled piece in a shared store **[src]** (the Linux page above). It helps patch work and little at a new version. Only our own machines may write to it: whoever writes there writes our engine.

**BuildStream.** Nobody was found to have an element for Chromium. Three facts decide the shape **[inf]**:

- One element is one build from zero, with no network inside, so no shared store of pieces. That is right for a release and useless for daily patch work.
- So releases are an element, from the pinned source archive, compiler and profile. Patch work happens in a plain checkout.
- It must be a project of its own, whose finished result is pinned by its hash. The image's build then never builds the engine.

For arm64, Google ships its Linux compiler for x86_64 only, so we build arm64 from x86_64, as Chromium's page advises ([Arm](https://chromium.googlesource.com/chromium/src/+/main/docs/linux/chromium_arm.md)).

**The same bits twice.** Chromium calls this a project goal and checks it on Linux and Windows **[src]** ([page](https://chromium.googlesource.com/chromium/src/+/main/docs/deterministic_builds.md)). The page does not say it of release builds, so we measure ours: two builds, compared.

**Codecs: facts only.**

- Chromium builds with AV1, VP8, VP9, Opus, MP3 and FLAC. H.264 and AAC, which many sites use, are a build switch **[src]** ([differences](https://chromium.googlesource.com/chromium/src/+/main/docs/chromium_browser_vs_google_chrome.md)).
- The switch settles the code, not the patents. The H.264 pool's fees for products are reported as none for the first 100,000 units a year, then $0.20, then $0.10 above 5 million. I read this in a search result; the page itself did not open.
- Flathub's Chromium keeps these codecs in a separate package. The library can be apart from the engine, so the choice can change without a new engine **[code]**.
- Cisco's free H.264 is covered only as the file Cisco itself hands out.
- I found no terms for H.265 that fit us, and I am no lawyer.

## 5. Staying current

**The rhythm.** A new version every two weeks since September 2026, and repairs about weekly between. In the last twelve months: 17 versions, 68 stable releases on Linux; at the new rhythm it is 26 versions a year **[src]** ([dashboard](https://chromiumdash.appspot.com/releases?platform=Linux), [announcement](https://developer.chrome.com/blog/chrome-two-week-release)).

There is also a slow channel, a new version every eight weeks with repairs carried back. Chromium's own page recommends stable "for any team where security is a primary concern" **[src]** ([cycle](https://chromium.googlesource.com/chromium/src/+/lkgr/docs/process/release_cycle.md)).

**How soon a hole is used.** A repair is public the moment it is released, and shows where the hole was. One 2026 report finds about 3 days on average from disclosure to use, over all software **[src]** ([Rapid7](https://www.rapid7.com/blog/post/tr-q3-2026-threat-update-attackers-exploiting-vulnerabilities-within-3-days/)). For Chrome itself, the press had counted seven holes used before their repair in 2026 by September 9; I read that in search results, not in Google's own notes.

**How fast others follow:**

| Who | From Chrome's release to theirs | Read from |
| --- | --- | --- |
| Brave | about 1 day (159 .107: 12-15 to 12-16; the next: 12-17 to 12-18) | its releases |
| Helium | 1 day (one repair of 11-23) | [press](https://piunikaweb.com/2026/11/29/helium-browser-leads-the-pack-in-a-race-to-patch-critical-security-flaw/) |
| Flathub's Chromium | 1 to 3 days, six releases | its builds |
| CEF | 2 days on stable, 6 on the slow channel; no 159 | its build list |

**What our path has to be.** On its own, not with the image: an image needs its own build and tests and a restart of the computer. The target I propose is two days for any repair, and one for a hole already in use.

**An open app keeps its old engine.** So a repair helps only after a restart of the app. The system must see that a newer engine is there and say so. Today its word `restart` compares only the app's own build (T1662). Since the browser comes back with its tabs (D501), restarting it costs little.

**An upgrade, step by step:**

1. A job sees the release and opens a branch.
2. Our patches are applied. A repair should apply untouched; a new version will have conflicts, solved by an agent and read by a second one.
3. All targets build at once, on rented machines.
4. Checks: the messages of section 2 against the framework of today and the oldest one still served; the sandbox probe; extensions; pictures; memory and start time against the last release.
5. A person's word for a new version. Whether repairs go out without one is a question below.
6. Signed and published. Computers fetch it by themselves.
7. The old version stays ready to be published again. Going back brings old holes back, and a profile may not open in an older engine, so it is for emergencies.

To meet the target for a new version, steps 1 to 4 run on the beta channel before the stable release, so most conflicts are solved ahead.

## 6. Ordinary apps

| | The same engine (recommended) | CEF for apps, ours for the browser |
| --- | --- | --- |
| On the disk, with the browser there | 400 MB | 800 MB |
| On the disk, no browser | 400 MB | 400 MB |
| Repairs to publish | One | Two; for CEF 2 to 6 days later, and none for odd versions |
| Linux pictures, input methods, accessibility | Solved once | Solved twice, in two ways |
| Ready first | Later | Sooner |

**Recommended: the same engine.** Chromium's extension and profile parts are in the file but asleep, and an app cannot reach them: they are not in the framework's interface.

Until ours exists, CEF stands behind the same messages. So an app written in the meantime does not change.

On macOS and Windows there is no shared package: an app with a web view carries its own 350 to 400 MB and must be updated for each repair. That is for the day we ship such apps there.

## 7. The first month

In order. Each step can stop the ones after it. I give no dates: only the builds have times I can stand behind.

| # | Step | With | Proves | Turn back if |
| --- | --- | --- | --- | --- |
| 1 | The rest of the sandbox trial of section 3 | Prebuilt Chromium, the probe, our image with 16 KiB pages | The same answers there as on x86_64 | The engine does not run there, and the cause is not ours to mend |
| 2 | The engine in a program of its own, behind the messages | Prebuilt CEF, today's adapter | The line, a crash that leaves the window, who owns a picture, memory for each app | Pictures or keys arrive clearly later than in one process |
| 3 | That program as an extension, replaced under an open app | The same | Delivery and the number (with T1662) | A new engine cannot come without a new app |
| 4 | Stock Chromium on a rented machine, Linux, twice, then after a one-line change | The owner's yes to renting | Time, cost, the same bits twice, the time after a patch | A release costs many times the table above |
| 5 | Our window class and picture path; one tab in a window of ours, one extension; its pages under A+ | That machine | The layer, and the stricter sandbox with Chromium itself | The class cannot stay apart, and patches spread through `chrome/`. Or pages cannot work under A+, and the owner accepts neither C nor A alone |
| 6 | The same patches carried to the next version two weeks later | The same | What an upgrade costs us: conflicts, hours, tokens | It cannot be done within the two weeks |

Step 6 is the real decision. Before it, everything but the patches is of use with CEF too.

If step 5 or 6 fails, the way back is CEF for ordinary apps, and the browser's extensions go to the owner again.

## 8. For the system (T1662)

What this plan asks the image and the delivery to carry or offer. A list, not a request for permissions.

1. The engine's extension, for each processor, its branch the interface number.
2. Flatpak's portal holding the engine's build for smaller sandboxes, as it does the app's. Needed for B, and good for A+.
3. The word `restart` also when only the engine is newer.
4. No new permission for A+: the ceiling already grants the call to Flatpak's portal and the graphics card.
5. Landlock version 6 in every kernel we ship, the 16 KiB one too. The picture helper already needs it.
6. One copy of the engine for all accounts, before the browser is public: 400 MB each, 82% new with every repair.
7. The secret portal (T1536), and the memory portal carrying the system's own signal.
8. Video decoding for sandboxed apps (T603), when the owner rules on it.
9. The rest of the trial of section 3 (T1674).

## For the owner

By when an answer holds up work. Step 1, the rest of the sandbox trial, needs none.

### Before step 2, the engine in a program of its own

Answered on 2026-12-27: yes ([D255](../../../decisions/D255-web-pages-inside-apps.md)).

| # | Question | I recommend | What it costs |
| --- | --- | --- | --- |
| 1 | Is 220 to 310 MB for each app with an open page acceptable? | Yes, with the engine ended soon after its last page closes | About 1 GB more than one shared engine, with five such apps open. The shared one would hold every app's sign-ins in one process, stop all of them in one crash, and have permissions that are no longer each app's own |

### Before step 4, when something is rented

| # | Question | I recommend | What it costs |
| --- | --- | --- | --- |
| 2 | Where is the engine built: rented by the minute or hour, rented by the month, or on a machine we buy? | By the minute for releases, by the hour for patch work. Decide on a machine by the month or a bought one after step 6, when the work is known | By the minute: about $1,200 a year for Linux, $3,600 for four targets, twice that with trials, and an account with a provider. By the month: about €7,700 the first year. Bought: about $11,500, and a Mac from $2,499 |
| 3 | Do we follow the fast channel or the slow one? | The fast one | About 68 releases a year, 26 of them new versions at today's rhythm. The slow one has 6 or 7 new versions a year, but Chromium itself advises against it where security comes first |

### Before anything is public

| # | Question | I recommend | What it costs |
| --- | --- | --- | --- |
| 4 | May a repair go out when all checks pass, with nobody's word? | Yes for repairs, no for new versions | A bad one can reach people before anyone looked. With a person in between, a weekend can cost the two days |
| 5 | An open browser goes on with the old engine. How hard does it ask to be restarted? | A quiet mark; a clear message when the hole is already in use; never by itself | Some people stay on an old engine for days |
| 6 | H.264 and AAC: in the engine, in a package beside it, or not at all? | A package beside it, and a lawyer's reading before the first public release | The reading, and perhaps fees later. Without them many videos do not play |
| 7 | The extension store, the list of dangerous sites and some updates are Google's services, and some need keys from Google. Do we use them? | Yes for the store and the list, after their terms are read. I have not read them | Addresses and requests go to Google, which people should be told. Without the store, extensions are installed from files |
| 8 | Every app may read and write the person's files in `~/files` (D26). Does the browser get that too? | No: only a folder for downloads, and any other file when the person picks it or drops it on a page | Every upload goes through the picker, and saving anywhere but the downloads folder asks each time. A page saved on the disk opens only when picked. In return, a page that breaks into the engine's own processes finds the downloads and the sign-ins, and no other file of the person's |

**Not asked yet:** loosening Flatpak for the engine alone (C). It comes only if step 5 shows that Chromium's pages cannot work under A+.

# Delivering the web engine

Design for T1662, 2026-12-27. Built: the extension, its test app, the packaging, the service's changes, tests DL6 to DL8 and DL10. It follows [app delivery](app-delivery.md) and the [engine's plan](../../kit/docs/proposals/web-view-engine.md).

**[read]** in source (ours, or Flatpak 1.18.6), **[tried]** with Flatpak 1.18.6 in a Linux build machine with stand-in packages, **[inf]** inferred.

## The extension

| | |
| --- | --- |
| Name | `com.rougeos.Platform.Web`, in our own source |
| Branch | `<number>-<platform's branch>`, today `1-26.08`. The number is `NUMBER` in `kit/crates/web/src/line.rs` [read], taken from there by the element |
| Mounted at | `/app/lib/web-engine` |
| Metadata | `[Runtime] name=…`, and `[Rouge Web Engine]`: `interface=1`, the engine's version, `ready-made=true` |
| Launcher | `kit-web-engine`, a script that starts the engine of one folder through the helper that shuts pages in |
| One folder | `<build>/`: everything below, and the helper. `<build>` is the hash of all that is in it |
| Program | `<build>/kit-web-engine` (kit's crate `web-cef`), built from our source at a pinned commit |
| Helper | `<build>/zypak/`: [zypak](https://github.com/refi64/zypak), built from source at a pinned commit with patches of ours (`delivery/zypak.bst`, `os/patches/zypak/`) |
| Engine | `libcef.so` without debug symbols, `v8_context_snapshot.bin`, the `.pak` files, `icudtl.dat`, `locales/`, the software Vulkan files |
| Licences | CEF's `LICENSE.txt` (BSD), Chromium's `CREDITS.html` for its third-party parts, the helper's (BSD), ours and the Rust crates' |
| One empty file | `lib/web-engine/.ref` inside the extension's files. See [updates](#updates) |

`chrome-sandbox` (setuid) is left out. Ready-made CEF builds carry no H.264 or AAC [inf].

**Three elements.** `delivery/zypak.bst` builds the helper. `delivery/cef-ready-made.bst` is the only one that knows where the engine's files come from, so our own build replaces it alone. It takes the archive of `kit/crates/web-cef/fetch.sh`, checks that script's SHA-1 and pins a SHA-256. Both archives match the script's sums today, and both hold the two licence files [tried]. `delivery/web-engine.bst` makes the extension. It stops on a library of the engine's or the helper's that is neither in the Platform's list nor in the extension.

The branch holds the platform's branch because the program and its libraries are built against one Platform. A repair keeps the branch, so it replaces the engine in place and no app is built again.

## Pages are shut in

Pages are shut in by the engine's own protection through a helper (T2783). Flatpak lets nothing inside a package make the engine's own sandbox, so the helper stands where the engine looks for its own, and each page's process is started in a smaller sandbox of the app's, with the engine's filter inside it. The app asks for no right for this.

- The launcher starts the engine through the helper. Without the helper, or where Flatpak gives no smaller sandbox, the engine shows **no page** in a package and says why.
- Because every file of the engine is in a folder named after its contents, a smaller sandbox, which Flatpak starts with the newest of an extension's files, never runs a newer engine's files under an open app's program. An engine that an app starts after an update shows no page and asks for a restart of the app.
- `os/tests/web-walls.py` reads, from outside the app's sandbox, what a page's process reaches: no file of the person's, no network of its own, no bus, no other process of the app's. DL7, DL8 and G7's Cosmos run it. `os/tests/web-walls-hosted` runs it on a hosted runner, with the two cases that have to be red (no helper; a helper that runs pages open).

## A product may not take it

The files are not our build of Chromium. Decided in D570: the ready-made engine may be on the TEST and development images, pinned by hash and with its licences, until our own build is there; never on a product image.

- the image takes the extension straight into its own installation, for Cosmos (`delivery/core.bst`, T2731), and puts the engine's licence and Chromium's credits in `/usr/share/licenses/rouge-web-engine`;
- the elements are in `os/files/product-absent`;
- the engine is never in the repository of `repo.bst`, which checks that: its test app has one of its own (`delivery/web-test-repo.bst`);
- `app-publish` refuses a commit marked `ready-made=true` unless given `--allow-ready-made`, which only the test passes.

A base run's image and `app-repo` artifacts hold CEF's files, as any public run's artifacts.

## How an app names it

A developer writes nothing. `kit-react package` adds a second `[Extension]` group (`no-autodownload=false`, `autodelete=false`) and the empty mount folder when `package.json` depends on `@rouge-kit/web`. The names come from `framework.json`: `web_engine`, `web_engine_branch`, `web_engine_directory`. With a framework that names none, packaging such an app stops with a sentence.

**When it is not there**, Flatpak starts the app all the same and the folder is empty [tried]. The page says "This page stopped". At an install, a source that lacks the extension is passed over in silence [read], so `app-publish` refuses an app whose extension the state does not hold.

**A download that fails** would leave the app installed without its engine, so every extension that a framework app declares is vital to the apps service (`halves.rs`): an install or a repair that cannot bring it fails.

## How the framework finds the program

The framework finds it by the variable it already reads. `kit-run`, which is ours, sets `KIT_WEB_ENGINE=/app/lib/web-engine/kit-web-engine` when that program is there and unsets it otherwise, so a person's own variable never reaches an installed app.

The module of `os/elements/kit/node-host.bst` is built with the `web` feature for this. That module is in no product image (`product-absent`).

## Updates

**It arrives by itself** with no change: the service's daily round sees it as a part that apps share. It waits while any open app declares it, until the app is closed or nobody is at the computer (D540) [read]. So a browser that is open all day keeps the engine from being fetched.

**An open app must keep its old files, and today it would not.** Flatpak looks for the file that locks an extension at `files/<its mount folder>/.ref`. Without it, an update deletes the old checkout under the open app: its `/app/lib/...` folder was empty afterwards. With the empty file, the old files stayed, the next start had the new ones [tried].

The framework's extension lacks the file too. It does no harm while each commit is its own branch, but it will with a numbered branch. `framework.bst` ships the same empty file.

**How an open app learns of it.** With the lock, Flatpak writes `/app/lib/web-engine/.updated` into the old checkout when a newer one is installed [tried]. The app can read it with no permission and no service. The framework could tell the page's app (a kit task). Flatpak's update monitor reports the app's own build only [read].

For the system's side, two meanings of `com.rougeos.Apps` are wider (agreed, built). They hold for the framework's extension too: after an update of the framework every open app of it says `restart`.

1. `restart` is also true when an open start took another build of a declared extension than the one installed (today: the app's build only).
2. An app's `update` is also true when an extension it declares has something newer. Without this, a store cannot say that closing the browser brings a repair.

## The trap of a smaller sandbox

Flatpak's portal holds the app's and runtime's builds for a smaller sandbox, and no extension's [read]: a smaller sandbox gets the newest of an extension's files. So the engine's files are in a folder named after their contents (above), and an engine that would start under an app whose extension was updated looks for `.updated` first and shows no page, with the reason [read, `walls.rs`]. Holding the build in the portal is a patch to Flatpak, and the owner's ruling. The framework's picture helper has the same trap, once its branch is numbered.

## Disk

To be measured in step 2. The expectation, from 398 MB for CEF 158 on x86_64 without debug symbols (the plan's figure; arm64 not measured):

| | Engine |
| --- | --- |
| One account | about 400 MB, once for all its apps |
| Two accounts | about 800 MB: each has its own copy (T1017) |
| One account, the old one still open after a repair | about 730 MB if a repair rewrites 82% as Chrome's does [inf]; unchanged files are shared |
| Two numbers side by side | about 800 MB |

The old checkout goes at the next install, update or removal after the app closed [read].

**Two numbers** are two branches, both installed, each mounted at the same path in its own app. Both are published, and each repair built twice, while an app in our source needs the old one. The unused one is removed with other unused parts [inf].

## Tests on an image

A second test app, `com.rougeos.TestWeb`, shows one page. The sample app keeps no web view. These run in a job of their own, `web-engine.yml`, only when something of the engine, the delivery or the apps service changed (`os/tools/ci-plan`; `[web-engine]` or `[integrity:DL6]` asks for it). DL6 to DL8 and DL10 are built. The same file builds the repository for arm64 (artifact `web-repo-aarch64`) after the arm64 image, without tests: GitHub's arm64 runners have no `/dev/kvm`. DL6 to DL8 run there on an Apple Silicon Mac, with `os/tools/mac-vm test-delivery RUN_ID --web WEB_RUN_ID` ([mac-vm.md](mac-vm.md)). DL9 is no test of its own: DL8's machine writes down its sizes. In CI the Platform is a stand-in; libraries that the engine needs and the image lacks come beside it from freedesktop-sdk, as `flatpak-spawn` does.

| Test | Exists | Shows | Red when |
| --- | --- | --- | --- |
| DL6 | yes | the sample app's install brings no engine; the web app's brings it; publishing without the flag is refused | the sample app declares the extension; or the mark is taken out |
| DL7 | yes | the web app's page is drawn and reports its title; its process is shut in (`web-walls.py`, and the three checks of `kit/crates/web/tests/walls.rs`); a page that crashes leaves the app | `kit-run` sets no `KIT_WEB_ENGINE`; the launcher starts the engine with no helper, or with one that runs pages open |
| DL8 | yes | with the app open, a new engine is installed (by `flatpak update`; the service waits while the app is open, D540); the open app still has its old files and sees `.updated`; the next start has the new one; no app was rebuilt | the extension ships no `lib/web-engine/.ref` |
| DL9 | in DL8 | the disk of two accounts, and of one with an old engine open, written down; after the app closes and the next operation nothing waits to be removed | the old checkout is still there |
| DL10 | yes | a new engine is published and nothing asks for it: with the app open and somebody there the service's round puts it off (D540), with nobody there the service fetches it; the open app keeps its old files; the next start has the new one (T2378) | updates turned off |

The apps service's own test (`two_apps_share_an_engine`) holds what the service says and does when an engine is replaced: `update`, `restart`, the marks, and that the extension is vital. It fakes the open starts, so it says nothing of an open app's files: those are DL8's.

An app's translations are an extension of its own, which a start notes too. An update of them alone says `update`, and then `restart` of the open app. That is wanted: their folder has no lock file, so the update empties it under the app.

A VM has no graphics card, so DL7 proves the software path only [inf]. The tests' stand-in Platform also gets the image's Vulkan driver for the processor (lavapipe): without any driver an app with a web view was seen to draw and to show no window. The real Platform is tried with `--stock-platform`, outside CI.

## Cost in CI

The two archives are 340 MB (x86_64) and 436 MB (arm64) to fetch [tried], kept in the source cache, and each build's extension adds about 400 MB unpacked per processor.

## For the owner

Nothing to start step 2. Before the browser is public: whether an engine repair is installed while apps are open (safe with the lock, except for the trap above), and how hard the person is asked to restart. My recommendation: install it at once and say so quietly. That changes D540 for this one part.

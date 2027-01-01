# 17. The first-party apps

The apps we ship use the [app framework](13-app-framework.md). This list (D92) sets out what they need from the framework. The apps coordinator keeps the [working plan](apps-plan.md) and tracks the order of work in T118.

## Decided (D92 and later additions)

| App | What the owner asked for | Also decided elsewhere |
| --- | --- | --- |
| Files | "File explorer. Quick look. Preview, etc." | Nothing hidden (D90); a folder opens instantly (D91); `16-files-app.md`. [Files ships Quick Look and the native Open and Save dialogs](../decisions/D508-files-quick-look-and-dialogs.md) (T650, T659). Preview is a separate app (D168, T103). |
| Preview | The built-in viewer for images and PDFs (D168, T103). | [Viewing first](../decisions/D510-preview-starts-with-viewing.md), with zoom, fit and PDF page navigation. Declare Preview as a [read-only viewer](../decisions/D239-a-file-given-to-an-app.md) for documents opened from Files and through Open. Share rendering with Quick Look. Offer it as the default for supported formats, respecting the person’s choice. Editing is deferred. |
| Onboarding | Guide the user through setup. After a restart, resume from saved answers and unfinished input ([D501](../decisions/D501-restoring-work-in-apps.md)). | [First setup](#first-setup) hands off to personal choices at first sign-in (D528). |
| Settings | “An accounts section makes it possible to add accounts that populate multiple apps (Apple ID will be one, Google will be another).” Settings also includes a comprehensive battery and power panel (T498, T607) and [storage management](#storage-in-settings) (T802). | The backup service is integrated in Settings, as simple as Time Machine (D100, `20-backup.md`). |
| [Cosmos](#cosmos) | "Based on the Chromium webview. With a choice of Arc style layout of Chrome style layout." | Browser built on the framework’s web view for this OS, macOS and Windows (D69, D544). |
| Apple ecosystem support | A separate download alongside Cosmos (D544). | Product name and supported platforms remain open. |
| Mail and Calendar | "With an adapter model so that we can then support many providers, including IMAP/JMAP, iCloud, Gmail, etc." | |
| Messages | "With an adapter model so that we can have multiple backends (WhatsApp, iMessage, etc)." | One-time codes from the messaging app are offered for autofill (D148). |
| Photos | "Support for multiple libraries. Each library can have a different adapter for sync. Non destructive edits." | |
| Notes | "Same: ability to have multiple libraries with different adapters." | |
| Word processor | Create and edit formatted documents. | [D537](../decisions/D537-productivity-suite.md). DOCX is a candidate (Q536). |
| Spreadsheet editor | Create and edit workbooks. | [D537](../decisions/D537-productivity-suite.md). XLSX is a candidate (Q536). |
| Presentation app | Create, edit and present slide decks. | [D537](../decisions/D537-productivity-suite.md). PPTX is a candidate (Q536). |
| [Video player](#video-player) | "Video player for local files. Inspired by INAA." | Media and DRM in the browser are a separate matter (D145). |
| Passwords manager | "Simple passwords manager. With agent transparent access." | Our own password manager and an autofill API (D148). |
| Task Manager (working title) | A task manager, added by the owner on 2026-12-22 (T464). | [Ship with the desktop](../decisions/D523-task-manager-delivery.md) and read CPU and memory use for this account’s running apps directly. [Quit and Force Quit](#task-manager) apply to a group or a single launch. Broader visibility remains open (Q503). The existing Tasks app is the project board. |
| [Terminal](#terminal-and-development-environments) | Only development images may offer a system terminal. In the product, Terminal opens into development sandboxes. | Planned with the developer experience ([D502](../decisions/D502-terminal-and-development-images.md)). It is built on Ghostty's text engine ([D483](../decisions/D483-the-terminal-is-built-on-ghosttys-engine.md)); built-in multiplexing like Rex is a candidate (Q150). A shortcut to a new terminal is under consideration with Kit (T507, T742). |
| [Bootable USB tool](#bootable-usb) | An app built with Kit to prepare a bootable USB drive for someone trying the system. | [D511](../decisions/D511-bootable-usb-app.md), T745. This can follow launch. OS supplies the image. |
| Agent manager | Reuse the reference app’s usage reporting. Plan for automatic switching between subscriptions as a limit approaches, selected system actions through MCP and background tasks. Let people use a downloaded model through the system’s shared copy. A local request never switches to an online service by itself. | [D512](../decisions/D512-agent-manager-scope.md), T746–T748. Local models are a goal under [D572](../decisions/D572-models-that-run-on-the-computer.md) (T2836). Model imports, provider support, permissions and the scope of automatic switching are open. |
| Screen capture | Capture a window with its shadow (D161, T065). | Review scrolling capture, extracting text from a region and redaction when work begins. The exact feature set remains open (Q158). |
| [Software](../decisions/D552-software-name.md) | Added by the owner on 2026-12-18: "Other app to add to the list: app store." | Apps are Flatpaks (D21) and the catalog includes all of Flathub (D124); the app model (`03-app-model.md`), its permissions and updates are the OS coordinator's, and the store is the app that shows them. |

Across the apps:

- **Adapters.** The apps that hold data from outside services reach them through adapters, so that providers and backends can be added.
- **Reactive data (D41, D209).** Most apps read saved state through live SQLite queries in controller hooks. Apps outside JavaScript need comparable schema and migration tooling. [Spec 10](10-reactive-data.md) separates current support from proposals.
- **Resume the user's work ([D501](../decisions/D501-restoring-work-in-apps.md)).** Design each app for reopening with the same windows, layout and unfinished work. Derive progress from facts already saved. [Spec 10](10-reactive-data.md#reopening-with-work-intact) gives examples and checks.
- **Sidebar scrolling.** In every app, sidebar contents fade at the top and bottom edges of the scrolling area (owner, 2026-12-22, T298). Kit's shared `Sidebar` is responsible for the effect. Files uses it for Favorites.
- **One architecture, ideally.** "Ideally we re-use a single arch for a lot of these apps": libraries, adapters and sync designed once (Q209).
- **Accounts once, in Settings.** An account added in Settings populates the apps that can use it.
- **Our own services.** "We will offer our own services for email/calendar/files/notes sync, with a self-hosted server option" (with D149, D150).
- **Other platforms.** "Some of these we'll release for other platforms too. Including the browser and Mail/Calendar clients."
- **The list adds to what was said before** (owner: "in addition to others I've mentioned before, like the backup service integrated in settings"): Quick Look and Preview (D168), dictation (D146), the emoji picker (D147), screenshots and screen capture (D161), the agent manager, and the Tasks app that exists today.

## Cosmos

**Decided: two layouts ([D581](../decisions/D581-two-layouts-for-cosmos.md), T2058).** Cosmos should work for people coming from either Arc or Chrome.

- **Tabs on top** have an address bar.
- **Tabs on the left** have a command palette. The address stands in the sidebar as a pill, and the page has the full height of the window. A swipe across the sidebar switches profiles, with another way for people who cannot swipe.
- The choice is made at first setup and later in settings. The browser’s window has no switch for it.
- The tabs are the component library’s standard tab control. Easels are left out.

Which layout a new person starts with is open.

**Speed bar (owner, 2026-12-28): Ardia.** The browser speed and responsiveness target for Cosmos is **Ardia** (Rust GPU-accelerated UI on GPUI over a stripped-down Chromium engine): fast cold startup, native frame-rate sidebar/tab switching and command palette, low memory overhead, and smooth responsiveness even with hundreds of tabs open. Benchmark Cosmos's UI interactions, startup, tab switching, and memory against Ardia once the real web view integration (`T503`, `T2054`) is up.

**In design.** Try both layouts with the same example pages. The owner named Ardia as the reference for how the whole should work (2027-01-01). Follow a link, change the tab layout and go Back. Switch profiles and check that returning restores the page and its history. Over the tab list, scrolling vertically should stay in that list. A horizontal profile swipe must leave the page history alone (Kit T2061).

**Decided: pinned tabs and bookmarks ([D582](../decisions/D582-pinned-tabs-and-bookmarks-in-cosmos.md), T2064).** Pinned tabs are the small cards at the top of the sidebar. Bookmarks are the full tree with its folders. By default:

- With tabs on the left, a pinned tab and a bookmark are each one lasting item: the saved page and its open tab in one. Choosing it resumes the page the person went on to. Closing it leaves the item, which opens its saved page the next time.
- With tabs on top, a pinned tab works the same way, and a bookmark is ordinary: it opens its saved page.

**Open (Q543).** The [Arc and Chrome study](cosmos-comparison.md) holds the other workflows to choose from (T2059). Whether a profile needs more than one set of tabs, how to handle inactive tabs, the default layout, and whether the behavior of pinned tabs and bookmarks is a setting are open.

**Engine work (T503).** The design uses sample pages. A real tab needs its own page, with the same history in both layouts and a clear distinction between the current site and the address being typed. Verify the first real navigation and Back on each platform with Kit. [D255](../decisions/D255-web-pages-inside-apps.md) covers sign-in, filling passwords, web links and browser permissions.

**Opening a link from another app (T2055).** A sandboxed app can open an HTTP or HTTPS link in the person’s chosen browser through [OpenURI](../kit/docs/changes/2026-12-29-T2055.md). The most recent press must have been in that app less than ten seconds ago. It counts for one link. If the request is refused, leave the address visible so the person can copy it. This request cannot open a file, a folder or a mail address.

**Typing during a redirect (T2240).** In a trial with a simulated page, Personal and Studio both had *Last light* open in tab 2. Replacing the editor whenever the address changed erased unfinished edits in all eight redirect cases. Sharing one editor across profiles let Studio submit Personal’s draft in all four layouts. Giving each profile and tab its own edit kept the draft through a redirect and a cancelled swipe. Escape then showed the latest page. Switching profiles left the new field clear of the old draft.

The trial also replayed old Submit commands after cancellation or a switch away and back. In a blank tab an old command could open a page and undo a visit in the other profile. Checking the current edit blocked these commands while accepting all four submissions held through title changes.

The [Kit proposal](../kit/docs/proposals/web-view-component.md) distinguishes a requested address from the page on screen. An idle field can show a pending address the person entered, or one loading in a blank tab. For a link followed by the page, it keeps the address on screen until the next page arrives. Kit’s first component reports a single address. The trial supplied the distinction separately. Whether to restore unfinished typing when returning to a tab remains open.

**When palette results move (T2243).** A person chose *Last light* in tab 2. Before the command ran, tab 1 at the same address acquired the same title and became the first match. Enter on the original row switched to tab 1. In another example, a visit added *Return to Favorite Home* above *Open Favorite*. The same row now requested a visit to the saved home page.

In 16 generated cases across both tab layouts, using the row number ran a different command ten times. Replaying the original action restored six closed tabs and undid two later visits. Looking up the intended tab or Favorite again in the current results ran all 12 still-valid commands. In the other four cases the old command had no effect. The reader could search again and open *Reading the fog*. This trial supplied background titles and delayed actions directly. Which row to highlight as results change remains open. Check native key and pointer delivery with Kit.

**What Reload opens (T2054, T2147).** In the Linux x86_64 engine trial, a reader followed a link from an article. While the new site had yet to answer, Reload opened the article again. Once the new page’s title appeared, Stop followed by Reload requested that new page. Show the address the engine reports. Keep the initial address fixed when switching layouts. Feeding each reported address back to the view as its starting address caused an extra visit on every link and Back in the trial with a simulated host.

**Desktop coverage (T2271, T2273, T2276).** Both Linux targets passed the article and Back check through the public React component. On Apple silicon, Kit’s web demo opened a local page, followed a link and went Back with the engine in its own process (T2054, run 52210496364). Windows needs a native host and a pinned engine distribution. The installed browser remains unverified on every target.

**First Cosmos window (T503).** On Linux arm64, Linux x86_64 and Apple silicon Macs, the development window at `d1e2f6fec4` opened *The outer islands* and followed the link to *A winter crossing* in Kit’s separate Chromium process. Back restored the first article, its title and its address. The reader could go Forward, then Back again. Each local article received one request. On Linux, Reload requested the first one again.

**Stopping a visit (T503, T2685).** On both Linux processors, Cosmos at `3f2f6d1960` passed the same navigation checks using Kit’s page object from `f0349dfd5c`. When the reader typed a new address and the server took time to answer, the field kept the new address while the article stayed on screen. Stop restored the article’s address and left Forward available. With the original view, the field reverted to the article’s address as soon as the reader pressed Return.

**Moving a live tab and switching profiles (T503, T2685, T2686).** In the development window at `b39f4f0ce2`, moving the tabs from the top to the left and back kept the current page and its history without another request. Personal and Studio visited the same local site. Each profile sent back its own preference cookie. Back in Studio returned to its starting blank page and went no further. Personal still had the second article in its Forward history.

In those runs, selecting and copying the heading *The outer islands* put that text in a separate app when the reader pasted it (T2342). Both Linux arm64 (52689631966) and x86_64 (52689643358) passed. The four layouts in the owner’s preview (T2058) still use sample pages. The installed trial (T2731) uses local articles while Kit checks page isolation in the embedded engine (T2732).

**Back in a live page (T2253, T2273).** On both Linux targets, a single Kit WebView opened *The outer islands* in the separate browser engine with no history in either direction. Following a link to *A winter crossing* made Back available. Back restored the original title and address. Only Forward was available then. Each run requested each article once.

**Changing layouts (T2254).** On Linux arm64 the same component moved and resized six times to make room for the four arrangements. The link worked after the first move. Back, Forward and Back still worked after further moves. The view kept its starting address throughout and requested each article once.

**Two visits to the same article (T2257).** On Linux arm64 the left view followed a link to *A winter crossing*. The right view had opened that article directly. Both showed the same title and address, but only the left could go back. Its Back and Forward actions left the right view unchanged. Closing the right view left the first one able to go back and follow the link again.

**A draft when switching tabs (T2263).** In a second Linux arm64 trial, the reader typed *west* into the article on the left and *east* into the one on the right. Removing the left WebView and creating it again at the same address made another request. The new document opened with an empty field and no Back history. The right document kept its draft throughout.

Use this pair to check switching away and returning to a live tab. If a Favorite resumes that tab, the draft and Back history should survive there too. Opening the saved address after closing the tab is a separate action. The trial used temporary local pages in the real Kit engine. It did not test profile storage or recovery after quitting.

**Two profiles at the same site (trials T2084, T2094).** Personal opens a link in another tab. The person switches to Studio before it arrives. In the model, the new tab belongs to Personal. Its visits stay there even after the original tab closes. Closing and reopening a tab with the same title and address gives it a new identity so earlier replies cannot change it.

**Reopening the app (T2226, D501).** In a trial with generated histories, Personal and Studio reopened the same article in tab 3. Each profile had its own previous page. Studio also had a Forward entry. Even within Personal, the same number and address could later refer to an unrelated tab. A distinct identity for each opening kept the Favorite attached to the original tab until Close. The saved front page survived Close.

When the writer exited before committing its SQLite transaction, all 12 cases reopened with the previous tabs, selections and Favorites intact. Storage and retention policy remain open.

**Proposed restore (Kit T2228).** [Kit’s proposal, section 2.5](../kit/docs/proposals/web-view-component.md#25-a-page-that-is-kept-and-opened-again-t2228-d501) would save the committed visit, its place in history and the original profile’s identity. A pending navigation stays out of the record. Showing the restored tab loads the visit once. Cosmos would skip adding a duplicate history entry and discard any save that arrives after Close.

The current engine can reopen an address but cannot restore Back and Forward after a restart. If the history is unavailable, explain the loss and open only the saved address in the original profile. If that profile is missing or was recreated under the same name, explain why the tab cannot reopen and load nothing. A live tab kept across a layout or profile switch still needs its original page.

**Check the order of saves.** Visit *The outer islands*, follow the link to *A winter crossing* and go Back. Let the save for *A winter crossing* finish last. Reopening should show *The outer islands* with *A winter crossing* in Forward. Repeat with two scroll positions in one visit and again after a restart.

Back returns to an earlier history entry. To tell which save is newer, the proposal gives each tab a counter. Increment it before requesting a save. When the record arrives, store it only if the tab still exists and the request’s count exceeds the last saved count. Resume counting from the saved value after restart. Closing a tab and opening the same address again starts a new tab with its own identity.

**A question during a swipe (walkthrough T2183).** Personal and Studio both have *Last light* open at the same address in tab 2. Personal asks to use the camera. Cancelling a swipe leaves Personal selected and answers nothing. After switching to Studio and back, show the oldest question still pending on Personal’s page.

[Kit’s proposal, section 2.4](../kit/docs/proposals/web-view-component.md#24-a-question-and-how-it-ends-t2184) gives each request a new number. Use it as the prompt’s key so a press cannot answer an identical replacement. A new document at the same address ends the old questions. Stopping a navigation before it commits leaves the current document in place. Check whether the site withdrew the request, and only remember an answer if the engine accepted it.

Today the engine refuses site questions. Camera and microphone withdrawal and a press held through a replacement still need live checks. How to signal a waiting question in another profile and which answers to remember remain open.

[D255](../decisions/D255-web-pages-inside-apps.md) calls for camera and microphone support in the first Cosmos release. Its Flatpak must declare both under [D450](../decisions/D450-a-package-names-the-microphone-in-a-section-of-ours.md). The system’s answer applies to Cosmos. A site still needs permission in the profile and tab that asked. Check that withdrawing access in Settings stops capture while playback continues (T503).

**Microphone trial (T503, T2299).** The image 24 system check heard a test tone on the same recording after approval. A first launch clears answers given before the app has opened. For the Cosmos check, start with no saved microphone answer and call from a site allowed by the current profile. Check for silence until the person approves the system question. The same recording should then pick up speech without restarting the call.

After a refusal, silence can also mean the system denied access. When the person turns the microphone back on in Settings, check whether the page must ask again or the browser needs to look for devices again.

The following reasons are proposed for translation with the app.

```ini
[X-Sandbox-Permissions]
microphone=To let you speak on calls and record voice messages on sites you allow
camera=To let you join video calls and take photos on sites you allow
```

**A tab that closes itself (T2097).** A site can open a page that starts a download, opens another tab and closes before the browser can show it. In [Kit’s proposal](../kit/docs/proposals/web-view-component.md#23-one-tab-of-a-browser), the controller can see that the page has closed when it accepts the offer. Keep the page offscreen and retain its handlers until the final close notification. The download and the surviving tab both belong to the profile that opened the page.

For the engine check, deliver the page’s visit, download and new tab in that order, then repeat with the new tab before the download. Start delivery after the accepting handler returns. The surviving tab receives its own visit after its own handler returns, possibly after the first page’s close notification. Both orders worked in the model. Actual delivery, download lifetime and account isolation still need the live engine (T2054, T503).

**Video in Cosmos ([D442](../decisions/D442-apps-decode-video-in-hardware.md)).** Cosmos should use hardware decoding on supported devices. Check the decoder used during playback of a known clip in the signed browser with default settings. Record the codec, engine build and hardware. The window prototype uses sample pages and cannot verify playback.

## Standalone apps

[Publish Cosmos and Apple ecosystem support separately](../decisions/D544-standalone-apps.md). Each will have its own [download page](39-website.md#6-standalone-app-sub-sites-decided-2026-12-26) in the same family as the main site (T1663). Kit is researching the shared web view (T1656). Separate engine updates on Linux remain a proposal (T1662).

## Productivity suite

**Decided in [D537](../decisions/D537-productivity-suite.md) (T1635).** Plan three first-party editors covering the roles of Pages, Numbers and Keynote in iWork. The names, release order and feature scope are open.

**Open in [Q536](open-questions.md) (T1636).** The owner suggested DOCX for documents, XLSX for workbooks and PPTX for presentations. Compare using each format directly with importing and exporting it. A file that looks right on opening can still lose content when saved.

Try a small edit, save, then reopen the result in both the new editor and the originating application. Check whether pagination and tables survive in a document, formulas across sheets still calculate, and slide layouts and speaker notes remain intact. Include an edit away from an unsupported feature to see whether it survives untouched.

## Video player

**Decided (D92, T504).** Start with local files. Opening, playing and seeking a local video should work without a server or account.

**Hardware decoding ([D442](../decisions/D442-apps-decode-video-in-hardware.md)).** Apps allowed to use the graphics card may also use the video decoder. The goal is hardware playback by default wherever the computer supports the format. Verify the active decoder in the installed player while checking sound, pause and seeking. Record any software fallback separately. OS is checking support across devices and runtimes in T2071.

**System decoder ([D479](../decisions/D479-video-formats-chip-first-then-the-systems-decoders.md)).** The system will decode H.264 and H.265 when the video chip cannot, and AAC sound on every computer. The first test image with this service will grant access only to `com.rougeos.Videos` (T2628).

Once Kit supports `kit.decodesVideo` (T2642), the player will set it to `true` alongside `kit.playsSound`. This adds only `xdg-run/rouge-media/decode:ro` to the Flatpak filesystem permissions. The image must also grant the player access to that socket.

**Proposed by the owner on 26 December 2026 (T1685).** Connect to a Plex or Jellyfin server, choose a library and browse its contents in the video player. For example, someone could open a movie’s details or pick a season and find an episode. Show when the server is unavailable so a connection problem never looks like an empty library.

For the library trial, test a known server address separately from automatic discovery. Under [D454](../decisions/D454-each-persons-apps-share-a-network-of-their-own.md), `localhost` reaches the same person’s networked apps and containers. Image 22 does not forward discovery traffic. Check discovery again with the relay in T2333.

Where to connect an account (Q208), what the two integrations can share (Q209), playback from the server and syncing watch progress remain open.

## Bootable USB

**Decided ([D511](../decisions/D511-bootable-usb-app.md), [D562](../decisions/D562-usb-writer-hosts.md)).** The first version of the Kit app will run on Windows, Linux and macOS. All three prepare a USB drive for a PC. The app can follow launch. The [installer](../decisions/D428-the-first-installer.md) chooses the graphics support when that PC starts.

**Proposed by Apps and OS (T745, T1759, T2182).** Choose the image for the destination PC. Check the detached Ed25519 signature over the original manifest bytes before parsing. Verify both the download and the unpacked image against their signed lengths and hashes before erasing anything.

Show the entire removable drive and all volumes that will be lost. Exclude ambiguous or busy devices and storage backing the running system or the source image. Require a matching logical sector size and capacity for both the image and the stated minimum. Confirm the same drive is held unmounted before writing.

Clear both ends of the physical drive. Write and verify the middle of the image before writing its last MiB and then its first. Flush each stage. Keep the backup partition table at the image boundary even on a larger drive. Read back exactly the image length in order outside the host cache and compare its hash. Report ejection separately.

A partially written drive started in one virtual firmware trial. If verification did not finish, ask the person to choose the drive again and rewrite it from the beginning. A successful comparison only establishes what the drive returned at that time.

**Open.** The destructive action needs design review. The signing key, download address, release sizes and checks with physical drives remain open. Verify the Windows build of Kit and the macOS readback path before claiming support.

## First setup

The first person sees one continuous flow ([D528](../decisions/D528-first-setup-handoff.md), T864).

1. Welcome shares the lock screen’s top bar and accessibility controls. Offer detected language and keyboard choices where available. Show nearby Wi-Fi networks immediately, with an equally visible way to continue offline.
2. Offer a time zone suggestion when available. Let the person search a list of cities and override the choice offline as well.
3. Suggest a computer name. Let the person edit it here or later in Settings. Create the first administrator account. Show a recovery key once for a local account. Only the system handles passwords and recovery keys.
4. At first sign-in, [finish with appearance](../decisions/D551-first-setup-appearance.md) (D551). Later users start here too. Use the computer’s language and keyboard unless the account already has a preference. Offer theme, wallpaper and accent. As Personal setup opens, fade into the wallpaper with the blur used when switching profiles on the lock screen (owner, T497, December 31). Show each new wallpaper choice immediately, then use the lock screen’s transition into the desktop.

After the time zone, show [location services](#vpn-and-location-in-settings), sharing usage data and sending error reports on one page (owner approved T497 iteration 11 on December 31). [All three switches start on](../decisions/D576-first-setup-privacy.md) and can be turned off independently. Explain what the computer sends and who receives it before the person continues. A person can turn location services off and enter a place manually ([D467](../decisions/D467-finding-where-the-computer-is.md), T2056).

**Open.** Whether later accounts see Privacy before appearance is open (T2945). What reports contain, who receives them and how to protect personal data remain open ([Q129](open-questions.md), [D138](../decisions/D138-telemetry-and-error-reporting.md)).

Ask about mail and calendar when first used. Offer a choice of app when a file needs one. Backup belongs later. Matching the accent to the wallpaper by default and offering a reminder about backup after a few days are proposals.

On restart, the system resumes unfinished computer setup from confirmed answers and the actual account state. If the administrator already exists, setup must not create another one. After sign-in Onboarding resumes at the [first applicable unanswered question](10-reactive-data.md#onboarding-without-a-step-counter) for that account, restoring unfinished choices and respecting explicit skips. Personal setup never replays the recovery key.

The computer keeps the language, the keyboard and the time zone chosen here ([D421](../decisions/D421-the-computer-keeps-its-language-keyboard-and-time-zone.md)). A person's own language and keyboard win once they are chosen on the sign-in screen; the time zone is the computer's.

## Image size in Preview

At Actual Size (100%), [one image pixel occupies one screen point](../decisions/D522-preview-image-scale.md). On a 2× display, an 864 × 540 image therefore occupies 864 × 540 points. The display scale affects the pixels needed to draw the image. It does not halve the layout.

Size a new image window around the picture where it fits. Center a small picture without stretching it at the window minimum. Fit an oversized picture in proportion within the available space. Keep the zoom command available independently of the initial fit.

Animate zooming in and out with the toolbar and keyboard. A two-finger pinch zooms around the point under the gesture. Keep the image in view throughout a fast zoom out. Pinch continuously through 100%. The owner withdrew the stop at actual size on December 28 and approved the continuous motion on December 30 (T643). With an image enlarged, two fingers can pan in both directions at once. Kit supplies these shared interactions (T1118). Preview uses them for the document and keeps its own commands and page navigation (T643, T1120).

[Open another document in its own window](../decisions/D542-preview-document-windows.md) (T685). For a new PDF, fit the first page proportionally within a 728-point square, allowing for the window controls and available work area. The owner approved both orientations in T643. A restored window uses its saved placement where it fits (D501).

The first PDF page fills the content area without an extra margin. Scroll through the pages, keeping Page Up and Page Down available. Remove the page arrows from the toolbar. Offer an optional sidebar using the same page thumbnails as Peek (owner, T643, 2026-12-30).

## Terminal and development environments

Open directly in a terminal. Start in the first session on a fresh open or restore the previous session and its workspace. Each development environment is a host in the dropdown, with its sessions listed underneath. A session starts with one tab and can have more. Each tab can be split into panes (owner, T507, December 30, 2026).

Use Kit’s shared tabs and animate the addition of a new tab (T2814). The dropdown shows the environment above the session name and has the same height as a tab. Mark the current session with a check and omit tab counts from the menu (owner, T507, December 31, 2026). Each terminal uses the standard content panel and text colors for the window’s appearance. Leave the window material visible between panes (T2815, owner clarification in T507 on 2026-12-30).

In Terminal, Control-C copies selected text. With no selection, send Control-C to the foreground program so the person can interrupt it. Control-V pastes. These keys work even when Control is the desktop shortcut key (owner, T1796, 28 December 2026). A program may copy text. A request from the program to read the clipboard gets an immediate empty reply ([D435](../decisions/D435-an-environments-programs-never-read-the-clipboard.md)).

Warn before pasting only when the text contains a line break and the program has not requested bracketed paste (owner, T507, December 31, 2026). A single command ending in a line break counts. Show the number of lines and make Cancel the default. Only Paste sends the waiting text. Drop the request if its pane or connection goes away.

When Terminal reconnects, check which sessions are still running before attaching. A dropped connection alone says nothing about the program. The proposed service reports which sessions ended because the network restarted, the person stopped the environment or the engine failed. Terminal and Settings can explain that outcome until sign-out (T507, T826).

In Settings, Developer Mode belongs to the current administrator. Establish the signed-in account before showing Settings (owner, T2868, December 31). Put the switch in Account. Before enabling it, warn administrators to proceed only if they understand the commands they run (owner, T2868, December 31).

Organize development settings by environment (owner, T2726, December 31). Enabling Developer Mode creates Development with Projects. Keep the Add row at the top of the list. Use Add Environment for the dialog title and Add to confirm. Use regular controls for the name, base image, folders and buttons. Start the list with Projects. Let the person add or remove folders during creation and later in the environment’s settings. Use a full-width field in Rename. Use the same folder icons as Files and show the path beside the name. Show only the name and switch for each installed app that requests permission to run host commands. Use the system’s list of eligible apps (T2937).

In the list, show counts of folders and linked apps. Give each environment its own randomly chosen, editable color on the terminal icon (owner, T2726, December 31). Show the same color in Terminal. How it appears on an app linked to several environments is open.

When folders change, explain that a running environment keeps its old folders until it restarts. An open linked app gets the new folders when it reopens.

Under [D457](../decisions/D457-a-linked-app-opens-in-its-environment.md), the app’s own icon opens the environment linked first. Explain that a linked app can also read and type in that environment’s terminals.

Image 22 answers requests for host commands but refuses `HostCommand` (T2355). Test the link flow once the service supports it (T2356).

In the proposed link dialog (T826, T2357), tell the person to retry the command that prompted the link. Reopening the app gives it the linked folders and container engine. If the app was already running when the person turned on developer mode, it needs to reopen before retrying the command too.

When removing a link in Settings, explain what stops immediately and what stays available. Under the proposal, commands and the engine connection stop immediately. The running app can still access the linked folders, including files already open in them, until it closes. Leave closing the app, reopening it and retrying commands to the person.

## Task Manager

[Expand an app to see its running copies](../decisions/D541-task-manager-quit-scope.md) (T1148). Show the process count for a group alongside the app name, with total CPU and memory use for the signed-in account. Quit and Force Quit on the app row affect the displayed group. On an individual row they affect only that copy.

Clicking the app row selects it. Clicking its chevron expands or collapses the group. Indent each child under its parent and keep resource values aligned (T506, T1661).

Keep the toolbar labels **Quit** and **Force Quit…** for every selection. The warning names the app. For a group it includes the process count, and for a child row it includes the start time. Its confirmation button always says **Force Quit** (T506).

Keep the resource readings read-only (D523). The desktop checks the original launch identifiers again before acting (T1151). A launch that has ended cannot be replaced by one that started later, even under the same name. Quit lets the app handle unsaved work. Warn before Force Quit (T662).

**Planned launch details (Kit T1151).** Installing an update can change the name of a copy that is still running in today’s reader (T2233). Kit plans to give each copy the name the desktop observed at launch. When the desktop missed the launch, only the identifier is available. For a store app, Kit also plans to identify which installation started the copy and whether it is still current. The resource total remains on the group.

## Notes

**Libraries (T496, owner, 30 December 2026).** The first interface shows a single local library. The database must distinguish multiple libraries so each note belongs to the right one. The shared adapter design remains open in Q209.

**Reopening a note (T496, T791, T2919).** Save the selection and the first visible line for each library and note. Apply them when the editor opens. Two windows can be at different places. The last reported position is the one used next time. Moving through a note leaves its text and revision unchanged. A missing or unreadable position opens the note at the start. A failed position write leaves an unsaved edit available for Retry.

The optional `places` table keeps the library at version 3. The earlier app can read and edit the same notes. Removing a note removes its saved position. This compatible addition leaves the previous backup in place ([D282](../decisions/D282-an-app-keeps-its-last-database-before-a-change.md)). The trial at `6788653b96` kept both documents through edits in each version on arm64 and x86_64.

[Defer a second recovery file](../decisions/D543-notes-defer-recovery-file.md) (T977). If the SQLite write fails, keep the unsaved text available for retry and warn before an ordinary close. A forced exit can still lose those edits.

**Opening old notes in the single editor (T496, T791, T2241).** A line beginning with `- [x]` can be literal text in an older note or a checked task in an editor document. Two examples had identical title and body bytes. The trial knew each format in advance. It used `plainDocument` once for known plain text and kept the editor’s value intact on later saves. It left three titles with line breaks untouched.

Checking a box leaves the words returned by `readDocument` unchanged. Comparing the full stored value on Retry preserved the other edit even when a simulated replacement reused the revision. Rebuilding from the words alone lost list or task formatting in four examples and a final blank line in another. The list preview needs the readable text. How to identify each format during conversion and handle older multiline titles remains open.

<a id="browsing-the-store"></a>

## Browsing Software

[Software](../decisions/D552-software-name.md) appears under the icon and in the window (T1667). The app ID is `com.rougeos.Store`, matching its [icon](../kit/design/app-icons/com.rougeos.Store.svg) and the name proposed in T1903. Keep the package identifier `@rouge-apps/app-store`. The T2004 trial uses a separate test ID.

On a metered connection, offer Load Anyway separately for each catalog (T508). Loading one leaves the others paused. Keep a matching saved catalog available offline.

T889 follows the source and app ID from the catalog to the app page. The same ID can appear in two sources. The system service supplies the catalog location and the details of a specific build.

**Linking a development environment ([D432](../decisions/D432-a-person-links-an-app-and-a-server-in-each-environment.md), T851).** With developer mode on, offer a link after installing an app in the Development category or one that requests host commands. In the proposed flow (T826, T2357), Software passes the app ID, successful install job and resulting installation to the service. The desktop offers the link once per job and the service checks the installation again when the person answers. If the offer fails or the person declines, the app stays installed.

**Choosing a source ([D459](../decisions/D459-three-sources-of-apps-in-one-order.md), T1600).** New consumer machines will prefer `rouge`, then `flatport`, then `flathub` for a new install. Show the source on the app page and let the person choose another available copy before pressing Install.

For example, when Flatport and Flathub both offer LibreOffice, the app page defaults to Flatport. Someone who already installed LibreOffice from Flathub keeps getting updates from Flathub.

The image sets the order once. When T1600 delivers that order in `List.sources`, check the sources in that order for the app ID and architecture. Skip disabled sources. Choose the first offer only once every earlier enabled source is known to lack the app. The current alphabetical list of third-party sources and the order of search results cannot decide this.

If Flatport is off, Flathub can be the default for LibreOffice. If Flatport is on but its source mark or catalog is missing, leave the default unset. Explain that Flatport is temporarily unavailable and let the person choose Flathub explicitly. This also covers a first sign-in before the catalog arrives.

Keep an explicit choice through a catalog refresh. Pass the chosen source to both `Look` and `Install`. If that offer disappears, require a new choice before installing from another source.

**Before installation (T508, T2441).** Software can call [`Look`](../os/docs/apps-service.md#software-in-its-sandbox) for the selected offer. Use that build’s `asks` in order. For example, if the app will ask about files on first launch, show that question beside the matching folder requests in `permissions.refused`. Keep unrelated refusals visible. Installation grants no extra access by itself.

An empty `asks` list rules out permission questions. The system may still ask about the publisher. If the list is missing or unreadable, retain the permission report and leave the first-launch questions unknown.

**Folder requests under review (T2891, T2882).** When `asks` includes `files`, use the same folder names and read or write descriptions as the first-launch dialog. With that request, an omitted `folders` list means all folders. Software sees the request. The service withholds the person’s answers from Software. Show those choices in [Settings](#app-permissions-in-settings).

**Cached catalogs (T851).** Display a saved listing, its details and its icon only while `List` reports an enabled source and the matching catalog. Match both the catalog’s own mark and its supplier’s mark. Replacing the signing keys can leave the source mark unchanged while removing the catalog. When `List` reports `never-fetched`, hide the saved entries until a matching catalog is available again.

**Open for managed machines (T2338).** An organization might allow only `rouge`, or both `rouge` and `flatport`.

**Flatport catalog trial (T851).** Read validation details from the system’s Flatport catalog only. Match the source, catalog and Flatpak bundle before displaying them. Keep the rating separate from [publisher confirmation](../decisions/D443-what-the-first-dialog-asks.md) and the app’s permission requests.

Under T1600, the system confirms Flatport apps without supplying a publisher address. Leave the address out. An author listed in the catalog cannot supply that confirmation.

The trial uses seven `FlatPort::` keys in the signed AppStream catalog’s `<custom>` section. Software localizes the explanations offline.

| Keys after `FlatPort::` | Meaning |
| --- | --- |
| `tier` | `gold`, `silver`, `compatible` or `pending`. Omit the rating while testing is pending or evidence is missing. |
| `wayland`, `sandbox` | Display support (`native` or `xwayland-required`) and sandbox classification (`strict` or `disclosed`). |
| `disclosures` | Comma-separated codes for exceptions. Omit when empty. |
| `tested-version`, `tested-arch`, `tested-date` | Last release tested on hardware, architectures and test date (`YYYY-MM-DD`). List multiple architectures together only if the release and date apply to all of them. |

For example, if only x86_64 was tested, an arm64 listing can describe that earlier test without claiming arm64 passed. Even a matching version and architecture cannot identify a particular rebuild. Check the published fields and the installed display on both architectures.

**Read-only sandbox trial (T516, T851).** The service will supply catalog text and icon bytes. Software will read the text from its own cache and decode images through Kit’s picture helper inside the sandbox. Use the exact cached PNG name and the source and catalog marks for a listing. For an installed build, accept SVG as well as PNG. The sandboxed launch and data exchange still need verification.

- Request one size per batch. Try up to 24 catalog icons or 16 installed icons within the request byte limit. Prioritize a single 128 px image for the open page over the 64 px list images. Try the other declared size if needed.
- A missing icon leaves its row usable and needs no further inventory read. The service reports a catalog change once at the end of the batch. Discard stale images and refresh once. Check a replacement during a reply, a missing picture and an installed app with only an SVG.

In the offline trial on 2026-12-23, searching for “pictures PDF” found Preview by its packaged description among 5,407 listings. The trial included Preview’s package declaration before Flatpak had added its bundle. Finding the published build in a real catalog still needs verification. Browsing needed no calls for individual apps. After a refresh, reopening the catalog caught a replacement at the same path within the same second. A late reply for the old selection could no longer replace the new page.

Across 12 starts, results from both sources took a median 862 ms. The temporary reader accounted for most of the delay. Preparing search text once reduced the median query from 3.02 ms to 0.94 ms. All 612 comparisons returned the same entries in the same order. These timings cover generated listings mixed with package samples on a shared machine. They exclude rendering and network access. The production reader and catalog still need measurement.

When one source offers more than one branch of the same app, use the listings for this computer’s architecture. Pick the source’s default branch if available, then `stable`, then the first by name. Keep one entry per source and ID. On the app page, use the branch and commit reported by the service (T807, T817). Check the catalog again after a reported change, even if the path and time appear unchanged.

Within that source, take a build’s description and artwork only from an entry whose Flatpak bundle matches `app/ID/ARCH/BRANCH` exactly (T508, T807). A component ID can name a desktop file and says nothing about the build. If no bundle matches, leave those details unavailable.

T979 tried this with Software controllers and two generated sources. A search returned 5,404 results with one inventory call. The selected offer could change branches while the installed copy kept its own access report. Replacing the catalog twice at the same path and service timestamp discarded the older read. An automatic reread requested the inventory and installed access only. Looking up the offer again required an explicit action. The trial used local artwork names and a simulated service.

[Keep the search index in Software’s SQLite database](../decisions/D538-store-sqlite-index.md) (T892). On launch, search the last complete index for each enabled source. Refresh periodically in the background. Publish a complete replacement in one transaction so live views never see half of a catalog. A failed refresh is different from an empty source. Remove stale listings from search when a source is disabled or removed. Offline results can describe an app. Only the service can confirm its current offer.

[Serve screenshots through the registry](../decisions/D539-store-screenshots.md) (T893). Until that endpoint exists, opening a listing may load its screenshots directly from their hosts without a prompt. This can reveal the viewed app and the person’s network address to a host. Search needs no screenshot requests. When offline or a request fails, keep the page usable with local artwork and text. Verify access for the signed app in T516. The sample uses local artwork.

T989 measured the first 24 results after parsing and matching each of two public AppStream samples. On the same arm64 Mac, the x86_64 catalog yielded 3,425 matches in a median 210 ms and the aarch64 catalog yielded 2,991 in 197 ms. These medians cover three fresh processes per sample, from worker creation through delivery of the rows. They exclude app startup and drawing. The reader used under 4 MB, while the Node process including its worker grew by about 52 MB and 48 MB respectively.

T989 let an obsolete read finish. In the follow-up trial (T993), replacing an active source while two readers ran and two more waited could cancel the old read and lose its replacement. Reserving one pending request per admitted source kept the latest version of all four catalogs through six changes each. Both shutdown and normal completion released every reader and catalog file. The limits in that trial are experimental. Packaging (Kit T992), read access in the signed Software app (OS T516) and an installed test remain open.

T1721 compared the streaming trial with AppStream 1.1.3 on a published x86_64 Flathub catalog. Software found 3,429 listings in common with identical names, publishers, categories and cached icon references. Streaming also offered an untyped PyQt BaseApp as an app. Differences in language fallback changed search results for Canadian French and US English.

Each trial measured six reads on arm64 Linux after warm-up. Across the two trials, the median peak memory of the reader alone was 2.5–3.3 MiB for streaming and about 433 MiB for AppStream. Median read times were 331–396 ms and 763–801 ms respectively. These measurements exclude Software, matching and SQLite. They do not measure the image’s pinned library.

T1723 repeated the comparison on arm64 Linux with the SDK’s minimal AppStream 1.1.6 build. A small adapter gave the library the original catalog header and up to 32 complete components at once. The batches and the whole read produced identical listings in both languages, including 3,430 exact build matches, 3,429 search results and 6,854 cached icon references. A canceled import, malformed XML and an oversized entry each left the previous SQLite generation intact.

Across three sets of four timed reads after warm-up, batching reduced the reader’s median peak memory from 431–433 MiB to 24–25 MiB. Reading took 31–60% longer. These figures exclude Software and SQLite. The trial used the library in a Linux build environment. Access from the installed app still needs checking.

**[Maintain a streaming catalog reader](../decisions/D557-software-streaming-reader.md) (T1003).** Flatpak fetches the catalogs. Software interprets the listings and controls search. Use the source and catalog marks from the inventory. A refresh attempt alone says nothing about whether the contents changed. For an enabled, verified source with a complete index, skip the XML while both marks, default branch, architecture, language and reader format still match. Changing a search term never starts an import.

When one source publishes a new catalog, share one background read across windows. Flatpak exposes a local snapshot for that source and architecture. It does not enumerate changed listings. Recheck the source and catalog marks before publishing. A canceled or incomplete read must never look like a deletion. The choice of how to write a new snapshot remains open.

T2066 tried storing the full revision key once per source, processor and language. An unchanged key needed no listing scan or write. For one edit, one removal and an insertion at the same position among 3,430 prepared builds, comparing and updating took 2.5–2.8 ms and wrote 49 KB to the SQLite journal. Replacing the catalog took 9.5–11.5 ms and wrote 2.25 MB. Moving the insertion 3,000 positions away pushed the first method to 8.9–10.8 ms and 1.43 MB. These are warm medians from two runs on generated data. They exclude parsing, preparing the listings and checkpointing. The trial still held all incoming rows in memory.

**Interrupted import (T2106).** A truncated catalog produced all 3,430 listings before the reader reported failure. Treat listings as provisional until the final count agrees, the output ends cleanly and the reader exits successfully. Canceling after 128 listings also left the previous index intact. After restart both search views could still use it when the source matched. When the source changed or the views disagreed, they showed only the unaffected source.

In three generated runs on an arm64 Mac, replacement took a median 22 ms from starting the read to updating both views. The native reader used about 2.2 MiB in samples. The headless test process went from 99.0 MiB before replacement to a peak of 102.6 MiB through publication. It held the incoming records in memory. The trial used a temporary importer and simulated inventory replies. Check larger, translated catalogs in the installed app.

**Delivery trial.** Start with a native reader bundled with Software. The base toolchain can build it offline. The WebAssembly alternative needs a Rust target and LLVM backend missing from that toolchain. Kit T2067 and OS T2068 cover packaging and pinned inputs. Test the signed app on both Linux architectures in T2069, including licenses, a memory limit, an open catalog file and shutdown with the app. If the native package cannot ship, bring that choice back to the owner before changing the design.

T1000 compared the same reader over three rounds per catalog on one arm64 Mac. Linux built the WebAssembly module. The labels below identify the catalogs. The times are medians from worker creation through receiving the first 24 matches, excluding the Software window.

| Catalog | Matches | Native helper | Fresh WebAssembly module | Reused module |
| --- | ---: | ---: | ---: | ---: |
| x86_64 | 3,425 | 227 ms | 307 ms | 275 ms |
| aarch64 | 2,991 | 206 ms | 299 ms | 258 ms |

The reader output and both the first page and complete listings matched. Six worker stops during parsing took at most 0.89 ms. Truncated input never published a partial listing. The module used 1.25 MiB of a 32 MiB limit on its linear memory. That limit excludes the worker’s input, output and JavaScript heap. In separate runs the Node process peaked at 144–150 MB with a fresh module and 127–131 MB with the native helper, whose own peak was under 4 MB.

## Installing and updating apps

[D413](../decisions/D413-nothing-runs-outside-the-sandbox-but-our-own.md) applies to Software as well as Files. Software cannot launch a downloaded AppImage or plain executable. If someone tries, explain that the program needs a sandboxed package. T276 tracks system enforcement.

If the system cannot read its bundled apps, keep showing the apps it found in the account. Mark the list as incomplete even if it contains no rows. The computer may already have an app missing from the list, and a different catalog build might be older than the installed one. Wait for the service to confirm eligibility before offering an update or installation (T1158, T1159, T1162).

[Software’s Install button starts installation](../decisions/D410-the-store-installs-without-a-system-question.md). Put it on the app’s page. Selecting a search result opens that page. The service checks the signature of the Software app. First-launch permission questions still apply. Removing an app through Software keeps its saved data. Files and Settings can [ask whether to remove it](../decisions/D520-files-app-removal.md).

Settings shows the service’s automatic app updates switch. Updates are on by default and include Software itself. If an update has been staged while the app is running, show that it will be used the next time the app starts. The later [seamless restart](../decisions/D170-seamless-app-updates.md) is separate.

**Software’s Updates page (T508, flow approved in iteration 6).** Keep available and active updates above Recently Updated. Show the newest completed updates first. An app that needs to reopen keeps that notice beside its update date. A canceled download does not count as an update.

When the download total is known, fill the spinner’s ring as bytes arrive. Let it spin whenever the total is unknown, including during installation. Finishing the download alone does not put the app in history. The preview pairs Kit’s ring (T1925) with a percentage during measured downloads.

Use the Dock’s continuous corners for app icons. During implementation (T851), animate moves within and between lists. When changing pages, show locally cached icons on the first frame so they do not blink.

**Shared updates under trial (T1662, T2275).** Software can offer Update even when the app’s version stays the same. The proposed service sets `update` for a different app build, a newer component the app uses or a missing language. A single web engine download can serve two apps. Count the apps affected. The count alone says nothing about the number or size of downloads.

Use `restart` to tell someone when to reopen an app. If only Cosmos still uses the old engine, only Cosmos needs to reopen. Once its last copy using the old engine closes, clear the notice on confirmation from the service. A framework update can affect every open app using it.

A repair may finish on its own or arrive with another app’s installation. Read the installed list again after either change (T2277). The repair alone leaves `open_mark` unchanged because the running copies keep their original components. Compare the values in `Watch` and `List` again when an app starts or exits. A relaunch with a new engine changes the mark even at the same app version.

[Update Now](../decisions/D540-store-update-now.md) (T1338) lets someone update while using the computer. Start automatically only when the machine is idle or the affected apps are unused. Ask before proceeding if any apps must close, identifying them first. Staging a version for the next launch does not itself require closing the app. Show the progress of an existing job without starting another installation. The precise idle timing remains open (Q165).

The system can turn its automatic update into a manual one with the same job ID. `UpdateAll` takes no ID. The displayed group may finish before the request arrives. Recheck the group at the press and compare the returned ID before offering Cancel. A different job is a separate update. Offer to restart an open app when the current installed list reports `restart` for that app.

An app can close while its Software page stays open (T1652). Use the [open build mark](../os/docs/apps-service.md) from the service to refresh the local list. A job remembers what was running when it finished. Only the current list can say whether the old version is still open. If the service cannot tell, omit the restart advice and any claim that the app is up to date. A failed read leaves the prior information marked as stale.

## Opening Settings from status menus

Each desktop status menu should offer a direct route to its page in Settings (T2533, T498, owner feedback on 28 December 2026). Under [D234](../decisions/D234-an-app-invites-to-a-page-of-settings.md), a press opens the page. Changing a setting takes another action inside Settings.

Use `wifi` for Wi-Fi, `bluetooth` for Bluetooth, `keyboard` for the input menu, `sound` for Sound and `battery` for Battery or Power. Kit and Settings share the [list of available pages](../kit/packages/apps/src/settingsLink.ts). Offer a menu item only with a working destination. Delivery of a link confirms receipt alone.

A link takes precedence over the last saved page at launch. With the window already open, raise it and clear the search, even if it hid the current page. Keep the size. Ordinary starts restore the saved page. Ignore unknown or unavailable destinations without disturbing the current view. Password remains available only from inside Settings.

## Wi-Fi and Bluetooth in Settings

Follow the Wi-Fi choice of the account at the screen, including when people switch accounts. Only the person at the screen can change networks. Show a hardware address, if needed, as belonging to the current network ([D462](../decisions/D462-who-forgets-a-network-and-whose-wifi-switch.md)). The preference for automatic sign-in checks is separate (T2159).

Pair Bluetooth devices in Settings. Under [D465](../decisions/D465-who-saved-a-network-may-forget-it.md), people can forget a Wi-Fi network they saved or remove a Bluetooth device they paired. Joining an existing network leaves that right with the person who first saved it.

Warn an administrator before removing another person’s item. Treat unknown ownership the same way. Explain that removal affects everyone on the computer without identifying who saved the network or paired the device. Other users need administrator approval. Until the desktop can ask for it (T878), explain that an administrator can do this.

Use the actions offered for the current saved network or pairing (T2344, T2252). If it disappears while the question is open, refresh the list. Never apply the answer to a new entry with the same name.

## VPN and location in Settings

**VPN ([D466](../decisions/D466-choosing-and-losing-a-vpn.md), T498, T1114).** Let each person choose one VPN app at a time. Any app that declares this role can offer it. Explain at first launch that the app can see where traffic goes. Start with permission off.

If the app crashes, the system tries restarting it. If that fails, the system goes online without the VPN and tells the person. Offer a switch to stay offline instead. A separate switch lets other devices on this VPN reach this person’s programs. Both switches start off.

**Location ([D467](../decisions/D467-finding-where-the-computer-is.md), T498, T2056).** Let the person change the choice made during setup. When enabled, the system can request an approximate location through its own cloud service. When disabled, offer a manually entered place. Either source still requires the person’s permission for each app. The service providers and exact disclosure remain open.

## App permissions in Settings

For each installed app, use [Access](../os/docs/apps-service.md#accessid) to find what the system asks at first launch (T498, T1743). An empty `asks` list means there is no launch question. A missing or unreadable list leaves that unknown. Keep microphone and camera separate. Sound playback alone gives no reason to show a microphone switch.

If `first_start` is true and `asks` contains permissions, explain the first launch question in place of those switches. Once answered, read the person’s choices from [Answers](../os/services/answers/README.md).

**Folder choices under review (T2891, T2882).** Compare the installed build’s request from `Access` with the saved choice from `Answers`. A newer offer can ask for different folders. For example, an older installation may still have access to all folders even though the app now asks only for Downloads. Let the person keep that access, limit it to Downloads or turn it off. Once narrowed, offer only what the app requests.

For an older grant to all folders, show that access while the installed build still requests any folder. For individual folder grants, show only the folders and actions that both the saved choice and the installed build cover. For example, permission to read one subfolder of Documents does not give access to the rest of Documents. A build that requests no folder gets none.

Save the change in one call with the revision read, clearing older grants outside the choice. Keep the previous setting on screen until the service confirms the change. It takes effect on the next launch. The handling of a requested folder that does not exist remains open in T2882.

**Devices on the Same Network ([D454](../decisions/D454-each-persons-apps-share-a-network-of-their-own.md), T498, T2719).** On the app’s page, explain in one sentence that any device on the same network can connect to the app, even on public Wi-Fi. Show the switch on for `reached: yes` and off for `no` or `unanswered`. A person can turn it on here even if the app never triggered a question. An unavailable answer leaves the choice unavailable.

This switch covers incoming TCP connections on ports 1024 and above. It leaves UDP and discovery by name unchanged. Apps with internet access can find and connect to devices on the same network even when this switch is off. A separate permission for finding and contacting devices is under review (T2820).

Keep Open at Sign-In separate from permissions. Omit Keep Running in the Background from app pages. An app that stays open needs a window or a status icon (T498, T372).

**Permission to request an identity check ([D475](../decisions/D475-apps-may-ask-whether-it-is-you.md), T2559).** The switch starts on in the first permission dialog. In Settings, list an installed app if it declares `reauthentication` or has a saved answer for it. A saved choice applies to the app on its next launch.

**Images 27 and 28 (T2530).** The dialog and Settings can save this permission. The desktop still needs the separate password prompt. Until it ships, no app can get an identity check result. Once available, the computer will handle the password and tell the app only whether the check passed.

Use the saved answer for the switch. When the app has already had its first launch and this question is still unanswered, let the person make a choice. Keep an unreadable answer distinct from a refusal. After a lost reply, check the saved answer before offering a new change. Never repeat a write automatically.

**Image 23 (T2299).** An app can record without a system microphone question. `About(id)` omits `reasons`, and trying to save an answer for `microphone` returns `UnknownWord`. Keep the microphone switch hidden on this image.

**Package explanations (T2299).** On image 24, `About(id)` includes an optional `reasons` list. Each entry pairs a permission (`word`) with one line of up to 120 characters (`text`) in a preferred language or English. Attribute it to the app. The system has not verified it. A missing reason leaves the request visible, and an explanation alone never adds a switch.

**First use on image 24 (T498, T2299).** [D450](../decisions/D450-a-package-names-the-microphone-in-a-section-of-ours.md) calls for asking about a declared microphone at first launch. On image 24, Flatpak reports only files and notifications for the launch question. The microphone question comes when recording starts, even if the package gives a reason. The app receives silence until the person allows access.

Read `microphone` from `Answers.Read(app)` even when it is absent from `Access.asks`. Show the switch on for `yes`, off for `no`, and hide it for `unanswered`. After removing and reinstalling the app, check that the switch stays hidden until the person answers again.

Save a change with origin `settings` and the revision just read. After that change, the app cannot prompt again for the microphone. The person can still change the answer in Settings.

Under [D452](../decisions/D452-the-microphone-does-not-give-what-the-computer-plays.md), the microphone switch controls microphone input alone. While the system waits for an answer, the app receives silence (T2299). Recording the computer’s own audio needs a separate permission planned in T2320.

## Storage in Settings

**Decided in [D519](../decisions/D519-settings-storage.md) (T802).** Show where space goes by app, file and user.

Under [D448](../decisions/D448-every-app-has-a-home-of-its-own.md), count the app’s own Home once in that account’s app data, by app ID. When the last installed copy is removed and its data kept, the same bytes move to retained data. This holds even if the only file is a document in the app’s Home. Exclude those bytes from personal folders, program size and reclaimable cache. The person can find the document through [Show App Data](16-files-app.md#apps-location-under-review).

For the installed check (T2297, T802), an App Home containing only the three empty mount points has no documents. Count files the system moved aside with the rest of the app’s data. Check that a link to a document in App Home does not cause the document to be counted twice.

**Decided in [D525](../decisions/D525-show-app-data.md) and [D534](../decisions/D534-app-data-account-switch.md) (T778, T1115, T1607).** Put the option to allow changes in Files’ Show App Data view on each account page. It starts off and persists for that account. An administrator can change it for any account. A non-administrator can enable it for themselves with the system’s administrator password prompt. Everyone can disable it for themselves. Files asks for confirmation before showing data in either mode.

**Integration in progress (OS T1607, Kit T2144).** Read the saved value and the permitted action separately. A missing value means off. Until the desktop can ask for an administrator’s password, a person without administrator rights can turn their own switch off and needs an administrator to turn it back on.

Send one request at a time with the account, its displayed revision and the desired value. A delayed request to turn editing on could undo a more recent decision to turn it off. If the revision changed, read again and require a fresh press to enable editing. A revision change alone never blocks turning it off. After a lost reply, read again without repeating the request. The reply confirms the saved setting. Avoid saying editing has stopped everywhere. [Files](16-files-app.md#apps-location-under-review) can still be waiting for the new account reading or finishing a change it already sent (T2152).

**Decided in [D526](../decisions/D526-storage-by-account.md) (T805).** Everyone sees their own breakdown. For other accounts the system supplies a single Other People total to ordinary sessions, without account names, identifiers or counts. Mark incomplete readings as partial without identifying anyone. Only administrators can see individual totals. Neither view exposes other people’s files.

**Under review.** Start from Battery & Storage (T372). Put the app’s program, data and cache on its existing page. Account for retained data after removal. Let people find their largest files and reveal them in Files.

**Low-space warnings (T1781, T2479, T802).** The desktop already warns when usable space runs low and again when the disk is almost full. Both warnings should open Storage in Settings. The installed app and the shared list of Settings links still lack that destination. Check that the warning and the page agree on what the person can use, excluding space reserved for recovery.

OS T803 covers measurements. On the trial image the outer volume reported 969 GB used out of 976 GB with 3 GB of files. The system had already allocated space to the account. Show disk capacity, the account’s free space and possible growth separately. Do not present space allocated to an account as bytes of files. Count shared runtimes once on their own line. Leave unknown usage unattributed. A reclaimable estimate is part of used space, so keep it separate from the capacity bar. Cleanup actions remain open.

**Proposed accounting (T803, T831).** Show the program’s estimated installed size separately from the space the account uses for its data. The system image and the account can each carry a copy. Identify a copy by its location and full Flatpak reference, and show which one starts. Count the data shared by all copies of an app once, by app ID.

Use a category total only when that measurement is complete. A complete total can stand alone if the service cannot break it down. For example, 70 MB of app data might include 30 MB for installed apps, 25 MB kept after removal and 15 MB that could not be matched. If the list of programs is incomplete, the 25 MB may still belong to installed apps. In that case show 40 MB unmatched and leave the retained amount unknown. The total stays 70 MB.

## Account packages and protocol adapters (D500, owner, 2026-12-21)

Apple and Google each have a provider package, with multiple accounts per provider wherever possible. Our own future adapters use the signed-in system account without adding another account. Mail communicates with reusable OS protocol adapters according to the configured accounts. [D500](../decisions/D500-account-providers-and-protocol-adapters.md) records the direction. The [adapter proposal](19-adapters.md) also covers Messages, Calendar, Notes, Photos, cloud storage in Files and potentially Music. Shared protocols ship as signed Flatpaks with an offline copy in the image ([D503](../decisions/D503-offline-protocol-adapters.md)).

## How they are built and delivered (D203 and D402)

- Each first-party app has its own folder under `apps/` at the repository root. The owner confirmed the layout and distribution in T118.
- Under [D450](../decisions/D450-a-package-names-the-microphone-in-a-section-of-ours.md), an app in our registry that records sound or video declares `microphone` or `camera` in `[X-Sandbox-Permissions]` with a localized reason for each input it uses. Keep the ordinary Linux recording path so the same Flatpak works on other distributions.
- On Rouge, most apps ship individually as signed Flatpaks from our own source, in Flatpak's native format as plain files on Cloudflare ([D406](../decisions/D406-app-source-native-format-keys-in-the-image.md)). Each manifest declares the stock Freedesktop Platform and one shared framework extension ([D402](../decisions/D402-first-party-apps-shared-framework-own-platform.md)). We publish the platform too, so a core installation or update can work without Flathub.
- First-party releases carry two signatures for key rotation. The source's format is settled ([D406](../decisions/D406-app-source-native-format-keys-in-the-image.md)); OS T245 builds it. Use local signed repositories in the same format until it publishes.
- Files, Settings and the desktop's own pieces ship directly in the OS image. JavaScript and TSX can shorten iteration. The owner named Files and the store as candidates for a later Rust rewrite to avoid shipping Node outside Flatpak. This leaves store packaging and the timing of any rewrite open ([D203](../decisions/D203-how-our-apps-are-built-and-delivered.md)).
- For core Flatpaks, [D191](../decisions/D191-core-apps-start-in-the-image-as-flatpaks.md) sets the direction. An offline copy ships in the image. An account can receive a newer version from the registry between OS releases. T288 covers how to select the newer copy and whether the store can use this arrangement.

## Not decided (the owner's words)

- **Music:** "I haven't decided yet between one app with adapters vs. ports of Spotify and Apple music based on our UI framework. We'll see." (Q207)

## Open

- **Q536** covers the default file formats for the [productivity suite](#productivity-suite).
- **Q207:** music.
- **Q208** covers how the accounts section of Settings works. The settings of our own apps stand in Settings ([D578](../decisions/D578-settings-of-our-apps-inside-settings.md), [spec](18-settings.md#settings-of-our-own-apps)).
- **Q209:** the shared architecture for apps with libraries and adapters, and its relation to the reactive data model (`10-reactive-data.md`).
- **Q210:** "agent transparent access" to the passwords manager: what it means and what guards it.
- **Q212:** can the store ship as a signed Flatpak with the permissions it needs, update independently and remain available to every account? See Q176 and T288.
- To confirm: the video player meant by "INAA"; which other apps go to other platforms; which adapters for closed services are possible at all.

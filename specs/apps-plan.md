# Apps working plan

Apps owns working versions of the [first-party apps](17-first-party-apps.md). The coordinator watches the `apps` area of the [board](14-task-board.md) and receives local messages as `apps-coordinator`. Keep an active wait on the Apps area and the current design thread during review (T487, T525). Kit continues the Settings design round (T372) and Quick Look (T102).

Check that the Apps inbox and board both stay covered when messages arrive close together. Test recovery on the coordinator’s own mailbox (T580).

For apps we ship, use `com.rougeos` as the namespace and confirm it with the owner before the first release ([D227](../decisions/D227-app-ids-under-com-rougeos.md)). Files uses `com.rougeos.Files` for both its app ID and its private data directory (T495).

## Order of work

1. **Files first (T118, T117).** The owner chose Files on 2026-12-22. Opening a folder and opening a new window should feel instant. After the first Files review, the owner chose Preview next (T118, 2026-12-23). Files work continues in parallel.
2. **Build the first read-only Files window in `apps/files/`.** Kit landed the root workspace and [generator](../kit/docs/making-an-app.md) in T244. Review the existing design with the owner before visual verification.
   - T483 reads actual directories and keeps a bounded local cache fresh. Measure cold opens, likely subfolders, the first click of a double click and warm opens after closing the last window. Treat pointer prediction as a candidate.
   - The owner approved [Browse Home](16-files-app.md#first-read-only-window) in T484 on 2026-12-22. Check the real read-only window against a generated Home, including names beginning with a dot, changes on disk and folders first in either sort direction. OS T493 covers standard folder names. Kit T521 and T523 cover filled icons, table contrast, padding and per-row icon color.
   - T526 checks that two Linux filenames that decode to the same text still have distinct rows and can each be opened and restored. Include this in the first read-only listing.
   - **Image thumbnails (T524).** After the basic listing, generate thumbnails for visible images without delaying the first rows. Coordinate decoding with Preview and Quick Look.
   - **Create and rename (T634, T635).** Try the interaction with sample data while checking local operations independently. Keep folder creation and renaming inside Home. Never replace an existing entry. Show the owner the interaction before connecting it to real files.
   - Ask the owner about thumbnail storage (T636) and remembering folder views (T637). Kit owns atomic rename (T641, [D505](../decisions/D505-rename-without-overwriting.md)). The preview and local creation can proceed independently. T639 covers initial text selection for editing a name.
   - T485 traced the launch path with no open window. In T552 keep the Files cache alive across the last close using Kit T486 ([D225](../decisions/D225-an-app-may-outlive-its-last-window.md)). Change a watched folder while the window is closed and measure to the first presented frame with the correct rows. Check a real second launch when Kit adds activation.
   - T557 follows activation with a desktop request to open a folder in Home. Kit T579 covers launches during shutdown and T558 adds file type declarations and requests through the session bus. Check cold and running launches. Keep the existing view intact on unsupported requests. Visibility outside Home remains open (Q31).
   - T589 measures when the first complete folder appears on screen. Compare cold starts with reopening a window, including any empty frame before the app draws its rows. Share the launch traces with Kit.
   - T594 settled feedback for folders outside Home ([D504](../decisions/D504-files-refused-folder-requests.md)). Have Kit return a refusal to the caller (T630), declare the scope in Files (T632) and check the installed result with OS (T631). Keep the existing view intact.
   - **Choosing an app to open a file ([D506](../decisions/D506-choosing-default-apps.md)).** Connect Files (T644) and Settings (T645) to Kit’s chooser (T625). Keep one-time opening separate from changing a default. Support invitations to a particular setting (T646).
   - **Design for reopening from the first screen (T412).** Review restoration in the reference app (T413), window placement with the desktop (T414), drafts across upgrades (T415) and deriving onboarding from saved answers (T425). T495 starts with the Files database. Exercise two window keys opening in reverse order, selection, sorting and the difference between closing a window and quitting. Desktop placement stays with Kit. [Spec 10](10-reactive-data.md#reopening-with-work-intact) covers the app checks. Kit tracks window identity (T423), restoring apps after a restart (T426) and seamless app updates (T112).
3. **Run it on the development image.** Use the framework shipped in the image (D203). T559 checks the offline build and lists the runtime requirements in the Files folder for Kit T299 and OS T519. T562 uses Kit T561 to keep the approved size and title bar on desktop and service launches. Verify the app from a clean install, including what happens after closing and reopening it.
4. **Preview next (T103, T643, D168).** Start with an image viewer, then PDF viewing. Share the rendering work with Files thumbnails (T524), Quick Look (T102) and OS’s decoder checks (T640). Ask the owner about editing scope before designing any save path. Keep the first design independent of writes.
5. **Prove separate delivery for a packaged app.** Use the stock Freedesktop Platform we publish, plus one shared framework extension ([D402](../decisions/D402-first-party-apps-shared-framework-own-platform.md)). Test against a local signed repository while OS T245 settles the registry format. For core packages the store installs newer copies into the account. At sign-in keep the image copy when it is at least as new ([D403](../decisions/D403-older-account-copy-deleted-at-sign-in.md), T515). Files and Settings ship directly in the image ([D203](../decisions/D203-how-our-apps-are-built-and-delivered.md)).
6. **Try native Settings rows from an independently updated test Flatpak (T398, Q208).** The owner selected this [experiment](18-settings.md). T488 examines React across processes. In T489 test a React provider and a host with one switch and a status row, then try an update. T491 checks private pipes and test packaging independently of the UI. OS T494 checked the channel with a shell provider on the x86_64 image. T399 to T401 cover the page, service boundaries and precedents. T403 covers running a Flatpak process inside that flow.
7. **Propose the shared data design (Q209)** before starting a second app that needs libraries and adapters. The [first proposal](19-adapters.md) covers Mail and the Apple and Google packages (T405, D500). Shared protocol adapters ship as signed Flatpaks with an offline copy in the image ([D503](../decisions/D503-offline-protocol-adapters.md)). Trace how a configured account selects protocol adapters (T406) and how a local edit reaches one without delaying [reactive queries](10-reactive-data.md) (T407). Check that the same lifecycle works for other apps, including cloud storage in Files and separate Photos libraries (T408). Allow future first-party services to reuse the signed-in system account (T409).
8. **Terminal belongs with the developer experience (T458).** The system terminal is exclusive to development images. The [candidate review](../decisions/D502-terminal-and-development-images.md) keeps the emulator and multiplexing choices open (T459, Q150).

## Data and implementation language

Use JavaScript and TSX when they shorten iteration. Most apps will derive the UI from live SQLite queries in controllers. T391 and T392 cover [what Kit supports and a proposal for migrations](10-reactive-data.md). Kit is following up on dependency tracking (T393), transaction failures (T394) and the first render after a click (T396).

For the first app that persists user data, demonstrate an upgrade from an earlier schema and a clean refusal of newer data. Keep the history usable if an app later moves to Rust. Files and the store are candidates. Neither rewrite has a start date. Take repeated needs to Kit with the app tables and examples that justify them.

## Starting points from T387

These are candidate first versions. Files and Preview are first and second. The remaining order is open. The board numbers identify tasks, without setting priorities. The [app list](17-first-party-apps.md) holds the full requirements and platform commitments. The Files and Messages [prototypes](../kit/apps/prototypes/) use sample data. The [Tasks app](../kit/apps/tasks/) already watches a real folder and reconciles missed events.

| App | First useful result | Dependency or choice |
| --- | --- | --- |
| [Files](16-files-app.md) (T117) | Browse Home (`~/user`), show every entry and follow changes without writing files. | The Linux watcher checks pass on generated data. Measure the first visible rows after closing every window. Cache budget and visibility outside Home remain open (Q206, Q31). |
| Notes (T496) | Edit a note in a local library and reopen it after quitting. | The template keeps titles in memory. Use persistent app storage and plan for multiple libraries. |
| Onboarding (T497) | Resume an interrupted [setup flow](10-reactive-data.md#onboarding-without-a-step-counter) at the first applicable unanswered question, including a partially edited answer. | Decide the scope before and after sign-in with OS and Kit (Q502). Reuse Settings values for shared choices. |
| Settings (T498) | Show live battery state with [`power.battery`](../kit/packages/system/README.md) (T570). | Kit’s design and controls (T372, T279) and the helper in the image (T571). Battery history is separate (T379). Account and preference scope is open (Q208). |
| Preview (T103) | Open a local image, then a PDF. | Share rendering with Quick Look (T102). Editing scope is open (Q163). |
| Messages (T499) | Send and receive in one real conversation. | Choose a provider and account access. The prototype simulates replies. |
| Mail (T500) | Open an inbox and change a flag while offline. | Account adapters, local transactions and background sync. Additional platforms under D92. |
| Calendar (T501) | Show today's events for one configured source. | Calendar access and time zones. Additional platforms under D92. |
| Photos (T502) | Browse one local library without changing originals. | Folder access, thumbnails and a path to multiple libraries. |
| Browser (T503) | Open a URL and navigate back. | Kit's Chromium web view on Rouge, macOS and Windows (D69). |
| Video player (T504) | Play and pause a local file. | Media decoding, a video surface and audio output. |
| Passwords (T505) | Save and retrieve a login. | Keychain (Q180) and the owner's rules for agent access (Q210). |
| Task Manager (T506) | Show running apps and their CPU and memory use. | Decide which processes to include and what actions to offer (Q503). Coordinate with the desktop’s background activity indicator (D85) and low-memory dialog (D197). |
| Terminal (T507) | When the developer experience is defined, open a shell in the selected development sandbox. | OS session access, Kit support for grid rendering, keyboard input and composition. The system shell is limited to development images. |
| App store (T508) | Search the catalog and inspect permissions. | OS installation and permission interfaces. Store packaging remains open (Q212). |

Also in the queue are screen capture with window shadows (T065, compositor support and Q158) and the ChatGPT and Claude desktop clients (T082, distribution and sandbox questions in Q160). Music is open (Q207).

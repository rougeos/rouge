# Settings pages supplied by components

**Proposal for [Q208 and Q209](open-questions.md), T398.** The owner asked whether a compatibility package could update its page and services between OS releases. The example below describes the product we would like to support. It makes no claim about compatibility with a particular provider or device.

## What is decided

[Settings ships in the image](03-app-model.md) and has no privileges of its own (D203). The user adds an online account once and can use it in [several apps](17-first-party-apps.md) (D92). The [local account service](26-account-service.md) signs the person into the machine. That is a different responsibility.

[D500](../decisions/D500-account-providers-and-protocol-adapters.md) adds a distinction between an account package and a reusable protocol adapter. Apple and Google each have an account package. Users can add several accounts from one provider where supported. Our own future services use the signed-in system account without a second setup. Mail reaches the protocol components selected for its accounts. See [how an account connects to several apps](19-adapters.md).

The owner chose a trial with native Kit rows and a separately updated test Flatpak on 2026-12-22 (T398). The production interface and service design are still proposals.

[D578](../decisions/D578-settings-of-our-apps-inside-settings.md) places the settings of our own apps in Settings, under Apps and the app’s name (owner, 2027-01-01, T3098). How that is done is proposed in [Settings of our own apps](#settings-of-our-own-apps).

## The areas and the layout

> **Draft** for the coordinator (T372, [D286](../decisions/D286-settings-areas-and-layout.md)). The [map of areas](../kit/apps/prototypes/settings/AREAS.md) says what each area holds and where each setting lives today.

**Decided.** A sidebar of areas, each about one subject, in six groups with no title:

1. Account (the person's own, first, with their initials).
2. Network, Devices.
3. Screen, Appearance, Sound, Notifications, Keyboard & Mouse.
4. Apps, Agents, Privacy.
5. Battery (Power on a computer without one), Storage, Maintenance.
6. Language & Time, Accessibility.

The layout rules:

- An area of several parts shows one at a time, on tabs fixed over the page. Content scrolls under them, behind a progressive blur that ends before the scroll bar.
- The tabs have 20 points above and under them, and every page starts and ends with 20.
- The tabs' words and the page cross-fade; a page without tabs takes them away on the same fade.
- A list without an end is the last section of its page, with what a person does to it above.
- The line under a row or a section takes one line unless there is a strong reason.
- A pressed sidebar row comes wholly into view.
- Search is at the top of the window, and typing anywhere goes into it.
- A swipe back or forward shows the arrow; sideways scrolling comes first.

**Open.** Search in the built app (T3206). What has no system behind it yet is listed by the task that builds the app (T3217).

## Automatic sleep

The computer sleeps after 10 minutes of inactivity on battery or 30 minutes plugged in by default. Settings offers a separate time for each power source, including **Never** when plugged in. **Never** applies only to the idle timer. If the computer wakes and nobody interacts with it, it still goes back to sleep after two minutes. Closing the lid follows [separate rules](22-sleep-and-power.md).

[D430](../decisions/D430-when-an-unused-computer-sleeps.md) sets the defaults. The OS team proposes one pair of settings shared by everyone on the computer. Whether to allow **Never** on battery is still open. The system interface and the controls in Settings are pending (T090, T498).

## Default apps

[Settings offers common choices and a searchable list of file types](../decisions/D506-choosing-default-apps.md) (T572, T645). A person can set a default without first locating an example file. Files can change the same preference.

On a press by the person, an installed app can [invite them to a page in Settings](../decisions/D234-an-app-invites-to-a-page-of-settings.md) (T646). For example, a PDF reader can link directly to the PDF setting. The invitation cannot name an app to choose. Only the person can change the default inside Settings. The requesting app learns only whether the invitation was delivered.

The first page is `apps.defaults`. The same handler receives the first invitation and later ones (T998). Resolve a requested file type, browser or mail choice through the system’s list (T999). Use the local name for a recognized type. Never display text supplied in the link. Ignore an unknown page. If the type is missing or unknown, show the page without selecting a type. A slow answer to an earlier request must leave a newer selection alone.

## Who owns the page

Keep one Settings app responsible for the window, navigation, search, accessibility, page identity and consent. Each component owns the contents of its pages and the code behind them. Use two ways to deliver a page.

| What the user changes | Who supplies the page | Who carries out the change |
| --- | --- | --- |
| A machine setting such as Wi-Fi, updates or local users | The component ships a Kit page in the image. Settings assembles these pages at build time. | The relevant [OS service](../os/docs/service.md) checks the caller and applies the change. |
| A personal integration such as an online account | An approved first-party Flatpak supplies the page through a sandboxed process. Settings draws its controls with Kit. | A service for the signed-in person manages the account. The desktop and OS mediate access to shared resources. |

Ship the personal integration as an ordinary app Flatpak with two entry points. One runs only while the page is open. The other handles provider-specific work under the session supervisor. It can connect an account to separately delivered protocol adapters. Closing Settings ends the first and leaves the second alone.

For example, an update to an Apple account provider could add a Calendar selection list, fix a sync problem and change a troubleshooting flow in one release. It could use any control and operation the installed system already supports. A new control type, new privileged operation or driver would still require support in the image.

## From search to a running page

1. **Install or update.** Start with providers named in the image and distributed through our signed registry. The OS needs to verify the installed copy it will actually launch. A matching app ID or a writable installation record is insufficient. This depends on T245 and the trust trial in [D191](../decisions/D191-core-apps-start-in-the-image-as-flatpaks.md). T288 found that an older per-user copy can take precedence over one in the image.
2. **Find.** Have the sandboxed reader validate a small description tied to that version at installation or update. It supplies stable page and control IDs, localized labels, keywords and availability conditions. Settings assigns each setting one home and can link to it from several places. A search hit can only open the assigned page and focus a row. Resolve the particular account on open. Searching never launches the provider, reads account data or turns on a radio.
3. **Open.** Ask the OS launcher for a fixed command in that Flatpak. [Flatpak run](https://docs.flatpak.org/en/latest/flatpak-command-reference.html) supports choosing a command and dropping extra permissions with `--sandbox`. Try private input and output pipes first, with diagnostics kept off the message channel. Negotiate a protocol version before showing a page. The launcher chooses the command and the system supplies the provider name and icon.
4. **Draw.** The process sends a small, typed tree of groups, switches, choices, status rows, links to approved destinations and buttons. A sandboxed reader checks message size, nesting, counts, values, allowed destinations and action IDs. Settings accepts only these typed values. It opens no supplied paths, interprets no markup and executes no provider code. Only the host can display credential or permission prompts.
5. **Interact.** A click returns a row ID, the requested value and the page revision. The provider can change several rows together. Apply the entire reply in one render, dropping obsolete replies. An adapter could let the provider describe rows with React and [controller hooks](../kit/docs/app-structure.md). Rust could produce the same messages.
6. **Leave or update.** Close the page process when leaving. End a session whose deployment changes, discard old replies and reopen against the new version. Keep a crash, timeout, removal or unsupported version local to this page. Show a reason and a way to retry or update. The host retains a way to stop work and remove grants even if the provider is gone.

Start with a fixed set of rows agreed with Kit in T372 and T279. A static description reserves the positions of ordinary rows. Show them immediately with values pending and keep their size and order when values arrive. The provider can populate a list or open another step on request. The [UI thread](../kit/docs/threads.md) never waits for a reply. Try a two-second deadline for the first reply, then show “Provider unavailable” and Retry in the page. Measure cold and warm starts before settling that budget.

The provider localizes each label, displayed value and accessible name for the session's locale, including plurals and text direction. Index the translated search terms and English equivalents. Omit an unknown summary. Limit update rates, use named icons and scope every ID to this provider. Keep complex controls such as display arrangement or device pairing in the corresponding built-in page.

## One account, four independent choices

Adding an Apple account would establish an identity. The user chooses each feature separately. The account page can show the four standard rows below. The service reports separately what was requested, what is authorized and what can run right now.

| Row | What enabling it would request | What else the user might see |
| --- | --- | --- |
| Mail | Authorize a mail adapter for this account. Give approved apps access to mail operations. | Last successful sync or a request to sign in again. |
| Calendar | Authorize a separate adapter and select calendars. | Turning it off stops only Calendar work. Mail keeps running. |
| AirDrop | Link to the desktop's nearby sharing controls. Request discovery only after consent. | Show when the radio is off or the device lacks support. The OS owns the radio and driver. |
| Universal Clipboard | Link to controls for allowed peers and clipboard sharing. The desktop mediates transfers. | Pause sharing when locked or another user is active. |

The last two rows are summaries and links to host-owned screens. The host decides the targets. Peer authorization is separate from signing into an account. These features depend on capabilities that still need investigation. A provider update cannot silently enable them.

**Feedback on a click.** For a local SQLite commit, [the next render sees all changes](10-reactive-data.md) (D70). A round trip to another process takes time. Show the requested change as pending immediately. Apply the confirmed value, status and dependent rows together, or restore the confirmed value with a reason on refusal. An enabled switch can coexist with “Waiting for network”. Settings keeps no second writable copy of the service's state.

**Credentials and background work.** Keep a renewable sign-in in the person's protected store (T402, Q180). Only the authorized provider service should be able to renew it. Workers should receive short-lived, scoped access. Keep credentials out of page messages, app preferences, logs and search. A second command in the same Flatpak has the same app identity. Prove the page cannot obtain worker access or isolate the credential reader separately before using real accounts.

Installation alone starts nothing at sign-in. Start workers only for enabled features while the person is signed in. Make them visible and stoppable independently of the page. Stop them before the encrypted folder closes at sign-out. Background controls (Q200) and scheduling under power and network limits remain open. The [product permission ceiling](../os/docs/flatpak-ceiling.md) currently grants no optional permissions. Network and service access need OS work.

**Removal.** Before discarding unsent changes, offer to keep them. On removal deny new access locally even offline, stop associated work and ignore outstanding replies. Show remote revocation as pending until the provider confirms it, where supported. Leave other accounts, other users and the machine's Wi-Fi configuration alone.

## Why use native rows

[KDE's settings modules](https://develop.kde.org/docs/features/configuration/kcm/) show how a component can own a page. [Apple's Settings bundles](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/UserDefaults/Preferences/Preferences.html) show how a host can draw standard preferences. [GNOME Online Accounts](https://gnome.pages.gitlab.gnome.org/gnome-online-accounts/dbus-org.gnome.OnlineAccounts.Account.html) shows why an account needs per-feature state and a way to report problems. [Shopify's remote rendering](https://shopify.engineering/remote-rendering-ui-extensibility) is the closest model for a live page defined in another process.

An alternative is for the provider to draw its own pixels. Wayland's [xdg-foreign](https://wayland.app/protocols/xdg-foreign-unstable-v2) establishes parent relationships between top-level windows. It does not put a window inside a scrolling Settings page. Kit has a [surface API](../kit/crates/core/src/surface.rs) and a [web view prototype](../kit/docs/web-view.md). A Flatpak surface would need a transport for frames, input, focus, text composition, scaling and accessibility. Native rows avoid that work and keep keyboard navigation and search consistent. Their cost is maintaining a versioned set of controls.

## Reusing React across processes

The [React renderer](../kit/packages/react/src/reconciler.ts) already batches changes at a commit. A provider can keep its React root mounted across clicks and use hooks, keyed children and batching (T488). The [current messages](../kit/crates/core/src/protocol.rs) address a whole window, including focus and commands. Some controls, such as [Select](../kit/packages/components/src/select.tsx), also query geometry synchronously. Forwarding all of this would couple provider releases to Kit internals and make a stalled provider harder to isolate.

For the trial, keep the renderer inside the provider. Send one bounded, versioned group of values per commit over private pipes. Return the requested change with the row identity and the revision the user saw. Settings keeps the actual controls, geometry, accessibility and keyboard focus. Give the provider the session locale on open. A refused change restores the last confirmed value and supplies a reason in the same update.

T489 used Kit's test host to observe one React root inside a signed test Flatpak. On Fedora arm64 with Flatpak 1.18.6 and Node 24, a synthetic Mail switch and status traveled over ordinary pipes. T491 exercised install, a signed update, rollback and removal. The host held a pipe open across the update and discarded a reply from the old deployment.

In a second arm64 test, one native Kit window stayed open through four stages. Installing the signed package added Mail. Updating it added Calendar to the page and test search results. Rollback removed Calendar. Uninstall cleared the page, search results and corresponding accessibility entries. The host discarded search hits from earlier deployments, including after rollback.

A separate native switch test used a synthetic child process. Keyboard focus and the same accessible Mail control survived confirmation, refusal and a timeout. On a timeout the switch showed the requested value as pending, then returned to its confirmed value.

The installer drove each transition explicitly. The trial leaves automatic deployment notifications, authenticating the running provider, and navigation in the actual Settings app open. Calendar was a label in the test host. A working Calendar control and a screen reader session remain to be tested.

On the x86_64 development image (T494), a shell peer completed 1,000 exchanges with the patched Flatpak. Pipe closure reported termination immediately. The instance list could lag for seconds. This test did not run React on the image.

## Smallest experiment

Use one signed test Flatpak with fake data and no optional permissions. The [guest tests](../os/tests/flatpak-guest.py) cover launching a command and updating a package. Test the page inside Settings with a version change while it is open.

1. Find Mail with the provider stopped. Open the account page, change one switch and verify pending, confirmation and refusal with a keyboard and a screen reader.
2. Install a second version that adds Calendar with Settings open. Confirm the old process loses its session. Search for the new row and reopen it without restarting Settings or changing the OS.
3. Try a timeout, a crash, an oversized reply, an incompatible protocol, removal and rollback. Check that the rest of Settings still works, stale events do nothing and the user can stop the integration.

Use the results to judge whether the row vocabulary is sufficient. The architecture for adapters (Q209) remains open.

## Settings of our own apps

**Decided** ([D578](../decisions/D578-settings-of-our-apps-inside-settings.md), owner, 2027-01-01):

- An app’s settings stand in Settings, under **Apps** and the app’s name, beside its permissions, storage, defaults and environments.
- They are rows of the same kind as an account’s page. A way for an app to draw more than rows waits until an app needs it.
- The command for settings in an app, Command-comma, brings the one Settings window forward at that app’s page.

**Everything below was proposed in T3098.** Kit and OS have read it, and their answers are in the text (2027-01-01).

**Built since (2027-01-02):** the system's side, which reads the descriptions and starts a page (T3108), and the call that opens an app’s own page (T3107). As built:

- `SettingsPages()` of the service for apps gives all descriptions in one call, with no app started.
- A page sees the app’s `data` folder alone, as `XDG_DATA_HOME`. For an app that has never run, the folder is made first, by a start that runs nothing of the app and asks nothing.
- One page of an app is open at a time, and while it is open the app counts as running.

The exact form is in [the apps service’s document](../os/docs/apps-service.md#settings-of-our-own-apps).

### What a person sees

In Terminal, a person presses Command-comma. Settings comes forward at Apps, Terminal. They choose a larger text, and the open Terminal window behind it changes at once. They close Settings, and the keyboard is back in the shell.

Searching Settings for “text size” finds the same row without starting Terminal. An app with no settings of its own has no such section, and its menu has no Settings item.

### What differs from an account’s page

| | An account’s page | An app’s settings |
| --- | --- | --- |
| What a change does | Asks a service, which may take time or refuse | Writes a value on this computer |
| Who else uses the values | The account’s service | The app itself, often open at that moment |
| Secrets and network | Possible | None. A row that needs either belongs to an account’s page |

The steps of [From search to a running page](#from-search-to-a-running-page) hold for both: a description read at install, a fixed command in the app’s package started without extra permissions, private pipes, checked messages, and a failure that stays on its page.

### Where the values are kept

An app’s database belongs to one process at a time. `LiveDb.open` refuses a second one, since sharing the file can end an app when the disk is full ([app structure](../kit/docs/app-structure.md#the-apps-database), T1694). So the page’s process cannot write to the app’s main database while the app is open.

**Proposed: a small database of its own, `settings.sqlite`, in the app’s data folder.** It holds settings and nothing else. The app and the page’s process both open it as shared.

- **The app follows a change at once.** Kit’s `watchExternal` already runs live queries again after another process has written.
- **A full disk must not end the app.** This is the fault that sharing has today: a file mapped into memory ends the app when it cannot grow. SQLite’s rollback journal has no such file, so a full disk refuses the one write and the old value stays. Writes are rare and small, so its lower speed does not matter. Kit teaches `watchExternal` to follow such a database and tries a full disk on both processors. The pilot waits for this.
- **Two versions can meet.** After an update the page’s process may be newer than the open app. An account can also go back to the image’s older copy when an update is removed. So the file only ever gains settings. None is renamed, removed or given another meaning, and a value that a version does not know is left alone and read as the default.
- **Settings never opens the file.** Only the app’s own code reads and writes it.
- **It holds no secret.** The file lies in the app’s folder in plain form.
- A missing or damaged file means the defaults. The app starts all the same.

Two other ways were considered. The open app could answer for its page itself, which needs a second channel to a running app and a hand-over each time it starts or quits. Or Settings could write the values, which would put every app’s rules into Settings.

### Who starts the page

Settings starts one small program of the image, `settings-page`, with the app’s name, and holds both pipes. That program decides the rest:

- **Which copy:** the one that an ordinary start of the app would take ([D191](../decisions/D191-core-apps-start-in-the-image-as-flatpaks.md)), by its exact build, so that page and description belong to one version.
- **Whether it may run:** only an app of the image or a copy from the source we sign, and only the command `/app/bin/settings-page`, which has the same name in every app. A description names no command.
- **How:** in a sandbox with no network, devices, bus, environments or folders of the person’s. It reaches the app’s `data` folder alone, at the same path as in the app. Flatpak’s `--sandbox` takes the app’s whole folder away, so `settings-page` hands that one folder back; a write there reached the disk in OS’s trial (2027-01-01, T3108). An app keeps no setting in its `config` folder, as the page cannot see it.

It ends when the page closes. The service for apps reads each description once for a build, in a process of its own with limits on size and number, and gives Settings all of them in one call. A bad description in an app of the image stops the image’s build. Descriptions of apps that are not ours are ignored.

**An app can be newer than the image,** since it is updated by itself. So the build refuses a key or a kind of row that it does not know, and the reader on a computer leaves out only that row or key and keeps the rest. Otherwise one new row would take an app’s whole section away on an older image.

The rows are switches, choices, status rows and buttons, as on an account’s page. The description gives each row’s kind, label, search words and, where it has one, its second line, so that every row has its place before the page answers. Values come from the page alone, as one JSON object a line (T3108).

### Who may open which page

A link to Settings carries no proof of who wrote it, and any app or web page can send one ([D234](../decisions/D234-an-app-invites-to-a-page-of-settings.md)). It changes nothing, so the worst it can do is show a page. Still, an app should lead only to its own.

- **“My settings” is a call, not a link.** The app sends at most the name of one row. A service of the desktop takes the app’s name from the kernel’s record of the caller, asks for the person’s press as links do ([D255](../decisions/D255-web-pages-inside-apps.md)), and opens Settings there.
- **Why not a link:** the portal passes an address on as the app wrote it. Our part behind it can refuse an address and cannot add to it.
- **A link to an app’s page is refused** when it comes from a sandbox. That includes one from a web page, as a browser is a sandboxed app.
- **A program outside a sandbox names itself** in the same call, and is believed. It can read and write the person’s files already, and the call only shows a page.
- **Settings checks the rest**: the app is installed, it describes settings, and the row is in that description. Otherwise it shows the app’s page without going to a row, and never any text that was sent.
- **When the call is refused or Settings cannot open,** nothing opens, and the app says so in its own window. The system shows no dialog.
- Settings’ own pages and search reach every app’s page directly.

### The pilot

**Terminal.** It is one of the image’s sandboxed apps, so it tries the real path, and it is open while its settings change. It may open environments and its page may not, which tests the page’s sandbox. It saves no setting today, so nothing has to be moved.

Its first row is the text size. The default is being settled in T507. A second row is added only when the owner wants it. Notes has no setting to offer yet. Files runs outside a sandbox and would prove less.

The pilot is done when these hold on an installed image, on both processors:

1. Command-comma in Terminal opens its page, with Settings closed, open on another page, and open with an unfinished dialog, which stays.
2. A new text size reaches an open Terminal without a restart, and is there after signing in again.
3. Closing Settings gives the keyboard to the window used last, which is the shell it came from. Try it also with Settings open before, and with Terminal minimized meanwhile.
4. Search finds the row with Terminal not running and does not start it.
5. The page’s process crashes, hangs and is updated while open. Settings and Terminal go on.
6. A full disk refuses the change with a sentence. Neither app ends, and the old value stays.
7. Another app cannot open Terminal’s page by naming it.

### What it needs first

| From | What |
| --- | --- |
| Kit | The shared database that survives a full disk (T3106); the call for “my settings”, the refusal of links to an app’s page, and the standard Settings command with its key on our desktop (T3107) |
| OS | `settings-page` and the reader of descriptions |
| Apps | The Apps section of Settings with a page for each app; the rows; Terminal’s settings |

### Open

- Whether an app that is not ours may describe settings this way. Nobody has asked for it, and the first version does not offer it.
- A button that puts all of an app’s settings back to the defaults. It is a matter of design, for the owner, once a page has more than a few rows.


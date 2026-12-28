# What changed in the framework, for the people who write apps on it

**This page takes no new entries since 2026-12-28 (T2268): each one is a file of its own in
[`changes/`](changes/).** What it holds below stays here as the history up to then.

To read the folder: the names start with the date, so `ls kit/docs/changes | tail` shows the newest.
`git grep -l '^\*\*Act' -- kit/docs/changes` lists those an app must act on.

The record is of every change on `main` that someone writing an app has to know about: a prop
renamed, removed or added, a control that behaves differently, a new control, a change to the
template, the commands or the checks, a change of the lock file.

Why it exists: the apps have a coordinator of their own since 2026-12-22, and the owner asked that
the two sides keep each other current (owner, 2026-12-21: "Occasionally, they'll need to coordinate
with you to fix/expand the case controls in kit to suit new edge cases in apps. You'll also need to
let them know about updates to kit, so that they can update apps in consequence.").

How it works, in both directions:

- **From the framework to the apps.** A change that an app's author must act on, or would want to
  use, gets an entry in the same commit that lands it: a file `changes/DATE-TASK.md`, such as
  `changes/2026-12-28-T2205.md` (a second entry of a task on one day adds a word:
  `…-T2205-menu.md`), with a `## DATE: what changed (TASK)` heading. A branch that still adds to
  this page is not wrong: the framework's coordinator moves its entry when it lands. The
  coordinator checks for the entry at each landing ([review-checklist.md](review-checklist.md)) and
  tells the apps' coordinator by message when an entry is marked **Act**.
- **From the apps to the framework.** A control that does not cover a case an app has, or a fault
  found in one, is a task of area `kit` on the board, created by the apps' coordinator: what the
  app needs, the smallest example that shows it, and what it blocks. The framework's coordinator
  places it ahead of work that only makes a brick better, and the fix lands in the library, for
  every app.

Each entry says what changed, and one of:

- **Act**: an app that uses it must change, and how.
- **New**: something an app can start using.
- **Note**: nothing to change; worth knowing.

## 2026-12-28: the click that brings a window forward leaves text and destructive buttons alone (T2210)

**Act**: mark what destroys something. `Button`, `IconButton`, `Pressable` and `CommandButton` take
`isDestructive`; a `Dialog` with `isDestructive` marks its confirm button itself.

- The click that brings a window forward still acts, as on a Mac, on buttons, rows, links and menus. It no
  longer moves a caret, drops a selection or gives a text field the focus: the next click does. A quick
  double click into a field still selects the word.
- On a destructive button that first click does nothing. A menu's destructive item needs no mark of its own:
  the menu is already open in front.
- No app writes a rule for this. One that must know which press it was reads `isActivating` on `onPress`,
  `onLongPress`, `onTrack` or a row's action. It is `false` for a key, a touch, assistive technology and a
  shell surface.
- A test that presses into a window behind, to type, now presses twice.

## 2026-12-28: when the screen locks by itself is the person's choice (T2205)

**New.** `screenLock.settings` in `@rouge-kit/system`: `lockAfter`, seconds (30 to 86400) or `"never"`, not
set is ten minutes. A screen in Settings can offer it. An app that plays a film or a game holds the
dim and the lock the way it already keeps the screen on.

## 2026-12-28: a database write under way is finished before the app's process ends (T2231)

**Note.** A write through `@rouge-kit/live-query` that is under way, or waits for another's lock, as
an app is told to end is now committed: the process waits for it, 4 s at most, instead of ending
200 ms after it was told. Nothing to change. Not waited for: files being copied, a database opened
by other means, a Rust app's own writes
([app-structure.md](app-structure.md#when-the-process-ends)).

## 2026-12-28: a dialog with one button, and a menu that a key opens (T2200)

- **New:** a `Dialog` without `onCancel` has its confirm button alone, which Return and Escape both
  press: for what can only be told.
- **New:** `Menu` takes `openRequest`: each new number above 0 opens it with its first item
  highlighted, or closes it when it is open, for a key that leads to it.

## 2026-12-28: a popover in a surface of its own holds text fields (T2043)

**Note.** A popover with a text field, in a popup of its own (a menu of the shell), ended the app; it
now takes what is typed, secure fields too, and needs nothing from the app. Two things still differ
from a popover drawn in the window ([overlays.md](overlays.md)): what the app itself asks of it
(`Tx::focus`, a password's `focus()`) does not reach it, and it keeps its focus when another
popover opens, so one that closes as the focus leaves it does not close then.

## 2026-12-27: dates and times by the language and the region (T2209)

**New.** `formatDate(date, { weekday, month, day, year }, timeZone?)` and `formatTime(date, timeZone?)`
of `@rouge-kit/intl` write a date and a time in the app's language, in the region of the person's
formats and on their 12- or 24-hour clock. **Act** for an app that writes day names, month names or
"AM" and "PM" itself: take these instead.

## 2026-12-27: only a window that a person has seen comes back after a restart (T2165)

**Note:** an app changes nothing. A window that was never in sight, or is under 50 by 50 points, is not one that its
app is started again for.

## 2026-12-27: a sidebar's rows have a menu, and a row can open nothing (T2060)

- **New:** a `ContextMenu` whose `entries` are a function, around a `Sidebar`, opens the menu of the
  row that was pressed, as around a `Table`: the function gets `[item.id]`, or `[]` beside the rows,
  and `onAction(value, rows)` the same ([lists.md](lists.md), "A menu for the rows").
- **New:** `SidebarItem.isOpenable`. `false` draws the row dimmed and keeps it from being selected,
  but it has its menu and its actions. For a folder or a disk that is away, use it instead of
  `isDisabled`, which has no menu. Say why with `badge` and `badgeLabel`.
- **Note:** a press on a disabled sidebar row selected it, and no longer does.

## 2026-12-27: on macOS, `bringForward` is no longer lost just after a window opens (T2212)

**Note.** On macOS an app that asked for one of its windows to come forward right after another had
opened over it could have the order dropped: not late, lost, and the window stayed behind
(149 times in 1500 tries on a hosted Mac). It is run now. Nothing to change; a workaround that
asked twice or waited before asking can go.

## 2026-12-27: the key for shortcuts is the person's, and changes while an app runs (T1796)

**Act if** your app formats a shortcut once and keeps the string (`formatShortcut`, `shortcutKeys`
or `isCommandLogo()` at the top of a module or in state): after a change it says the old key.
Format it as you draw, or draw `Shortcut`; a component that formats it itself calls
`useIsCommandLogo()`. On our desktop the person chooses Command (the default) or Control (D257,
[commands.md](commands.md), "The platforms").

## 2026-12-27

- **Act: `WebView` is in a package of its own, `@rouge-kit/web`** (T2054). Import it, `WebViewHandle` and
  `WebViewState` from there and no longer from `@rouge-kit/react`, and name the package in `package.json`.
  An app that shows no page has nothing of it. `label` takes a message too, and is "Web page" in the
  person's language without one. `className` and `style` go to the box around the page. `src` is the first
  address, not the present one: an app that gives it what `onStateChange` tells visits each page again
  ([web-view.md](web-view.md#in-react)).
- **New: a page that stopped, or does not answer, says so** (T2054). `WebView` shows a notice with a
  Reload button over the last picture, and the rest of the window goes on. Its look is a proposal. On
  Linux the engine is a program of its own, named by `KIT_WEB_ENGINE` until it has a package
  ([web-view.md](web-view.md#the-engine-in-a-program-of-its-own)).

- **Note: the lock screen's look is a package, `@rouge-kit/lock-look`** (T1945, T2218). For the desktop's own
  programs and the first-start setup, not for apps: the bar, the time, the person, the gold, where they stand, and the
  move into the desktop (`LeavingScreen`, `DesktopTransition`, `SIGN_IN`). It holds no words and nothing of the computer.

- **New. What the person said each app may do follows changes: `answers.list` in `@rouge-kit/system`**
  (T1744; [README](../packages/system/README.md#calling-a-service-of-the-systems)). Read it with
  `useSystemValue`; it is read again after another window's or the desktop's change, and after your
  `answersService.save`. In Settings, use it in place of your own `read`, call `answers.refresh()` on
  "Try Again" and when the window becomes active, and never on a timer; it answers `{ isCurrent }`. `unknown` is not a no.
- **Note: an app's window state is saved on a full disk with several connections writing too** (T2063).
  Before, two writing without a pause could let the log of `openState` outgrow its room, and a write was
  then told "full". Nothing to change if you write through `run` and `transaction`; `raw` writes are not
  covered. A read held open is the limit ([app-structure.md](app-structure.md), "The app's small state").

- **New: a dialog for another app can hand `pinChoice` what it holds** (`@rouge-kit/apps`, T2137). `Picked.folderHeld`
  and `PickedItem.held` take the items of `holdEntries` (`@rouge-kit/fs`), held from when the person selects them. A
  held file that was replaced is then `changed`, on a FAT or an exFAT stick too; a hold that was let go of answers
  `folderUnavailable`. Both are optional, and without them every answer is what it was
  ([README](../packages/apps/README.md), "Dialogs for other apps").

- **New: the person's choice whether the desktop looks for sign-in pages** (`networkSettings`,
  `@rouge-kit/system`, T2160; [README](../packages/system/README.md#networksettings)). `unknown` means
  not known, never on; with no choice made the value is on.

  ```ts
  const check = useSystemValue(networkSettings);
  const { set, refusal, isPending } = useSystemWrite(networkSettings);
  const isOn = check.kind === "value" ? check.value.isSignInCheckOn : undefined; // undefined: not known
  const onChange = (isSignInCheckOn: boolean) => set({ isSignInCheckOn });
  // `refusal` says why the last change did not happen; `isOn` stays what the disk has.
  ```
- **New: `useIsMotionReduced()`, and with Reduce Motion on, Move fades** (T1724;
  [motion.md](motion.md), "Reduced motion and travel").
  - An element on `motion-move` or `motion-move-out` whose `top-*`, `left-*` or `translate-*`
    changes now fades in at its new place, where it appeared at once. Nothing to change.
  - `useIsMotionReduced()` (`@rouge-kit/react`) says whether the setting is on, on Linux and on
    macOS. An app needs it only for motion it computes or times by itself.
- **New. The first permission question for an installed app** (T2156). `appsService.access` now gives
  `isFirstStart` and `asks` independently of the permission report. Show a pending question only
  when the first is known to be true and the list is known and nonempty. An older service leaves both unknown.
  `appsService.about` gives the origin of an installed app's name and whether its publisher was
  confirmed. See [the system package](../packages/system/README.md#calling-a-service-of-the-systems).
- **New: an app can refuse a database that a newer version made, and leave it as it was** (T2102).
  `LiveDb.open(path, { newestVersion: 7 })` answers the `LiveDb`, or `{ reason: "newer", found, newest }`;
  `openState` takes the same option. Without it, nothing changes
  ([app-structure.md](app-structure.md), "A database that a newer version made").
- **New: a folder can be opened below an open one without leaving the disk** (`openFolder`, `@rouge-kit/fs`,
  T2045; [README](../packages/fs/README.md#openfolderdirectory-path--signal-)). Start listings, watches
  and calls from the folder that was proven, through `folder.use((path) => …)`, instead of from its full
  path. `createFolder`'s folder has `use` too.
- **New** (T2149). Tests can import `observeRunningApps` from `@rouge-kit/system/testing` to run
  the `apps.running` reader on a generated `app.slice`. Pass `(onValue, onNoService, { folder, interval })`
  with the path to that folder and the delay in milliseconds. Call the returned function to stop.
- **Act, where your app has actions on a table's rows: a right-click on a row now opens a menu for that
  row** (T1670). Put the `Table` in a `ContextMenu` whose `entries` are a function, or in a
  `CommandContextMenu` whose `items` are one. It is called with the keys of the rows the menu is about, and
  `onAction` gets the same keys as its second argument:

  ```tsx
  <ContextMenu label={t`File`} entries={(rows) => (rows.length === 0 ? [NEW_FOLDER] : fileEntries(rows))}
    onAction={(value, rows) => act(value, rows)} shouldFill>
    <Table rows={files} rowKey={(f) => f.path} … />
  </ContextMenu>
  ```

  - A row that is not selected: that row alone, outlined while the menu is open, and the selection stays. A
    selected row: every selected row. Beside the rows: none (`[]`). The header and a disabled row open no
    menu. The menu key and Shift F10: the selection, with the menu's first item highlighted. The table does
    all of it.
  - The menu closes when one of its rows goes or is disabled. Even so, look the rows up by their keys
    again before you act: things change on the disk while a menu is open.
  - Take away code of your own that guessed the row, from the selection or from the pointer. With a list
    for its `entries` a `ContextMenu` works as before, over the whole area, and cannot say which row was
    pressed. All of it: [lists.md](lists.md#a-menu-for-the-rows).
- **New: `onContextMenu` in a template list's row** (T1670), beside `onPress` and `onLongPress`: called for
  the record pressed, with the point in the window.
- **New. The reader's own account includes saved languages and regional formats** (T2170).
  Read `own.moreLanguages` in order and `own.formats` from the [account list](../packages/system/README.md#accountslist).
  With [`accountsService.change`](../packages/system/README.md#changing-an-account), omit either
  to keep it, pass `moreLanguages: []` to clear the list or `formats: "language"` to follow the language.
  Changes take effect at the next sign-in.
- **New. Account rows in `@rouge-kit/system` expose the app data switch** (T2144).
  Read `hasAppDataChanges` for the saved value and `maySwitchAppDataChanges` for permission
  to change it. Call `accountsService.setAppDataChanges({ id, revision, hasAppDataChanges })`
  with the desired value. Use the [latest list](../packages/system/README.md#accountslist)
  for the current setting even when a successful reply arrives late.
- **New. `await accounts.read()` checks the watched account file again** (T2154).
  In Files, [check each change](../packages/system/README.md#checking-the-account-before-a-file-change)
  against the original account, revision and saved switch. Stop if the result is `unknown`.
  `current(accounts.list)` still returns the cached observation.
- **New: an app can offer the windows of a run that crashed** (T2075, D559; [app-structure.md](app-structure.md),
  "After a crash"). `crashedRun()`, `forgetCrash(run)` and `currentRun()` from `@rouge-kit/react`.
- **New: an `activate` launch has `isByPress`,** true when a person asked for it. A test that compares a
  launch whole now sees the field.
- **New: on a USB stick an item is known to be the same while the app holds it** (`@rouge-kit/fs`,
  T2037; [README](../packages/fs/README.md#holdentriesdirectory-names--signal-)). `holdEntries` gives
  held items that `item` of a move, a copy and the Trash takes, also on FAT and exFAT. When a volume is
  closing: begin nothing new, close watchers and handles, leave a running copy alone, and once the last
  call there has answered

  ```ts
  await releaseHeld(stickDirectory);
  await stickDirectory.close();
  ```

- **Act, if the app words `invalidName`** (T2037): on a FAT or exFAT disk a name with `:` and the like
  now answers `invalidName` with `reason: "fileSystem"`. Say to the person something like "This disk
  doesn't allow : in names" rather than that the name is empty or has a `/`. Before, it said
  `unsupported` or `failed`. `createFolder` works on such a disk too, and `renameWithoutReplacing`
  changes the case of a name there (README, for `leftAs`).
- **Note: the shapes of Chinese, Japanese and Korean characters follow the list of languages the person
  reads** (T2093; [README](../packages/intl/README.md)). An app has nothing to do. Its words follow the
  person's language as before.
- **Act: `LiveDb.openState`, for an app's window state, saved on a full disk too** (T2063, D554). It is
  ready for use: the fault that could remove a database another program had made is repaired, and no file
  is removed any more. Which state belongs there: what may be lost with the machine (windows, open folders, panel
  sizes). Settings and drafts do not: they stay in `data/`, with their history.
  - It answers `{ db, path, isNew }`, or `{ reason }`: `noFolder`, `noRoom` or `inUse`. An app goes on
    with its state in memory.
  - `isDiskFull(error)` says that a write failed because the disk is full, of any of our databases.
  - `appFolders()` has a fourth folder, `reserved`: a stand-in of `AppFolders` needs the field.
  - The rules: [app-structure.md](app-structure.md), "The app's small state".
- **Note: the key for shortcuts can be kept, and nothing follows it yet** (T1796, D257). `keyboard.settings` in
  `@rouge-kit/system` reads and writes it ([README](../packages/system/README.md#keyboardsettings)); apps and the
  desktop go on with Command until the next step.
- **New: what the computer plays, as four levels, and a source read only some of the time**
  (T1614). `useSystemValue(sound.levels)` gives four numbers from 0 to 1, low to high, some twenty
  times a second; the sound is recorded for as long as something watches. `useSystemValue` now takes
  `undefined` for "nothing to watch now" and answers `unknown`. Nothing to change.
- **Note: a window's title uses the free room of a narrow window before it is cut.** In `WindowFrame`
  without a toolbar it stays centered while it fits so, then moves toward the end away from the
  controls, and only then fades. Long titles in narrow windows show more, and one that fits is no
  longer faded a few points early. The desktop's frames follow the same rule. `WindowTitleRow` is
  that rule as a component.
- **Note: what is switched off while it has the keyboard keeps it** (T1886). A field, a button, a
  switch, a select or any other control that an app disables while the person is on it (a form being
  sent) keeps the keyboard and takes nothing: what is typed on goes to no other field, button,
  default button or window shortcut; Escape, Tab and Command or Control keys work as usual. An app
  no longer has to move the focus somewhere harmless, or swallow keys, while it is busy
  ([protocol.md](protocol.md#switched-off)).
- **Act: a chosen menu row blinks, and its choice runs a frame later (T1592).** Menus, context
  menus, the menu bar's menus and selects. `onAction` and `onValueChange` now run a frame after the
  press or the key (50 ms at most), not in the same turn: a test that reads the result waits for
  it. The menu leaves the tree with the choice, as before. New utilities: `exit-delay-*`,
  `loop-blink`.
- **New: a sidebar's rows and actions can be told apart by ear** (T2038, T2046). `SidebarAction.label` also
  takes a function of the row's item, so that disks that share one Eject action are not all "Eject Disk".
  `SidebarItem.badgeLabel` says what the badge says, as on `ListItem`: the row is then named "label,
  badgeLabel", and so is its disclosure button ("Collapse Atlas 7, Disk 2"). The action's name is yours:

  ```tsx
  const disk: SidebarItem = { id: "usb", label: "Atlas 7", badge: "Disk 2", badgeLabel: t`Disk 2` };
  const actions: SidebarAction[] = [{ id: "eject", icon: eject, label: (item) => t`Eject ${item.label}, ${item.badgeLabel}` }];
  ```

  The function is called for the rows that offer the action. Without these an app is as before, counts
  included, and nothing looks different.
- **New: an app may carry one compiled program of its own** (T2067; [app-helper.md](app-helper.md)). It declares
  `kit.helper`, finds the program with `appHelper()` of `@rouge-kit/system`, and starts it by the rule on that page.
  `kit-react package` takes it with `--helper` and `--helper-licenses`, and refuses any other. The launcher
  passes the path, so an installed app needs the framework of this change or a later one.
- **Act, if the log says so: an inline `style` key that nobody knows** (`top`, `left`, `inset`) was
  and is ignored. In development the log now names it, once for each kind of element, with the
  element's `testID` when it has one. An element placed out of flow takes `abs`, not `top`.
- **Note: a scroll view or list keeps its place by its `testID`**, also when it is built anew under
  it: how new content starts at the top is in [lists.md](lists.md#the-place-is-kept-by-testid).
- **New, for the setup program only. `useFirstAccount` says after a start again that a key was shown before**
  (T1817; [README](../packages/system/README.md#the-first-account-for-the-setup-program)). The first `ready` then has
  `before` with `undone`, as in the same visit, so a page that shows `undone` needs no change. It is kept in an empty
  file, `key-shown`, in the setup's folder: leave it there when you clear your own answers. `isKeyShownBefore` in
  `fakeFirstAccount` shows it on the canvas.
- **Act** (T2014): `apps/canvas/dev/snapshot-mac` no longer compiles the native module unasked. Where no kept module matches, it names the files that differ and ends; `snapshot-mac --build` compiles one.
- **New: the computer's accounts, in `@rouge-kit/system` (T1830).** `useSystemValue(accounts.list)`
  gives the reader's own account, the others, whether the list is whole and what may be done with
  each. `unknown` and `noService` show no row. `startFakeAccounts` (`@rouge-kit/system/testing`)
  stands in for the service in tests.
- **New: `accountsService` asks for the other changes of an account** (T1830): `change` (name,
  language, keyboard; no password), and `remove`, `setAdministrator` and `add` for an administrator.
  Every call, `setPassword` and `removeOwn` included, now ends only once `accounts.list` has been read
  again (or after two seconds of reading), so an app needs no reading of its own after one
  ([the package](../packages/system/README.md), "Changing an account").
- **Note: emoji are larger in small text, as on the Mac** (T131; the owner, 2026-12-27: "As close as
  possible to Mac size is what we're aiming for."). 1.25 em up to 16 pt, half a point more for each point
  of text above that, one em from 24 pt; monospace text keeps one em. The line, the caret and the selection
  are as before, and an emoji takes the room it is drawn in: a label with emoji is a little wider. Nothing
  to change. Emoji pictures are also scaled down with a sharper filter.
- **New: the computer's networks, in `@rouge-kit/system` (T1897).** `useSystemValue(network.state)`
  says how things are (Wi-Fi on, the network joined, the internet, the cable); `useNearbyNetworks()`
  lists what is near by, and the computer looks only while a component that calls it is on screen;
  `network.join(seen)`, `network.leave()` and `network.setWifi(isOn)` end as done, needsPassword,
  notJoined, refused, unavailable or notKnown. Draw the state, never what a call said. No password
  passes through TypeScript: the field that sends one is still to come (T1825). The names of networks
  say where the computer is: log none. `startFakeNetwork` (`@rouge-kit/system/testing`) stands in for
  the service in tests; a canvas entry fakes the controller. Saved networks and the sign-in check come
  later.
- **New: an app can be translated** (T1921). `kit-react intl extract | check | add | todo` makes
  and checks `locales/<language>.json`; `kit.languages` in `package.json` says what the app ships
  in; `KIT_LANG` tries any language there is a file for. German and Korean drafts are there for the
  library and Files ([making-an-app.md](making-an-app.md), "Languages").
- **Act, when an app declares a language: install the bundle's translations.** `kit-react build`
  writes `dist/app.locales/` beside `dist/app.mjs`; whatever copies the bundle copies that too.
- **Note: Han characters follow the person** (T1921). An app that is in none of Japanese, Chinese
  and Korean tells the text engine the first of those the person has, so their file names keep
  their forms. Nothing to change in an app.
- **New. `Spinner`** (T1609): the one spinner for something whose length is not known. `<Spinner />`
  is 16 pt in the color of the text around it; `size` is 12, 16, 20 or 32, `tone="accent"` draws it
  in the accent, and `label` is what a screen reader says (default "Loading"). It shows after 0.3 s
  by itself: an app keeps no timer for that. Draw it in place of a turning icon (`animate-spin`).
- **Note: large controls write at 13 pt, not 14** (T1601; the owner, 2026-12-27: "Go for 13 everywhere
  then."). This is every control of size `large`: in a window's toolbar, in a dialog (its description
  too), a large search field wherever it is, and large lists, tables and menus. Heights (28 pt), icons
  and boxes are as before; labels are narrower, a line is 16 pt instead of 17 (a large text area is a
  point shorter a line). Nothing to change; a width or height written by hand around a large control's
  text may now be generous. Pictures of dialogs and toolbars differ for this reason.
- **Note. The material is a little grayer and more solid, and a window's own shadow no longer shows through
  it** (T1604, T490). `bg-material` is `#f2f2f2` at 84% in light and `#1b1b1b` at 85% in dark; it was white at 80%
  and `#1e1e1e` at 76%. The blur, its saturation and the wallpaper's tint are the same.
  - An app that uses `bg-material` with `backdrop-material`, `WindowFrame` or a menu gets it with nothing to change.
    One that wrote the old numbers itself should use the token.
  - The canvas painted a drawn window's shadow under its material, a gray veil that the desktop never had. It is
    gone, so the canvas shows what the desktop shows.
  - Where nothing can be blurred behind a menu, its light form is `#f4f4f4`, which was white. The dark one and
    `chrome` are the same as before.

## 2026-12-26

- **New. `apps.names` says when its list is whole: `isWhole`** (T1832;
  [README](../packages/system/README.md#appsnames)). The first value has the image's apps alone, and nothing
  said so. Before you take an app for removed because it is not in the list, look that it is true. A fake that
  makes a whole `AppNames` by hand gives it too: `isWhole: true`.
- **Note. The notifications of apps come to the desktop** (T1832): `takeAppNotices` of `@rouge-kit/system`
  is for the desktop's program alone. An app sends its own through the portal; a call for it in the framework
  comes later.
- **New. An app asks for a password and never has it: `PasswordInput`, with `usePassword()` of
  `@rouge-kit/react`** (D248, T1825; [protocol.md](protocol.md), "Passwords"). The handle says whether
  something was typed (`isEmpty`) and whether two fields hold the same (`usePassword({ repeats })`,
  `isSame`); `clear()` empties the field and `focus()` gives it the keyboard. Of the keys pressed in it
  the app hears Return, Escape, Tab and those with Command or Control. It is emptied when it leaves and
  after five minutes without a key (`onExpire`: empty what belongs with it). One field for one handle, and
  for good: a field for another is another element, with a `key`.
- **New. `accountsService` of `@rouge-kit/system` changes one's own password (`setPassword`) and removes one's
  own account (`removeOwn`)** (T1825, T1813; [the package](../packages/system/README.md), "A call that takes a
  password"). It is given the handles, and the text goes from the field into the call. It ends as `done`,
  `refused` with a reason, or `notKnown`, and has no time limit. Call in the turn of the press, and keep the
  fields and the button off while the call runs. A new password goes out only with a field there that repeats it.
  The service does not have these calls yet: go by `may` in the accounts' file, and offer nothing that it does not
  name.
- **Note: a short click shows.** `Button`, `IconButton`, joined buttons and `Pressable` are drawn
  pressed for at least 0.08 s from the press, however soon the pointer, Space or Return is let
  go. `onPress` runs when it did. A `Pressable` that shows its click another way takes
  `hasPressHold={false}`; an element of your own made with `usePressable` asks with
  `hasPressHold: true`.
- **Note: a name too long for its place fades at its end, where it had an ellipsis** (T1626; the
  owner: "I'm good to fade both."). It is the library's look, nothing to pass or change:
  - a `List`'s title and the line under it, a `Sidebar`'s names and section titles, a `Table`'s text
    cells and column titles, a window's title and a toolbar's, a dialog's title, the labels of a
    `Button`, a `Select`, a `SegmentedControl` and a `CrossFade`, and `<Text $truncate>`.
  - A file name keeps both ends: `titleCut="middle"` on a `List`, `cut: "middle"` on a column, as
    before. Numbers (`isNumeric`) keep their ellipsis.
  - Words of your own that are a name: write `truncate-fade` where you wrote `truncate`.
- **Act, when a name can be edited in a row of your `Table`: a refused name has its reason under the
  field, `edit={{ …, error }}`, in the place of `isInvalid`** (T887). Give the words, "Name already in
  use.", and show them nowhere else.
  - The field gets a red border and a red ring. The reason is drawn under it with a warning sign, over
    the rows below, or above it on the last rows. No row moves, and a press goes through it to the row.
  - The table says it to a screen reader, once for each refusal: take away a status of your own.
  - It stays as long as you give it. Take it away in `onChange`, since only the app knows which name can
    be used, and in `onCancel`. While the edited row is scrolled out of view the reason hides with it.
- **Act: `text-tertiary`, `text-tertiary-solid` and `text-placeholder` are gone** (T862, D250; the
  owner: "Yes to all the proposed."). A class that names one is refused at build, as an unknown class. Write:
  - `text-secondary` for all of it: a count, a date, a section's title, an empty list's words, a
    placeholder. `<Text $tone="tertiary">` and `<AnimatedNumber tone="tertiary">` become `"secondary"`.
  - `text-disabled` for words alone that cannot be used. A control, a row of a `List`, a `Table` or
    a `Sidebar` and a menu's item have `isDisabled`, and need no color from you.
- **Note: the desktop draws a window's coming and going, for every app** (T1116, D229). A window fades in
  as it grows from 96% of its size, in a quarter of a second, and fades out the other way when it closes.
  With reduced motion it only fades.
  - An app does nothing for it, and does not animate its own window as it opens or closes: the two would
    be seen on top of each other.
  - A window takes the pointer and the keyboard from its first frame. Have the content ready in that
    frame: what comes later is seen to change on the way.
  - A full-screen window comes and goes at once.
- **Note: what cannot be used fades the same in light and dark** (T862): `opacity-disabled` is 40% in
  both; it was 65% in dark. A disabled row fades whole, its icon, count and date with its name.
  What each text color is for is in [design/tokens.md](../design/tokens.md), "Text".
- **Note: in a window behind another, a sidebar's names and icons are in the second gray** (T862), as
  the window's title is. `Sidebar` does it; nothing to change.
- **New: `text-secondary-material`** (T862): the second gray on the see-through material, 68% white in
  dark where `text-secondary` is 58%. `Sidebar`, `List`, `ToolbarTitle`, `SegmentedControl`, the light
  `TextInput` and the menus take it by themselves. An app writes it only for words of its own drawn
  straight on a window's bar or sidebar in the unified layout.
- **Act: no words in the accent, and no text color without a name** (T862; the owner: "I don't think
  we should use the accent as text for now. Let's go with black/white."). An action's words are
  `text-primary`, an icon or a mark may keep `text-accent`. The components' tests now read the
  apps' sources too (`packages/components/test/text-colors.test.mjs`): `text-white`, `text-[#828282]`
  and `text-primary/60` are refused. A color that must have none is listed there, with its reason.
- **Note. A row of a menu is described by the heading over it** (T1912; [component-style.md](component-style.md),
  "Names and descriptions"). Nothing to write: a screen reader now says "Force Quit, Photos is not
  answering" where a `Menu`, a `ContextMenu` or a menu of a `MenuBar` has `{ group: "Photos is not answering" }` over
  that row. Before, the heading was drawn and told to nobody, and two rows of one name sounded the same.
  - A section ends at the next `group` or at a `separator`. A row that belongs to no heading but follows
    a section needs a separator before it.

- **Note: after a sign-in, apps that were open are started again with no press** (T1806, D242).
  An app may now be started by the desktop with nobody pressing anything: it gets `restore` for the
  windows that wait, its window comes up behind what the person does, and it must not count on a
  press. An app that already runs, as Files does from the sign-in on, is asked once more on the bus
  where it is still listed, and gets `restore` then. Such a call is never an `activate` of an app
  that is there: with nothing left to restore it hears nothing. `startApp` takes two new options for such
  callers, `isWithoutPress` and `isAlreadyRunning`.

- **Note. A change whose end nobody heard is `unknown` in every family, never `unavailable`** (T1809). From
  `useSystemWrite`, `forceQuit` and `write`, `unavailable` now proves that nothing was sent. `unknown` comes when
  a helper goes with a write under way, when the sound's tool or a player does not answer, when the service
  manager goes after it was asked to end an app, and when brightness is sent and its answer is lost. A `switch`
  over every kind of `refusal` or result needs the case; an app that offers "try again" on `unavailable` alone
  is now right to.
- **New. A kind's name says which language it is in: `KindApps.nameLanguage`** of `@rouge-kit/apps` (T1858;
  [README](../packages/apps/README.md#kinds-of-file)). Settings' search: lower-case each row's name and the query
  by that language, not by the interface's.
- **New. Setup and Settings can read and change what the computer remembers: `computer.keyboard`,
  `computer.language` and `computer.timeZone` in `@rouge-kit/system`** (T1780;
  [README](../packages/system/README.md#what-the-computer-remembers), with the controller and a stand-in for
  tests). Each is what is in force and what is kept on the disk. A write is done only once it is on the disk.
  `useSystemWrite`'s `refusal` has two more kinds for these, `notKept` and `unknown`: a `switch` over every
  kind needs them.
- **New. `copyWithoutReplacing` of `@rouge-kit/fs` takes a file that is already open as its source**
  (T1865; [README](../packages/fs/README.md#copying-a-file-that-is-already-open)). Open with
  `openRegularFile`, ask what you have to ask, then copy the open file: no name is looked up again.
- **New. `power.battery` says how low the battery is by the power service's own word: `warning`**
  (`none`, `low`, `critical`, `action`; T1781). Code that makes a whole `Battery` by hand (a canvas
  entry's fake) gives it too: `warning: "none"`.
- **New. `notices.session` of `@rouge-kit/system`** (T1781): what is said to a session at its start
  (the last changes before a power cut may be missing). For the desktop.
- **Act, when an app or its test asks which key is Command. On our desktop the logo key is Command**
  (T1796; [commands.md](commands.md#the-platforms)). `Mod` shortcuts, the fields' Copy, Cut, Paste,
  Select All and Undo, and a click that adds a row to a selection take the logo key there, and a
  shortcut is written with the Mac's signs. Control no longer copies or runs a `Mod` command there.
  Under another desktop nothing changes. Ask `currentPlatform()` of `@rouge-kit/commands` or
  `isCommandLogo()` of `@rouge-kit/react`, not `process.platform`; a test sets `isCommandLogo` on the
  host it records with, as `apps/files/test/filesTable.test.mjs` does.
- **Note. A letter pressed with the logo key types nothing in a field, under any desktop** (T1796).
  Before, it replaced the selected text with that letter (Control-Z brought the text back).
- **Note. Fix: a system service that refuses a caller before reading its call is now heard** (T1859): the
  result is its error (`NotAllowed`), not `unknown`; one that closes so and says nothing is `notSent`.
- **New, for the setup program only. The first account of a new computer: `useFirstAccount` in
  `@rouge-kit/system/first-account`** (T1817;
  [README](../packages/system/README.md#the-first-account-for-the-setup-program), and
  [its page](proposals/first-account.md) with an example and every way it can end). One operation from the password
  to the signed-in person. Its state holds the moves that are possible there, and `isSlow` when the account or the
  sign-in has taken a minute.
  - `fakeFirstAccount` in `@rouge-kit/system/first-account/testing` runs the same operation with the answers you
    list: `fake(useAccountSetup, setup.useFirstAccount)` on a canvas entry. A name or a language of a wrong form is
    refused there as the service refuses it.
  - The sign-in at its end is not in the image yet.
- **Act, when an app brings something of others with it. Everything whose notice the product has to show
  is on one list, `settings-notices.toml` at the repository's root** (T1595; [notices.md](notices.md)). A
  font, a picture, data or a tool that you add gets its entry in the same change. A package from npm is
  read from the root's lock file and needs none. The check `kit/tests/ci/notices.py` fails without it.
- **Note. A `Menu` opened by Space has its first item chosen** (T1756), the first that can be, so that
  Return takes it at once; so does one a screen reader opens. A press of the pointer chooses none, as
  before. It holds in a window and in a shell surface that has the keyboard. Return on a menu's
  trigger is still the window's default button's, and the arrows do not open a menu.
- **New. Settings can read and change what a person said an app may do: `answersService` in
  `@rouge-kit/system`** (T1744; [README](../packages/system/README.md#calling-a-service-of-the-systems),
  with the switch as an example). Today one thing, notifications. Read it in a controller.
  - `read(app?)` gives the apps and a `revision`, or says that there is no service (`noService`, which is
    never "not allowed") or that it was not read.
  - `save(app, answers, { revision })` ends as `kept` (show what it gives, not what was pressed),
    `refused` with a reason, or `notKnown`. `changed` is that something, of any app, changed since your
    read: read again, show it, and let the person press again. Never save again by itself.
  - Nothing tells of a change yet: read again when your window becomes active, and after each save.
  - `@rouge-kit/system/testing` has `startFakeAnswers` for tests and `fakeAnswers` for a canvas entry.
  - The system's service is not in the image yet: until it is, every read is `noService`.
- **Act. A catalogue is a source's only when its `sourceMark` says so** (T1765). `list`'s sources have
  `catalogue.sourceMark`: the catalogue is the source's only if it and the source's `mark` are both values
  and equal; anything else is "not this source's", and nothing from it is shown until a `refresh` works.
  `look` answers `name`, `developer` and `version` with `no-catalogue` then
  ([os/docs/apps-service.md](../../os/docs/apps-service.md), "Results that are kept").
- **New. An app that keeps a row for each window can learn which rows may go: `forgottenWindows(ids)`** (T1771;
  [app-structure.md](app-structure.md#windows-that-are-forgotten), with the function to copy). It gives those of the
  `ids` that the desktop will never ask for in a `restore` again. `undefined` is "nobody knows": let nothing go, and
  ask at the next start. On our desktop only.
- **Note. Updates by themselves wait for an open app** (T1642). `appsService.list` can show an app with
  `hasUpdate` and `isRunning` and no job for it: the service updates it once it is closed, or nobody uses the
  computer. `update` on a person's press still goes ahead at once. Nothing new in the interface
  ([os/docs/apps-service.md](../../os/docs/apps-service.md), "Updates by themselves").
- **New. An app that keeps what it read of the sources knows offline whether it still holds** (T1707).
  `list`'s sources have `mark` (which source it is) and `catalogue.mark` (which catalogue), and `list` and
  `watch` have `sourcesMark`, one over all. All are `Given`s: compare the values. Keep a source's results
  while it is on and its marks and `branch` are as saved; where a mark is missing, hold them back until it
  is read again
  ([os/docs/apps-service.md](../../os/docs/apps-service.md), "Results that are kept").
- **New. An app that keeps `appsService.list` hears when to read it again** (T1448, T1527). `list` and
  `watch` both have `openMark`, a mark of the builds that are open now: when `watch` says another one than
  your `list`'s, read `list` again. It is a `Given`: compare the values, never the objects. Compare the two at each
  word of `watch` and when a `list` comes back, holding back only where your `list` had no mark, and never
  let an older `list` replace a newer one. When `watch`'s is missing, keep what you have
  ([os/docs/apps-service.md](../../os/docs/apps-service.md), "When an open app ends or starts").
- **New. The clock opens the Control Center** (T1732), where the compositor can make room for it:
  volume, brightness, the battery, Dark Mode and Accessibility. No app has anything to change.
  `@rouge-kit/system` gains `brightness.display`, the built-in screen's light (`{ level }`, 0 to 1).
- **New. Dark Mode, contrast, motion and the accent can be read and changed** (T1732): `appearance.settings`
  of `@rouge-kit/system`, with `useSystemValue` and `useSystemWrite`, one key a write
  (`{ colorScheme: "dark" }`; `undefined` is the default again). An app follows a change as before, by
  itself: this is for a screen that shows or sets the choice, as Settings does. `noService` in a sandbox
  and on a Mac.
- **New. After a restart an app is told which windows to bring back** (T426, T1509; [app-structure.md](app-structure.md),
  "Launches"): a fifth kind of `Launch`, `{ kind: "restore", windows }`, the app's first one. On our desktop only.
  - **Act, in an app that keeps a row for each open window:** show for `restore` the rows that `windows` names, and
    render no `<Window>` before the first launch. An `id` holds from a window's first render, so a window shown at
    the start and then given a row's `id` is a new one to the desktop.
  - **Act, if a handler of `onLaunch` takes everything that is not `open` for `activate`:** name `restore`.
  - An app with one window that renders it from its start changes nothing.
  - To use it: build the native module again.
- **New. In another app's Open dialog the person can choose whether that app may save or only read** (T1718). A request
  has `access` where there is a choice, and an answer says what the person left it at. Name `access` in `serves` once your
  dialog draws it; until then nothing changes. For Files alone ([packages/apps/README.md](../packages/apps/README.md),
  "Dialogs for other apps").
- **New. `pinChoice` answers `notAllowed` for a folder that no app is given** (T1718): Home as a whole, a hidden folder
  in it, and what is neither in Home nor on a disk that was put in. Say so in the dialog, which is still open.
- **New. `presentedIn(windowId, { signal })` tells whether one window has shown a change** (T1713), as
  `{ isShown }`. Use it in place of `notifyOnNextCommit` in an app of several windows, where that one is
  answered by whichever draws first ([app-structure.md](app-structure.md), "Several windows").
- **Act, an app of several windows. The `id` that `onLaunch` answers with means the window that has it at that
  moment** (T1715). If that one closes before it could come forward, none does; until now another window that
  had taken the `id` came forward for it. A handler that waits for something and finds its window gone returns
  `false` ([app-structure.md](app-structure.md), "Launches").
- **Note. In a table, a row's icon stands under the start of its column's heading** (T1671). It was 3 pt
  further in, and the names now start 2 pt earlier, 42 pt from the table's edge instead of 44. Nothing to
  change in an app, unless it places something of its own over the first column by numbers.
- **Act, only where another process opens your app's database. `LiveDb.open` opens it for one process**
  (T1694). On a full disk the first write ended the whole app; now it throws "database or disk is full" and
  the app goes on. Another process is refused with "database is locked". What to change:
  - A database that another process opens too: `LiveDb.open(path, { isShared: true })`.
  - Nothing else in the app opens the file, not even to read or copy it. `VACUUM INTO` writes a copy.
  - A check that reads it while the app runs copies the log and the database first.
  - The rules and the reasons: [app-structure.md](app-structure.md), "The app's database".
- **Note. A commit of another connection is no longer missed when a write of the app's own comes right after
  it** (T1699). The queries that read it are run again with that write.
- **Note. A field that takes the place of the focused control gets the focus it asks for** (T1629).
  `shouldAutoFocus` now counts a control that the same change removes as no focus at all, so a panel
  that turns into another one needs no `native.focus` in an effect. A control that stays keeps the
  focus, and a focus the app moves in that change still wins.
- **Note. What is brought into view keeps the content's padding in sight** (T1628). `native.reveal`,
  the keys moving a selection and the focus moving now stop as far from a scroll view's edges as the
  padding of the view, plus that of the one box that holds its content, so a padded list's first and
  last rows are no longer flush with the edge. It is one number for every edge: a row in the middle
  stops that far from the edge too. A view that was made larger or given a margin to get this can
  drop it.

- **Note. A link that wraps has one focus ring** (T284). The keyboard focus, hover and press rings of a
  `Link` over several lines are one outline around the lines, with round corners, instead of a ring a line.
  Where two lines do not overlap sideways, each keeps its own. Nothing to change in an app.
- **New. A package can keep its canvas entries out of the canvas's own list** (T1654): `"isListedInCanvas": false`
  in its package.json's `kit` block, for entries that are not there to be browsed (screenshots for the
  website). Naming the package's folder to `kit-canvas`, `snapshot` or `list` shows them, and a task's focused
  preview finds them by title.

- **New. `ProgressBar`** (T804): `<ProgressBar label={t`Copying 3 items`} value={share} />`, with `share` from 0 to
  1, or `undefined` while the total is not known. The fill moves evenly from each share to the next by itself, so
  give it the measured share each time you have one, once a second is enough; do not animate or smooth it in the app.
- **New. The role `progressbar`** (T804): for an element of your own that shows how far something is, with its
  `range`. Without a range assistive technology is told that the share is not known. `ProgressBar` has it.
- **New. `linear` on a slide loop** (T804): `loop: { k: "slide", p, to, linear: true }` in a `style` sweeps at one
  speed; without it the sweep eases in and out, as before.
- **New. Show in Files** (T1041; [@rouge-kit/apps](../packages/apps/README.md#show-in-files)):
  `showInFiles` asks Files to show one measured item and says whether it did; `serveShowRequests` is Files' side,
  with `turn.comeForward(id?)`, which returns `false` once nobody waits for the answer.
  - **For Files:** the visit, as the README has it. Until then an asker hears `noAnswer`.
  - **For Settings:** take both identities before and after the size, and offer the button only with both.
- **Note. Control-Command-Q locks the screen on our desktop** (T1516; Ctrl+Super+Q), so no app is sent it, nor any
  key that is typed at the lock.
- **Note. On our desktop an app gets what is copied only right after a press in it** (the owner; T781). A
  field's Paste is as before: by the keys, from the menu bar and from a context menu. An app that reads what
  is copied at another time (at its start, as it comes to the front, on a timer) gets it empty, with no
  error. So read it where a key press or a click is handled. The rule is in the compositor's
  [README](../../desktop/compositor/README.md), "Security notes".
- **New. The standard entrance and exit have names, without a blur and with one** (T1596;
  [motion.md](motion.md), "The standard entrance and exit"). Use them for anything of yours that
  appears or leaves:

  ```tsx
  const Popover = tiwi.view`
    enter-standard
    exit-standard
  `;

  const Notice = tiwi.view`
    enter-standard-blur
    exit-standard-blur
  `;
  ```

  In over 0.25 s from 96% of the size, out over 0.2 s; the blur is by the element's size. The same
  classes work in `tiwi!`. The movement is the one of `enter-scale exit-scale`, which stay. The
  library's popover and menus, and the desktop's notices, take the names; nothing moves differently.
  - Both ways take the same one: with one of the two on `-blur`, both blur.
  - On an element with a spring of its own (`motion-resize`) they play on that spring. Put the spring
    on the box around it.
- **Note. An entrance or an exit put together by hand fails the checks** (T1596), as a curve of its
  own does: any `enter-*`, `exit-*` or `blur-fade` in an app's style that is not one of the names
  above. No app has one today. A design that needs one is listed with its reason in
  `packages/components/test/motion-one-offs.test.mjs`.
- **New. `Dialog` has a second choice** (T1664): `alternate={{ label, isDisabled, onPress }}`, the type
  `DialogAlternate`. It stands at the left end of the buttons, or on a line of its own above Cancel and the
  default when the row is too narrow. Keep its label short, about what fits on one line in German: a longer one
  is cut. Pass `undefined` where there is no such choice. For two answers to one
  question ("Open Once" and "Always Open") in place of a checkbox; there is no fourth button. A dialog
  without it looks and behaves as before.
- **Note. An app of the image has its icon there** (T869). `kit-react service-files` writes `Icon=<id>` in the
  app's desktop entry and the drawing that `kit.icon` names at `icons/hicolor/scalable/apps/<id>.svg`, as
  `kit-react package` does for a Flatpak: a fourth file, which the app's element installs. A `kit.icon` that
  is not there, or no square SVG, is now refused there too, with the file's name. An app with no `kit.icon`
  gets three files, as before.
  - **For one of our own apps** the drawing is a copy of `kit/design/app-icons/<id>.svg`, where it is changed; a
    test fails while the two differ. Files has its own now, in place of the template's placeholder.
- **Note.** On Linux, an app whose window is in front now asks for a fast core for its drawing and
  JavaScript threads, and gives it back when it is not ([threads.md](threads.md), "A fast core";
  T1586). Nothing to change in an app.
- **New: `Section` and `SectionRow`**, the titled group of rows that Settings' Storage page draws
  (T1589). Use them for settings and forms in place of a group of your own:

  ```tsx
  <Section title={t`Network`} note={t`Known networks are joined by themselves.`}>
    <SectionRow label={t`Wi-Fi`} isLabelOfControl>
      <Switch label={t`Wi-Fi`} isChecked={isOn} onChange={setIsOn} size="small" />
    </SectionRow>
    <SectionRow label={t`Address`} value={address} />
    <SectionRow label={t`Show All`} spokenLabel={t`Show All Networks`} onPress={showAll} />
  </Section>
  ```

  `isLabelOfControl` says that the control has the row's label as its name, so that it is read once.
  A component of yours that returns several rows returns them in `<SectionRows>`, or they have no
  lines between them. Leave an absent row out where the section is written, not inside a component.
  `Pressable` also has a `description` and, for previews, `forceState`.
- **Note. A `List` and a `Table` draw their selection in the accent while they have the keyboard focus**
  (T642), and in gray without it: `look="accent"` is now their default, where it was `"fill"`. The accent
  says where the keyboard is, as the focus ring does on other controls, so a selected row draws no ring of
  its own. A `look` an app names stays as it is, and a `Sidebar` keeps its gray. An app that named
  `"accent"` may drop it.
- **Note. A picture in a table's row has a small corner and a thin line at its own shape** (T642). The
  column's `pictureLook`, which was there only to compare, is gone.
- **New. The speaker for a volume: `volumeLevel(level, isMuted)`** of `@rouge-kit/icons` (T619), the level
  from 0 to 1: crossed out when muted or silent, one wave, two waves, as the desktop's overlay shows it.
  `volume1` and `volumeX` have filled twins now, so all three can be drawn with `isFilled`.

## 2026-12-25

- **Note. A `<VirtualList>` row renders again only when its item, its place or `renderRow` changes**
  (T1576). Scrolling renders only the rows that come in, and a tall window no longer waits for rows or
  asks without end. An app that changes what a row shows without a new item or a new `renderRow`
  (an item changed in place, a value read from outside React) now sees the old row: give a new item,
  or make `renderRow` with what it reads (`useCallback` with those values). Keep `renderRow` the same
  function otherwise, so that a render of the list's parent does not render every row
  ([lists.md](lists.md)).
- **Note. A test can read which presented frame first showed which rows** (T1441). `KIT_FIRST_ROWS=FILE`
  writes a window's first frames with the rows each drew and when it reached the screen, for a check that times
  a start and has to know that the listing was right. For generated folders only. How to read it:
  [backend.md](backend.md), "Which frame first showed the rows".
- **New**: `cursor-*` classes name the pointer's shape over any element (`cursor-grab`,
  `cursor-col-resize`, `cursor-crosshair` ...), by CSS's names, under `disabled:`, `dark:` and the
  other conditions; an element inside takes it unless it names its own. What each system lacks:
  `packages/style/README.md`, "Pointer shapes". Controls keep the arrow (T100).
- **Act**: the `cursor` prop and the `Cursor` type of `@rouge-kit/react` are gone. Write the class
  (`cursor="col-resize"` is `cursor-col-resize`).
- **Note**: `cursor-default` used to do nothing and now gives the arrow, also over what inherits
  another shape; on a text field it takes the I-beam away.

## 2026-12-24

- **Note. Escape while something is dragged is the desktop's** (T1523). A drag of files, text or a picture
  from one window to another ends with it, and nothing is dropped. The app that began the drag hears that it was
  canceled, as before, and no app gets the key. A `Draggable` inside a window is not such a drag: nothing changes
  there.

- **Note. A picture of ready pixels costs one frame less** (T1506). An `Image` with `{ pixels }` (every
  `AppIcon`) that is fitted to its box no longer makes the window draw a second time when it comes or moves.
  And one sized by its insets (`absolute inset-0`) is no longer said to have no size of its own.

- **New. A shell surface tells when it gets the keyboard and loses it** (T1504): `addWindowSignalListener`
  with the surface (`SurfaceContext`) hears `focus` and `blur`, as for a window. The word comes the same way as
  typed letters, so after them; the compositor's feed does not.

- **New. An install says which other source it waits for** (T1309). In `appsService.watch`, a job that is
  `preparing` has `waitsFor`: the name of the source that is asked for the framework the app needs, as the
  app's own does not have it; `undefined` while no other is asked. Its name as a person reads it is in
  `appsService.list`'s `sources`, as for `source`.
- **New. A window that is opened again is where it was** (T426, T423; [app-structure.md](app-structure.md), "A
  window that is opened again is where it was"). The desktop keeps its place, its size, and whether it was
  maximized, over a restart too. An app with one window has it with nothing to write.
  - **Act, in an app of several windows:** each `<Window>` has its `id` from its first render on, the same one the
    next time, and random: never a path or a title, which the desktop would then have in a file.
  - **Act, if such an app drops a window's row as it closes:** the next window has a new `id` then, and is placed
    as new. The desktop keeps the place of a closed window too, so let the first window that opens while none is
    there have the `id` of the one closed last. Files does not do so yet (T1490).
  - **Act:** a window that belongs to a moment (a chooser, a Quick Look, a transfer) says
    `isRestorable={false}`, new. It then opens as a new one each time. One with a `parent` always does.
  - The size it had goes over `initialSize`, so an app that keeps a size (`onResizeEnd`) changes nothing: on a
    desktop that keeps none, its own counts as before.
  - **Act, for a window that opens at the size of what it shows** (`initialContentSize`, a picture's): without an `id`
    it would open at the size of the last one. It says `isRestorable={false}` too, as Preview does.
  - On our desktop only so far, for an app with a data folder. To use it: build the native module again.

- **New. Where the disk's space is: `storage.report` in `@rouge-kit/system`** (T1379;
  [packages/system/README.md](../packages/system/README.md#storagereport)). The person's own report, watched,
  with each figure whole, partial or missing, and an administrator's lines for the other accounts. `noService` is
  "no reading": drop what was shown. The system's service (T803) is not built yet, so every computer says that.

- **Note. A change made as the word comes that the one before is on the screen is shown one refresh sooner**
  (T1377), on a graphics card. An app that chains its changes with `notifyOnNextCommit` had half the screen's
  rate: the window drew the same picture twice. A window at rest draws less too. The renderer's pin moves: build
  the native module again.

- **Note. `trashed` and `restored` do not prove which item was moved** (T1357;
  [packages/fs/README.md](../packages/fs/README.md#what-the-two-moves-promise)). The code is as it was; the words
  promised too much. An item that takes the name between the comparison with `item` and the move is moved in its
  place. Nothing is ever replaced or deleted. An app that offers Undo compares what arrived first.

- **Act, for the base system and for whoever reads an app's entry; nothing to change in an app** (T1315). An
  installed app now opens when the program that asked has already ended (`gio launch`, a script).
  `kit-react service-files` writes `DBusActivatable=true` only for an app with `kit.opensWithin`, so a standard
  launcher runs the other apps' `Exec`. Our own launcher calls the bus by the new line `X-Rouge-OnBus=true`, in
  every entry, which the image's check of entries must know. An app with `kit.links` gets `--uris %U` in `Exec`
  (`kit-react start --uris`), and is given a link that way too. From the call to the window, such a launcher
  takes about 27 ms more when the app runs and 40 ms more when it does not; `startApp`, `openFile` and the dock
  are as before. **Known limit:** Files keeps `DBusActivatable=true`, so that a caller that waits still hears
  that a folder was not opened (D504); `gio launch` of its entry from a program that ends at once is still
  refused. Packaged (Flatpak) apps: nothing changes.

- **Note. `apps.running` counts every app's units** (T1371): one named with a launcher before the id
  (`app-shell-ID-12.scope`) or with a random part that is no number was in no total.

- **Note**: a name in Hebrew or Arabic now begins beside its icon: one line of right-to-left text
  that fits its box stands at the left, like the text around it, and `text-right` at the right. Its
  letters run as before. Wrapped text and text fields stand where they did (T1363).

- **New. Apps' icons that are there the first time they are shown** (T972;
  [proposals/app-icons.md](proposals/app-icons.md), section 7). `readAppIconsAhead(icons, side)` in
  `@rouge-kit/components` has the icons of many apps read while no icon that is shown is waited for, up to the
  16 MiB that are kept: call it in a controller, with all of them, and call what it returns to stop.
  `<AppIcon decodedSize={48} size={22} …>` draws the picture of a larger place that shows the same apps, so
  that each is decoded once. Nothing to change where neither is used.

- **Note.** Opening a file at the moment its app crashes starts the app again (T1304). `openFile`, `startApp` and a
  second start of the app could answer that it was not started, or that no answer came, when they came in the last
  moment of the crashed process. Nothing to change.

- **Note. The desktop's own programs find the person's Flatpak apps** (T1284). `startApp`, `openFile`, the list of
  apps for a file and saving a default app answered `appMissing`, or left the app out, in a program that the
  compositor starts (the launcher, the menu bar): it has no `XDG_DATA_DIRS`. They now find Flatpak's folders without
  it, by the rule that `apps.names` has. An app started by the session had them already; nothing to change.

- **Note. A selection a `List` or `Table` refuses leaves no trace** (T1217). With `selected` given, an
  `onSelectionChange` that throws leaves the selection, its cursor and its anchor as they were: the next
  Shift-press or Shift-arrow no longer takes in the refused row. The error goes on as before, so the Open of
  the same double press does not run. Nothing to change; an app needs no way around it.
- **Note.** A grid that an app builds itself (`role="grid"`, `role="row"`) puts each item in a box of
  `role="gridcell"`: a screen reader counts the columns by the cells, and says "0 columns" without them
  (the launcher's grid of apps, T1213).
- **New. A command's menu item can be destructive** (T468; [commands.md](commands.md), "Controls and
  menus"). `item(Delete, { isDestructive: true })` is drawn in the danger color, as a `Menu` entry with
  `isDestructive` is.

- **Note. An app on GTK 3 comes to the front too when a person starts it** (T1296). What
  `launchEnvironment()` gives now has the press's token under two names, as GTK 3 reads only the older one:
  pass on all of it, never one variable by its name. `startApp`, `openFile` and the rest do so themselves.

- **New. Open something after a check, without taking the keyboard from what came since** (T1198;
  [packages/apps/README.md](../packages/apps/README.md)). `const press = takePress()` in the press's handler,
  then `openFile(path, { press })` when the check is done; also `openFileWith`, `openFiles`, `startApp` and
  `openSettings`. Calls made at once stay as they are.

- **New. An app started from a window comes to the front** (T1191). `startApp`, `openFile`, `openFileWith`,
  `openFiles`, `openSettings` and `launchEnvironment()` now work for a press or key in an ordinary window as they do
  in a piece of the shell, and the desktop shows a new app as opening. Call them first thing in the handler. On
  macOS nothing changes.

- **New. An app may quit right after it asks for another** (T1230). `startApp`, `openFile` and the rest, followed by
  `quit()` or the last window's close, now go out: the window goes at once, and the process ends once they have
  been answered, 3 s at most. Before, they could be lost. Wait for the answer only to know it. An end by a signal
  (sign-out, restart, an update) does not wait.

- **New. `apps.runs` and `forceQuit` in `@rouge-kit/system`** (T662;
  [README](../packages/system/README.md#appsruns-and-forcequit)), for the desktop and the Task Manager:
  - `apps.runs` is each start of an app that is not over, and each that ended by itself: by a fault, or with a
    status.
  - `forceQuit(start)` ends one start, and never a later one of the same app. What had not been saved is lost,
    so it is for the person's own word alone.
  - `noService` in a Flatpak and on a Mac. No other app needs either.

- **New. Borders and corners take start and end** (T154). `border-s` and `border-e` (with widths,
  as `border-e-2`), `rounded-s`, `rounded-e`, `rounded-ss`, `rounded-se`, `rounded-es` and `rounded-ee`
  are accepted in TSX and in Rust; they were errors. As `ps-` and `pe-`, they are the left and right
  classes under another name, and a right-to-left element draws them on the other side.
  - Use them where the edge means start or end, such as the divider at the end of a pane. Keep
    `border-l` and `rounded-r` only where a side of the screen is meant.
  - A color for one side is still an error, at either end as at left and right.
- **Note. Work under way can be said around each save** (T1257;
  [app-structure.md](app-structure.md#work-under-way)). Work is on the login service's list only from its
  100th ms, so a short save never reaches the service, and a series of them uses one thread. A Quit asks as before.
- **New. The apps service: installing, updating, removing, jobs and the switch for updates** (T1254;
  [packages/system/README.md](../packages/system/README.md#calling-a-service-of-the-systems)). `appsService` has
  `watch`, `install`, `update`, `updateAll`, `remove`, `cancel` and `setUpdates`. An installed app has `builtAt`,
  `installedAt`, `installation`, `otherBranches`, `openBuilds` and `needsRestart`, and `installationsOf(app)` gives
  what `remove` takes. From a service that does not tell them, each is `not-known`, never "none".
  - **Act** only for code that handles every name of `AppsServiceError`, or that builds an `InstalledApp` by hand:
    there are new names and new fields.
- **Note. Icons are sharper on a display at scale 1** (T041; [icons-at-1x.md](icons-at-1x.md)). The
  `icon` element fits the stems of an icon of up to 16 pt to whole pixels there, outline and filled.
  A line on the icon's center, such as a plus, stays centered and soft.
  - Nothing changes at any other scale, and no icon changes its size or its place.
  - An app's pictures made at scale 1 change wherever they show such an icon.
  - An icon larger than 16 pt, or whose size is not a whole number of points, is drawn as before.
  - `KIT_ICON_FIT=0` in the app's environment draws icons as before, to compare. To use it: build the
    native module again.
- **Note. `onLoad` of a large picture comes when it is drawn, and the picture before it stays until then**
  (T1146; [images.md](images.md), "Off the frame's path"). A picture with a side over 512 pixels goes to
  the GPU after it is decoded. It was told as loaded before that, and could be missing from the next frames.
  - `onLoad` is later for such a picture, by 15 to 75 ms at 24 megapixels. Smaller pictures are as before.
  - An `<Image>` given another `source` shows the one before it until the new one can be drawn. It never shows
    its empty box in between, so an app needs no second `<Image>` or cover for that. To show the empty box
    at once, give the element another `key`.
  - Each picture still ends in one `onLoad` or one `onError`, unless it is replaced or taken away first.
  - A shot of the canvas, and a test that waits for the window to be idle, now has its large pictures. If one
    is still loading when the wait ends, inspect's `idle` says so with an error; it answered as idle before.
- **New. A press that was meant for something else confirms nothing: `mayConfirm()`, and `<Window onShown>`**
  (T949; [app-structure.md](app-structure.md), "A press that confirms").
  - `if (!mayConfirm()) return;` goes on the first line of what saves, opens, replaces, deletes or allows
    something, before anything is awaited. It is false for a press or a key that began in the first half second
    in which its window was on the screen or had the keyboard. The person presses again.
  - Ask it in a window that can open while the person is doing something else, a dialog for another app first of
    all. Cancel does not ask.
  - `onShown` is called once, as the first frame with that `<Window>`'s content is on the screen, also for one
    that takes over an open window.
  - Nothing changes in a function that does not ask. To use it: build the native module again.
- **New. System values: automatic brightness, read and set** (T1137;
  [packages/system/README.md](../packages/system/README.md#brightnessautomatic)). `useSystemValue(brightness.automatic)`
  gives `{ isPresent, isOn }` for the display and the keys together, and `useSystemWrite` sets `{ isOn }`.
  - It waits for the system's power service (T601), which is not on `main` yet: until then the value is `noService`,
    and an app shows no control. `startFakePower` stands in for it in a test.
  - **Note.** `WritableSource` is now one of two kinds, a helper's or an app's own. An app that only passes
    one to `useSystemWrite` changes nothing.
- **Note. An app's package says which framework interface it needs** (T427;
  [interface-number.md](interface-number.md), "Before the download"): `kit-react package` writes it into the
  Flatpak metadata, so that the apps service can refuse an app before anything is downloaded. Nothing to
  change. Package an app again to have it: the service will refuse one that does not say it.
- **New. Making a folder and having it open: `createFolder` of `@rouge-kit/fs`** (T1164;
  [packages/fs/README.md](../packages/fs/README.md#createfolderdirectory-name--mode-)), for an app that copies
  a folder with all it holds.
  - It gives the folder that was made, open, also if another program takes its name at once. A taken name is
    `exists`, and nothing is merged.
  - After `unproven` a folder can have been left: tell the person, and do not remove it by its name.
  - `unsupported`, before anything is made: on a share, on a FAT or exFAT stick, and always on macOS.
  - The README has the rule that keeps a copy out of itself: compare each folder of the source with every
    folder that the copy has made. A look before the start is not enough.
  - Every operation of the package takes the open folder as its `directory`. The type of such a parameter is
    now `OpenDirectory`: a `FileHandle`, that folder, or a descriptor.
- **Act, in an app that reads `InstalledApp.isInImage`: it can be `undefined`, for "not known"** (T1159;
  [packages/system/README.md](../packages/system/README.md), "Calling a service of the system's"). The apps
  that come with the system cannot always be read, and the list then used to say that there are none.
  - Compare with `true` and `false`. `undefined` is shown as "not known", never as "not there", and nothing
    that needs a no (removing an app for good) goes on with it. `!isInImage` is now wrong.
  - **New: `InstalledApps.imageApps`** is `known` or `not-known`. With `not-known`, an app that is not in
    the list may still be there. Known and none in the list is a system that comes with none.
  - `hasUpdate` and an offer's `can` say `not-known` then. Only `can: "yes"` lets an app offer an install.
  - With a service from before this, every list is `not-known`, and a no is `undefined`.
  - An id is in the list once: a second row of one is left out, and the log says so.
  - For tests: `unreadableImage` of `@rouge-kit/system/testing`.
- **New. Undo, Redo, Cut, Copy, Paste and Select All in a menu work in the text field with the focus**
  (T1094; [commands.md](commands.md), "The field with the focus"). `role("copy")` in the menu bar, in a
  button's menu or in a context menu does what the key does there, and is enabled only when the field can
  do it.
  - Nothing to do for a menu made of the standard commands. An app that worked around it (a handler for
    Copy or Paste that acts on its field) can drop that handler.
  - The app's own Copy, of a list or a table, runs as before when no field has the focus.
  - A press on what opens a menu no longer takes the focus from a text field, and the field has it again
    once the menu has closed. So a menu's button that was pressed over a field does not have the focus
    after its menu, as it did: a test that looked for it there looks for the field.
  - Corrected in the page: the Copy key in a field with nothing selected does nothing. It never went on
    to the window's Copy.
- **Note. A full run of the checks answers in about 19 minutes instead of 32** (T1127;
  [ci.md](ci.md), "The behaviour shards").
  - The behavior checks run in five shards. `unit-pictures` is now two jobs, `unit` and `pictures`: those are the
    names in `ci status` and of the logs to download.
  - A branch that adds a part to the behavior checks merges `main` first. A part may be in any shard, also one
    that needs our compositor.
  - `kit/tests/tools/ci wait` ends at the first red job and says what still runs. `ci wait --rest` reads the others.
- **Note. A controlled field whose change handler throws is corrected** (T1221). When `onChangeText` or
  `onChange` of a field with a `value` threw at once, the field kept showing the refused text while the app
  held the old one. It now shows the app's value again, as when a handler keeps the value: the caret at the
  end of the text. The error is logged as before, and an uncontrolled field keeps the text. Nothing to
  change; an app needs no way around it.
- **Note. Something frosted stays blurred while it fades, tilts or stretches** (T1123). A panel with a
  `backdrop-*` class, inside anything below full opacity or in a move, showed what is behind it sharp for
  as long as the move took. Now it shows it blurred, as at rest.
  - Only where a graphics card draws the window. Drawn in software it is as before.
  - Nothing to change. Taking the frosted panels out of a large part that grows or shrinks is still right:
    with one in it, the whole is drawn again at every size.

## 2026-12-23

- **Note. An app whose code is stuck is found so by our desktop too** (T662; [threads.md](threads.md), "The
  compositor's ping"). Until now the desktop saw every app of ours as well for as long as its window drew.
  - Code that holds the app's thread for 3 s after the person acted on its window makes the app count as not
    answering: a drag anywhere in the window moves it, and no press reaches it until the code goes on.
  - The window looks as before, dimmed with the ring from 1 s on, and its close button still closes it.
  - Long work in pieces, with a turn between two of them, never counts. Nor does code that is still
    loading, before the app's first window has shown.
  - A second Quit ends an app that has not reached its question after 3 s, where it was 2.
  - To have it: build the native module again.

- **New, for the desktop's own surfaces. An element in a `<ShellSurface>` can be the material** (T1068;
  [shell-surfaces.md](shell-surfaces.md), "The material"), in the words a window has: `isWindowMaterial`,
  with `bg-chrome translucent:bg-material`. The launcher's panel has it.
  - Its corners are its own: `corner-continuous`, one radius of whole points, at most 32. With others
    it stays opaque.
  - It is opaque where nothing is blurred, as everywhere.
  - To use it: build the native module again.
- **Note. A disabled row's icon in a table is dimmed with its text** (T1150; `table.tsx`), as in a list. It
  kept its tone: a folder in the accent looked as if it could be opened. Nothing to change. An icon with no
  `iconTone` is dimmed too: it had the secondary ink beside a tertiary text.
- **New. The battery drawn to its level: `batteryLevel(82, isCharging)`** of `@rouge-kit/icons` (T619): the
  menu bar's own drawing, for an `Icon` or anything that takes one.
  - It is only filled, so it needs no `isFilled`. Name the level in the icon's `label`.
  - An app that kept its own copy of the bar's battery should use this one.
- **Note. A closed menu fades for 0.2 s, and a popover appears and leaves with the standard motion**
  (T760; [overlays.md](overlays.md), "Leaving"). Menus, context menus and a select's list still open
  at once. Nothing to change in an app that uses the library's controls.
  - A closed menu is only a picture: it is out of the tree at once, and the next press and the next
    key go where they went before.
  - A test that takes a picture right after a close waits for the window to be idle first.
  - An overlay of your own can have an exit too (`exit-scale`, `exit-fade`). It is drawn under what
    opens after it, and goes at once when a menu opens in the same change.

- **New. A list's row can have a filled icon and a tone: `ListItem.isIconFilled` and `ListItem.iconTone`**
  (T1141; `list.tsx`). They are the table's two words, on the item, beside its `icon`: a list has no columns.
  - `isIconFilled: true` draws the icon's filled twin in the outline's place. A glyph with none keeps its
    outline.
  - `iconTone` is `"primary"`, `"secondary"` or `"accent"`. Without it the icon has its title's ink, as
    before: that is `primary`, where a table's default is `secondary`. Files beside folders in the accent
    want `"secondary"`, said for each.
  - On a selected row as in a table: the title's ink on the accent and on the tint, its own tone on a gray
    fill. A disabled row's icon is dimmed with its title. Canvas: "List: filled icons".
- **Note. `readPicture` and `readPixels` are ready for an app in a Flatpak** (T1016;
  [proposals/pictures.md](proposals/pictures.md), section 5). The calls are the same, and nothing is
  declared for them.
  - The answer there is still `unsupported` until the framework's Flatpak extension carries the picture
    helper (T1017), and for a PDF also after that.
  - A picture then takes 20 to 70 ms longer than on the image, for the start of its sandbox.
  - Four helpers run at once there at most, and a read with `onFacts` is two. Any more reads wait for their turn.

- **Note. A box that clips its content shows its own shadow** (T1047), as in CSS. A `<view>` with both
  `overflow-hidden` and a `shadow-*` class drew no shadow at all.
  - An app that worked around it, with a box for the shadow around the box that clips, can take that out.
  - Look at a box of yours that has both: its shadow is there now. Its content has the places it had.
  - Quick Look has the shadow it always asked for. To use it: build the native module again.
- **New. `<Window parent isModal>` puts a window over another app's** (T1070;
  [app-structure.md](app-structure.md), "A dialog that another app asked for"): for an app that shows file
  dialogs for others, with what a `FileRequest` has under the same two names. The dialog stands over the
  window that asked and, with `isModal`, holds it until it closes. Without a parent, or where the desktop
  cannot do it, it is an ordinary window and the app does nothing about it.
- **Note. Escape closes a Quick Look panel before it reaches a Cancel button** (T1070): in a window with a
  `<Button isCancel>`, such as a file dialog, one Escape did both. It goes from the top down, one thing at
  each: a menu or a dialog over the panel, the panel, Cancel. `onClose` comes once for a panel, however
  fast Escape is pressed.
- **Note. The type `WindowParent` is `@rouge-kit/react`'s** (T1070): `@rouge-kit/apps` still exports it.

- **Note. Elements with the same classes share them** (T1100; [lists.md](lists.md), "Equal class lists are
  one"): a window of many elements holds less memory, and its first batch is applied in about half the time.
  Nothing to change in an app. Build the native module again.

- **Note. A list's records take a quarter of the memory** (T1145; [lists.md](lists.md), "What a record
  weighs"): 7 to 8 MB less in Files over 3,000 files, and a folder's rows are read faster. Nothing to change in
  an app. Records with the same fields share their names, so write `null` for a field one has not, and do
  not leave it out. Build the native module again.

- **Note. An app holds less memory for what it shows** (T566; [lists.md](lists.md), "What an element
  weighs"): 13 to 15 MB less in Files after some scrolling, 3 to 4 in Tasks, 25 for a list of 1,200 rows scrolled
  to its end. Nothing to change in an app. Build the native module again.

- **Note. Thai and Korean are drawn in fonts made to stand beside Inter** (T251, D232). They come
  after Inter and before the system's fonts, so Latin letters and digits in a Thai or Korean line are
  still Inter's. Each one's file is opened with the first text in its script an app draws, and not
  before.
  - Thai letters are drawn without loops, as in the system's font that drew them until now.
  - Nothing to change in an app: name no font for them. A Thai or Korean line's width changes a
    little, so a picture or a width measured with such text in it is to be made again.

- **New. An app may show several windows** (T820; [app-structure.md](app-structure.md), "Several windows"):
  each `<Window>` at the top of the tree is a window of its own, with its own `id`, title, sizes, focus,
  menus and close.
  - They open and close as they are rendered and removed, in any order, the app's first too.
  - A second `<Window>` was not drawn until now. It is, when it has an `id` that no open one has. Two without
    an `id` still count as one.
  - The page says what a view keeps and loses when it moves into a window of its own.
  - One that a commit replaces by another stays on the screen until the other is there.
  - `setUnfinishedWork` takes a `windowId`, when the work is one window's: the others then close at once.
  - `bringForward(id)` puts an open window in front, with the keyboard.
  - The commands of each `<CommandWindow>` are kept by window: a second one's no longer replace the first's.
  - The checks name a window by its `id` in the inspect interface (`"surface"`).

- **New. `onLaunch` may say which window comes forward** (T820; [app-structure.md](app-structure.md),
  "Launches"): it returns the window's `id`, `false` for none, or nothing, or a promise of one of them.
  - With one window there is nothing to change. For an `open`, a link or an action it comes forward as the
    handler returns, no longer before it is called; for an `activate`, at once as before.
  - Act, if your handler returns `false` for another reason: that now means that the app refused.
- **New. A row far down a list says its true place to a screen reader** (T1121; [lists.md](lists.md), "A row's
  place, for assistive technology"): "row 18 of 40", though only the rows near the view exist. Nothing to
  change where a row of a `TemplateList` is one `row`, `option`, `treeitem`, `listitem` or `article`.
  - Rows that are no items, such as headings between them, are left out of the count with `countedField`: the
    name of a record field that is `true` for the rows that count. `Sidebar` does so by itself.
  - On macOS VoiceOver's cursor walks a long list, table and sidebar to the last row and back, and a table's
    header is no longer its first row.
  - For that a `List` is an outline to macOS, as the system's own lists are. The inspect tree on a Mac says so:
    `tree` and `treeitem`. A check there that looks for `listbox` or `option` in a list has to follow. A row
    says its `aria-label` alone, as before. On Linux nothing changes.
- **Note. On macOS, VoiceOver says the row that the arrow keys select in a list, a table and a sidebar** (T1084),
  and its press on a table's cell selects the row. Nothing to change in an app.
  - Give each row its name as before. A row's icon without a name of its own is not read on macOS.
  - VoiceOver's cursor selects no row as it comes to it. The person presses the row.
  - The row's place ("Row 3 of 12,000") is said as VoiceOver steps into the list, and its name alone at each
    row after that, as in the system's own table.
  - Linux is as it was, but for tables: the next entry but one.
- **New. A result that the arrow keys choose under a field is said by a screen reader when the field names it**
  (T1122; [lists.md](lists.md), "Results under a field, for assistive technology"): `aria-activedescendant` on
  the field, with the `testID` of the chosen row. The focus stays in the field. Without the name
  VoiceOver says nothing of the choice, so an app with a search field over its results should have it.
- **Note. On Linux a screen reader says the row that the arrow keys select in a `Table`** (T1122). Before, it said
  the table's name and nothing after. It counts the rows without the header: "table with 4 rows". Nothing to
  change in an app.
- **New. `<Window title>` says what the window is called** (T820; [app-structure.md](app-structure.md),
  "What the window is called"): a folder's name or a document's, where the desktop lists windows and to a
  screen reader. Without it the window has the app's name, as before. `id` is there too, for an app of
  several windows; one with a single window needs none.
- **Act, if your `<Window>` is inside an element. A `<Window>` is at the top of the app's tree** (T820):
  components and contexts may be around it, a `<Column>` or any other element may not. It is refused
  there, with a line in the log. No app on `main` does it.
- **Note. The lock file has two more packages of ours**, `@rouge-kit/shell-feed` and
  `@rouge-kit/shell-launcher` (T972): run `npm ci` after taking this. They are the desktop's own; no app
  uses them. New for the desktop too ([shell-surfaces.md](shell-surfaces.md), "The launcher's panel"):
  - `launcherSurface` in the declaration: the surface that the compositor shows at Command-Space.
  - `comesBackOn` on `<Part>`: a part that failed comes back when something asks for it.

- **Note. While an app opens, no window has the keyboard** (T455;
  [type-ahead.md](../../desktop/compositor/docs/proposals/type-ahead.md), "The rules, as built"). It is so
  from the press that starts an app in a part of the desktop (the launcher), until its window is there, for
  5 s at most.
  - The window behind is told that it is not active, and what is typed meanwhile goes to nobody. Then it is
    told that it is active again, or the new window is.
  - A dialog that opens in that time does not take the keyboard. It gets it when its window would.
  - Show the window early, with what is slow still on its way: from then on the keys are the app's.

- **New. Saving the app that a person chose for a kind: `saveDefaultApp(kind, appId)`** of `@rouge-kit/apps`
  (T625; [packages/apps/README.md](../packages/apps/README.md), "Saving the person's choice"). For Settings'
  Default Apps and "Always open with…".
  - `saved` was read back. The next file that is opened goes by it.
  - `choicesUnreadable`: the person's list is damaged. Nothing is written, so that no other choice is lost.
  - `https` saves the browser for http too.
  - Two apps that save at the same moment wait for each other, and both choices are kept (T1051).
    `didOthersChange` says that a program of another maker changed other choices meanwhile.
  - No reset yet (T575). Build the native module again.

- **Note. On macOS a select's list that we draw is a menu to a screen reader** (T1058), as the system's
  own is. VoiceOver's press now chooses the row it has just said.
  - The inspect tree on a Mac says the same: `menu`, `menuitem`, and `checked` on the chosen row. A check
    there that looks for `listbox`, `option` or `selected` in a select's list has to follow. On Linux
    nothing changes.
  - Only an app started with `KIT_SYSTEM_MENUS=0` draws that list itself on a Mac.

- **Act, in an app that opens files. `launch.paths` holds strings and Buffers: a file whose name is not
  text can be opened** (T663; [app-structure.md](app-structure.md), "Launches").
  - A path that is text is the string it always was. Linux allows names that are not UTF-8: such a path
    is a `Buffer` of its exact bytes. Until now the app never got it, nor the files opened with it.
  - Opening it needs nothing: `node:fs`, `@rouge-kit/fs` and `@rouge-kit/apps` take both. Give the path a type
    that allows both, and ask before you treat it as text:

    ```ts
    const file = await open(path);                                            // string or Buffer
    const title = typeof path === "string" ? basename(path) : undefined;     // no title for a name that is not text
    ```

  - Never make text of the `Buffer` to open the file: that text names another one.
  - `openFile` now gives such a file to an app reached on the bus, ours included, where it answered
    `nameNotCarried`. An app started by its command still answers that.
  - To use it: build the native module again.

- **Note. Only `kit-react build` says that an id is outside `com.rougeos`** (T883). A trial package no longer
  says it at each start.
- **Note. Every installed app runs with two of the C library's memory pools** (T522;
  [environment.md](environment.md), "The memory pools"). 34 to 42 MB less private memory an app on arm64
  and 1 to 4 on x86_64, with starts and frames as before. The scripts that start an app set it, on the
  image and in a Flatpak; nothing is declared.
  - A program your app starts is no longer handed `MALLOC_ARENA_MAX`, whoever set it.
  - An app that runs without a window no longer starts itself a second time, which cost about 14 ms.
  - The desktop's own programs and the system helper have the limit too: 70 MB less on arm64, 2 on x86_64.
  - `npx kit-react start` in a checkout does not set the limit, so an app reads heavier there.

- **New. On macOS an app hears Control-Tab and Shift-Control-Tab** (T991), as on Linux: `Ctrl+Tab` in
  a table of shortcuts works there, for the next tab for example. The system kept them for itself.
- **New. Files can show other apps' Open and Save dialogs: `serveFileRequests({ serves, choose, active })`** of
  `@rouge-kit/apps` (T935; [packages/apps/README.md](../packages/apps/README.md), "Dialogs for other apps").
  - For Files alone. `choose` gets each request, and `turn.pinChoice` looks at the choice once more and holds it.
  - Until the desktop's portal service is in the image, no request comes.
  - To use it: build the native module again, and declare `runsWithoutWindow`.

- **Note. `identifyEntries` says `missing` for a name that is not there on every file system** (T935;
  [packages/fs/README.md](../packages/fs/README.md)). On one that proves no item (a USB stick, a network folder) it said
  `unavailable` for every name, there or not.
  - `unavailable` now means that something has the name, and nothing proves what.
  - `moveWithoutReplacing` and `moveToTrash` with an `item` follow it: there, a name that is not there is `missing`,
    where it was `otherItem`.
- **New. The default app for a kind of file, with no file: `appsForKind(kind)` and `openableKinds()`** of
  `@rouge-kit/apps` (T999; [packages/apps/README.md](../packages/apps/README.md), "Kinds of file"). For Settings'
  Default Apps.
  - The apps, the default and the reason are what `appsForFile` says for a file of that kind.
  - Each kind has a name in the session's language and its endings. The web and mail are in groups of their own.
  - They only read. `saveDefaultApp`, above, saves a choice.
  - Build the native module again.
- **New. A pinch on the touchpad reaches `onZoom` on our desktop** (T1025). It did on macOS already.
  - Nothing changes in an app that has `onZoom`: a pinch comes as `begin`, `change`s whose `scale`
    multiplies the zoom so far, and `end`. Until now only Control with the wheel came.
  - Two fingers only: three and more are the desktop's own gestures, and no app gets them.
  - A pinch stays with the element it began on. It gets its `end` too when the pointer leaves the
    window in the middle of it.
- **New. A soft hyphen in a text draws a hyphen where a line ends at it** (T958;
  [component-style.md](component-style.md), "Text"). For a long word of a translation, in text that
  wraps: `"Wiederherstellungs\u00adpunkte"` breaks as "Wiederherstellungs-" and "punkte". Nothing to
  change in an app.
- **New. Which links lead to a folder inside the person's home: `linkedFolders` in `@rouge-kit/fs`**
  (T976; [packages/fs/README.md](../packages/fs/README.md)). `linkedFolders(directory, names,
  { within, signal })` answers for up to 256 links of an open folder. Linux only: on macOS every answer
  is `unknown`.
  - `folder` comes with `path`, its real place from `within` down. `other`, `missing`, `unknown` and
    `invalidName` lead nowhere.
  - The answer is for the look of a row. When the person goes through the link, ask again for that one
    name and open the `path` of that answer, following no link.
  - A disk that does not answer delays a call by two seconds once, and later calls not at all.
- **Act, if you start work that a quit would cut short. `setUnfinishedWork` answers whether you may
  start** (T1055; [app-structure.md](app-structure.md), "Work under way"). Call it before each piece of
  work, and start nothing on `false`: the app is quitting, perhaps before `onClosing` has said so.
  - It is a plain `boolean`, there when the call returns. `undefined` always gives `true`.
  - Before, work begun just after an accepted Quit was cut short.
- **New. One program can show several shell surfaces** (T808; [shell-surfaces.md](shell-surfaces.md),
  "Several surfaces"). For the desktop's own parts; an app with a window sees no difference.
  - Mount as many `<ShellSurface>` as you want, each with its own name, level, size, pointer, keyboard,
    menus and `display`. One that changes draws nothing in the others.
  - Unmounting one closes it. It used to be hidden and kept.
  - `onClose` is now called when the surface's display goes away. It never was.
  - A new `name`, or a `keyboard` changed to or from `onPress`, now takes effect at once. It used to
    wait for the next start.
  - `display` takes a display's name. It used to give the main display whatever the name.
  - `useDisplayScale` gives the scale of the display the component's own surface is on.
  - A listener for keys (`addKeyListener`) hears those of every surface. Pass it
    `useContext(SurfaceContext)` to hear only those typed in the component's own.
- **Note. A password field needs no group around it to be named** (T984). A screen reader is given the
  field's own `label`, as for any field. The inspect interface's `tree`, which checks read, left it
  out and has it now. A group you put around one only for its name can go: with it the name is said
  twice.
- **Act. A bundle says which framework interface it was built for, and is refused without it** (T427;
  [interface-number.md](interface-number.md)). `kit-react build` writes the first line; the launcher
  reads it before anything of the app runs.
  - Build an app again once: a `dist/app.mjs` from before ends its start with "the app is too old,
    build it again with kit-react build". Development mode is as it was.
  - A script that makes a bundle by itself puts `interfaceLine()` of `@rouge-kit/cli/interface-line`
    first.
  - A change of a prop, an event, a request, a native function or a `KIT_` variable that a bundle
    reads now changes a list in `kit/packages/cli/interface`. The check that fails says which command
    writes it.
- **New. Alt+Left and Alt+Right run Back and Forward outside macOS** (T548;
  [commands.md](commands.md), "The mouse's back and forward buttons"). They are in
  `STANDARD_ALTERNATES`. A field that has the focus keeps them, to move by a word. The key shown in
  a menu stays `Mod+[`.
  - **Act**, in an app that spreads `STANDARD_ALTERNATES`: its commands must include `Back` and
    `Forward`, as `STANDARD_COMMANDS` does, or the table is refused as it loads.
  - An app that names its keys one by one adds the two entries to its alternates.
- **New. A window opens at the size the person left it: `<Window initialSize onResizeEnd>`** (T565;
  [app-structure.md](app-structure.md), "A window that opens at the size it kept").
  - `onResizeEnd={size => …}` gives the size once, when the person lets go of the window's edge. Keep
    it in the app's database, by window, and give it back as `initialSize`.
  - It goes over `initialContentSize` and `kit.size`, and is held to the screen and the smallest size.
  - The template does it: `useWindowSize.ts` and `appWindow.tsx`.
- **New. A window whose first frame already has what was made at the size it is shown** (T865;
  `packages/react/src/viewSize.ts`). `useViewSize` in a `<Window isLoading>` has its size before the
  window is shown, and `useDisplayScale` its scale. So an app that makes a picture for them has the
  rest of the 150 ms to finish it and take `isLoading` away: the first frame holds the picture.
  - With `initialContentSize` the size is the one the window opens at, and the only one told.
  - Nothing to change in an app that follows no size, or whose window is not loading: a view added to
    an open window still has its size one render later. Past the 150 ms the window opens on its
    loading state, as before.
  - Our compositor says the display's scale in time. Where it comes after the first frame, the picture
    is asked for once more, at the right one.
- **New. A screen reader follows the arrows in a menu** (T535). A `Menu`, a `MenuBar`, a `ContextMenu`
  and a `Select` tell it which row is highlighted, in every window. Nothing to change in an app.
  - A list of your own whose rows take no focus does the same with `aria-activedescendant`, on the
    element that has the focus: the `testID` of the active row.
  - A list that has no focus of its own, as a submenu has none, gives its active row `readerFocus`.

- **Fixed. Text with `select-text` shows what is selected** (T187; [caret.md](caret.md), "Text that is
  not a field"). It was selected and copied before, but its highlight was white, so on a light surface
  nothing was seen. It is now the selection color of the fields. Nothing to change in an app;
  `selection:bg-*` on the text gives it another color.
- **New. A table can say which rows it opens** (T1001; [lists.md](lists.md), "A row for assistive
  technology"): `isOpenable={(row) => row.isFolder}` beside `onOpen`. The other rows are selected as
  before; a double press on them opens nothing, and a screen reader is not offered Open there. Left
  out, every row opens. An app that returned early from `onOpen` for some rows can say it here instead.
- **Fixed. Open asked by a screen reader while a name is edited does nothing** (T1001). It changed the
  selection and called `onOpen` with the draft still open.
- **New. Two component states can be written together** (T971;
  [packages/style/README.md](../packages/style/README.md), "What a class means here").
  `open:selected:bg-raised` draws while the element is both open and selected. It wins over what
  `open:` or `selected:` alone says of the same property, wherever each is written. Such a class was
  accepted before and never drawn; none was written on `main`. Two interaction states
  (`hover:focus:`) are still an error.
- **Note. A value in a message cannot reorder the text around it** (T171; `packages/intl/README.md`).
  Nothing to change in an app. It is for a name that a person or another program chose.
  - The characters that open or close a direction are taken out of a text value.
  - A value with right-to-left text in it stands in an isolate: "עדה: 3" keeps its order in English.
    So the text of such a message (`` t.string`…` ``, `String(msg)`) holds U+2068 and U+2069, which
    draw nothing. Search or compare the value itself, not the message made from it.
  - A text given for a plural's number counts as a number only when it is written as one. An empty
    text counted as 0.
  - An option that nothing follows (`minimumFractionDigits`) is an error in a message written as
    MessageFormat 2. It was read and ignored. The build never writes one.
- **New, for a Rust program with no window: `kit-intl`** (T171;
  [crates/intl/README.md](../crates/intl/README.md)). A system service says what happened as an id
  and values, and the program that shows it finds the text in the person's languages. The same
  message gives the same id and the same text as in TSX.
  - It writes dates, times, relative times, lists, durations, percents, currencies and sizes of files
    too, in the person's language and region, from one file of data that programs share. TSX gets the
    same from it as `fmt` later (stage 5 of the localization plan).
- **Changed. What a shell surface draws appears and leaves at once, as in a window** (T808). For the
  desktop's own parts; an app with a window sees no difference. An element with no motion of its own
  faded in and out over 0.3 s there, though nothing asked for it. Where you want that, ask for it:
  `enter-fade exit-fade`.
- **Note. A screen reader can open a table's row, and hears which rows it can select** (T947;
  [lists.md](lists.md), "A row for assistive technology"). Nothing to change in an app.
  - A row of a table that has `onOpen` offers the action Open: it selects the row and calls `onOpen`,
    as a double press does. A press only selects it, as before.
  - An unselected row of a table says that it can be selected. A disabled row, in a table or a list,
    says that it is disabled and offers nothing. A selected row offers no press.
  - `onOpen` hears a double press and this action, and no key: Return is the window's default button
    or a command. In a chooser, let that button go into a folder that is selected.
  - Your own Select All must leave disabled rows out: the table draws them as not selected, but keys
    you put in `selected` stay in your state.
- **New. `accessibleActions` and `pressSelects` on any element**, for a list of your own (T947).
- **New. The mouse's back and forward buttons run Back and Forward** (T548;
  [commands.md](commands.md), "The mouse's back and forward buttons"). `Back` and `Forward` are now
  standard commands, exported by `@rouge-kit/commands` with their keys (`Mod+[`, `Mod+]`).
  - Handle them with `useCommandHandler`, with `isEnabled` false where there is nowhere to go. The
    key, the menu item and the mouse's button then all run them.
  - They run as the button goes down. Nothing runs during a drag, or with a menu or a popover open.
  - **Act**, in an app that declares its own `go.back` or `go.forward`: it gets the buttons as it is,
    but should import the standard ones instead. It must if it also spreads `STANDARD_COMMANDS`,
    which now has both: a table refuses an id declared twice. On `main` only Files declares its own,
    and it does not spread them.
  - A sideways swipe on a touchpad does not run them yet.
- **Note. `CutTextTooltip` changes nothing in the layout around it** (T957). Its own size
  counted as none, so the names in a popover sized by its content had no height, and a name in a row
  sized by its content no width. It now has its content's size, both ways.
  - A fixed height or width given to its parent only for this can go.
  - Around content that fills its room and scrolls, let it fill too: `className="grow min-h-0"`.
    `Table` and `List` do it by themselves.
- **Note. A built app whose first render throws ends, and says why** (T306;
  [threads.md](threads.md), "When a built app's first render fails"). It stayed as a process with no
  window, and took every later launch without showing anything. Now it writes one line with the error
  and exits with status 1; so does an app that fails before its first render, in something it awaits.
  - An error once the window is on screen is only logged, as before.
  - An app that runs without a window ends too when it fails with no window on screen, and its unit
    starts it again. To go on after a part's error, catch it with an error boundary.
- **Note. A list or a table sends only the rows that show something else** (T926;
  [lists.md](lists.md), "A template list: rows the core builds"). `List` and `Table` took an item for
  changed when it was another object, so an app that maps its rows at each render sent the whole list
  at every change: 3,000 records for one edit in a library of 3,000 notes. They now compare what each
  row shows. Nothing to change; keeping unchanged items the same objects still saves some of the work.
- **New. A picture's checked pixels, to show and to keep with one decoding: `readPixels` in
  `@rouge-kit/pictures`** (T768; [packages/pictures/README.md](../packages/pictures/README.md)). For a
  store of thumbnails. It takes `readPicture`'s request and gives its answers.
  - Make the picture with `decodedImage(read.pixels)`, which copies them. After that the bytes are
    yours alone, and their buffer can go to a worker.
  - Look at the signal before storing. `noRoom` comes from `decodedImage`, as `tooLarge`.
  - `readPicture` is unchanged: use it where the picture is only shown.
- **New. A scroll view opens where the person left it, both ways** (T549). Keep what `onScroll` tells
  and give it back: `<scroll onScroll={keep} initialScroll={place && { offset: place }}>`.
  - It is there from the first frame, on a page that Back builds again and in a window that opens.
  - `place` is `{ x, y }`, for an area that scrolls down, sideways or both. A number still goes along
    the way the area scrolls. `native.show` takes both.
  - It is read when the scroll view is built. Build it with its content: over a page still loading,
    the place is past the end and is lost. Past the end of content that got shorter, it is the end.
  - Save it when the scrolling rests or the page is left, not in every frame.
  - A list goes back to a row and not to a number: `{ top: key, inset }`.

- **New. A window can give its own smallest size: `<Window minSize={{ width, height }}>`** (T439;
  [app-structure.md](app-structure.md), "The smallest a window may be").
  - It goes over `kit.minSize`, which stays the place for a minimum that is always the same. With
    neither, it is 420 by 400.
  - It may change while the window is open: a window smaller than its new minimum grows to it.
  - A size asked of a window below its minimum is now given the minimum on macOS as well.
  - `launch({ minSize })` of `@rouge-kit/cli/launch` is gone. A launcher's window uses the prop.
- **Act. A class that does nothing where it is written now fails the build** (T679, T700;
  [packages/style/README.md](../packages/style/README.md), "What a class means here"). No module on
  `main` holds one. Until now these were dropped without a word:
  - half of a ring, a shadow or a gradient in one variant of a component and the other half in
    another (`isLow: "from-50%"`, `isLit: "bg-linear-to-b …"`). Write both in the base or in one
    variant, or one of them in the base;
  - the same in a plain `className` string (`cn("ring-2 ring-line-1", isOn && "ring-accent")`). Write
    the whole ring in each string, or use a variant of a Tiwi component;
  - in a variant, what a state cannot change (`hover:px-4`), when the base also says something of
    that state.
- **New. A ring, a shadow, a gradient and an offset can be written across `dark:`, `md:` and the
  states** (T679, T700). `ring-2 ring-line-1 dark:ring-line-2` keeps its width in dark, and
  `dark:from-10%` moves a stop of the gradient at rest. The part under the variant had no effect
  before; `ring-0` under one takes the ring away.
- **Note. A spring wins over a `transition` beside it** (T614; [motion.md](motion.md)). `transition
  motion-move` moves on Move, in 0.4 s; it moved in 0.15 s. A `duration-*` or an `ease-*` beside a
  spring is an error. On `main` only the notch's title pill wrote the pair, and it keeps its 0.15 s.
- **Note. A key or a press reaches the app when it is made, not with the window's next frame**
  (T908; [threads.md](threads.md), "Input at once"). Nothing to change in an app.
  - While something in the window moves, the answer is on the screen sooner: after 25 ms where a key
    took 40 and a click 55, measured with a spinner at 60 Hz.
  - On Linux only for now.
- **New. A file's name that does not fit can be cut in its middle, so that its end stays**
  (T861; [packages/style/README.md](../packages/style/README.md), "Middle truncation"). "North coast
  survey 2026 rev 2.pdf" is drawn as "North coast surv…rev 2.pdf", not "North coast survey 20…".
  - In a table: `cut: "middle"` on the column. In a list: `titleCut="middle"`.
  - In any text on one line: the class `truncate-middle`. Under a large icon, over two lines:
    `line-clamp-2 truncate-middle`.
  - The whole name stays the accessible name and what is copied. Pass the name as it is; do not
    shorten it yourself.
  - Resting the pointer on a name that is cut shows the whole of it in a tooltip. Such a table or
    list does it by itself. Around content of your own (a grid of icons), put
    `<CutTextTooltip isEnabled testID="…">`: it covers every cut text in it, and shows nothing for
    a text that fits.
  - A dialog's title stays a fixed phrase, cut at its end. The name goes in the description, which
    wraps, or in a text of your own with the class.
- **Note. In dev mode, an error no longer leaves the window blank** (T823; [threads.md](threads.md),
  "An error that nothing catches, in dev mode"). A controller (`useName.ts`) can gain or lose a hook
  while the app runs: its component starts anew. An error of a render or an effect that no boundary
  catches is shown in the window, and the app is drawn again at the next save. One in a timer or a
  promise still ends the app's thread.
- **New. An app that only shows files can say so: `kit.opensReadOnly`** (D239, T920;
  [app-structure.md](app-structure.md), "What the app opens").
  - In the app's `package.json`: `"opensReadOnly": true`. Without it nothing changes.
  - Its desktop entry then has the line `X-Rouge-OpensReadOnly=true`, in a package (a trial build's too)
    and in the image's files.
  - `kit-react service-files` now refuses a field it does not know, as `kit-react package` does: a
    misspelt one would give an app more than it says. Every app on `main` passes.
  - The line only says it. Files and the Open dialog giving such an app its files for reading alone is
    T625's and T844's.
- **New. Where a field's caret is in the window, and a text put at it** (T873).
  - `native.caret(input)` also gives `rect`, the caret's line in the window's points: the place for
    a panel that opens at the caret. It is the last frame's, so ask before you open, not from
    `onSelectionChange`. It is `null` for a field in a popup drawn in a surface of its own.
  - `native.insertText(input, text)` inserts at the caret, or over the selection, as a paste does.
    The person can undo it in one step, and `onChangeText` tells of it. The field needs not have the
    keyboard. While an input method composes in it, the text waits for the end. A secure field
    ignores it, as it answers no `native.caret`.

- **New. A field tells where its caret is, and a long text opens where it was left** (T791).
  - `onSelectionChange` on an input gives `{ start, end }` as the caret moves, however it moves; equal
    ends are a caret. `native.caret(input)` asks for the same. Neither answers for a secure field.
  - What they give, `initialSelection` takes back.
  - A multi-line input now has `onScroll`, `initialScroll` and `native.scrollTo`.
  - `{ offset: 240 }` is a new place for `initialScroll` and `native.show`: so many points from the start.
  - Keep them per document, with a React `key` per document, so that nothing late reaches another one.
- **Note. Tab enters a RadioGroup and a SegmentedControl at the chosen option** (T915), as our docs
  said. It entered at the first one, chosen or not. Nothing to change in an app.
  - Where none is chosen, or the chosen one is disabled, it enters at the first that is not.
  - A dialog whose first control is such a group opens with the focus on the chosen option too, if
    that option is in view.
  - A check that counts its way with Tab and then an arrow key now starts from the chosen option.

- **New. Where the focus is: `native.focusPlace(node)`** (T915; [protocol.md](protocol.md), `fp`). It
  resolves to the place of what has the keyboard's focus inside the element, all of it and the part in
  view, or to `undefined` when nothing in it has the focus.

- **Note. A Dialog fits a low window** (T860; [design/components.md](../design/components.md), section 13).
  It keeps 16 points of the window above and below it. The title and the buttons always stay in view;
  the description and the children between them scroll when they do not fit.
  - Nothing to pass. Take out a height or a scroll area an app put around a dialog's content for this.
  - Tab and the arrow keys bring the control they reach into view.
  - A dialog opens at its first line, unless a field in it has `shouldAutoFocus`: that field is in view.
    A control further down than what is in view gets the focus from Tab, not at the opening.
  - With the focus on a dialog's button, Up, Down, Page Up, Page Down, Home and End scroll the dialog.
    Space presses the button.
  - A dialog that fits is drawn as before.

- **Note. A Checkbox's and a Switch's long label wraps** (T870), as a radio's does, in place of ending
  in “…”. The box, or the switch, stays on the first line and every line can be pressed. A label that
  fits is drawn as before.
  - A row of a fixed height around one does not grow with it: give it `min-h-*` if its label can
    be long, in another language too.
- **Note. `completedBytes` of `copyWithoutReplacing` counts what reached the disk, not what was
  written** (T847; [packages/fs/README.md](../packages/fs/README.md)). On a slow stick it grows at the
  stick's speed, and `finalizing` is short.
  - It grows in steps that follow the disk's speed (T914). Where the disk writes 5 MB a second or more,
    it stands still for about half a second at most. Take a speed over a second or more, never between
    two calls.
  - On macOS and in a container's own layers it is as before: keep showing `finalizing` as a wait.
- **New. A question before a quit cuts work short: `setUnfinishedWork({ summary, onQuitRequest })`
  and `quit()`** (T858; [app-structure.md](app-structure.md), "Work under way").
  - While it is set, Quit calls `onQuitRequest` and the app goes on. So does the close of the window of
    an app that ends with it.
  - In an app that runs without a window, the last window's close leaves it on screen until the app has
    answered, so another `<Window>` can take its place with nothing blank between.
  - `summary` can be read by any program on the computer: no names in it. On Linux the framework also
    keeps it in the login service's list, which the desktop is to read before the session ends.
- **Act, if a menu of yours has them. `role("quit")` and `role("close")` now work** (T858;
  [commands.md](commands.md), "Roles"). They were drawn disabled unless the app handled them. An app
  with its own handler sees no change. One that should have no Quit takes the role out of its menus.

- **New. A window that may not be closed or minimized: `<Window isClosable={false}
  isMinimizable={false}>`** (T858; [app-structure.md](app-structure.md), "A window that stays"). For the
  one window that shows work under way.
  - The person's close does nothing and `onClose` is not called, until the app says true again. A quit
    and the session's end go past it.
  - An app that has stopped answering has no say: its window can be closed.
  - The two buttons are drawn disabled, on a Mac and by our compositor.
  - A drawn `WindowFrame` takes the same two props and shows the two controls disabled.
- **New. A list can show a given row at its top** (T874; [lists.md](lists.md), "A row at the list's top").
  `native.show(list, { top: key })` makes a template list's row, such as a section's header, the first
  in view, and `initialScroll={{ top: key }}` opens the list there.
  - The row stands clear of the list's `scroll-fade`. `{ top: key, inset: 8 }` puts its top 8 pt below
    the edge instead.
  - It is right for rows of several heights, so an app no longer works the offset out itself.
- **A field that gets shorter keeps the line with its caret in view** (T900). When something takes
  room from a text that is being written in (a warning under it, a smaller window), the text moves by
  just what that line needs, with no key pressed. It holds for a one-line field in a form that
  scrolls too. Someone who has scrolled away from the caret stays where they are. **Note.**

- **New. Press and hold on any element, a part of a template list's row included** (T872;
  [lists.md](lists.md), "Press and hold on a part of a row"). `onLongPress` beside `onPress` is called
  once the pointer has been held still for half a second, and `onPress` is then not called.
  - A key or assistive technology never calls it: give the same action a shortcut, a button or a
    menu item too.
  - The library's own controls do not have it.
- **New. Which files a dialog's filters let through: `matchFilters(names, filters, { signal })`** of
  `@rouge-kit/apps` (T942; [packages/apps/README.md](../packages/apps/README.md), "Filters of a file dialog").
  - For the app that shows Open and Save dialogs. It goes by the names alone and reads no file.
  - One call for all the filters. The answer has `fits(name, filter)` and `isUnknown(name)`, by index.
  - To use it: build the native module again.

- **Note. An app that declares `application/*` in `kit.opens` is no longer given every file** (T942;
  [docs/proposals/opens.md](proposals/opens.md)). It gets the kinds that are applications, and files of no known
  kind. To open any file, declare `application/octet-stream`. No app in this repository declares either.

- **New. An app can open Settings at a page: `openSettings({ page: "apps.defaults", kind: "application/pdf" })`**
  of `@rouge-kit/apps` (T646, D234; [packages/apps/README.md](../packages/apps/README.md), "A page of Settings").
  - Only for a press by the person. It changes nothing, and answers only `delivered` or `unconfirmed`.
  - Until there is a Settings app in the image that declares the link, the answer is always `unconfirmed`.
  - For Settings: declare `"links": ["rouge-settings"]`, take the launch `{ kind: "link", uri }` in
    `onLaunch`, and read it with `readSettingsLink(uri)`. No other app may declare links.
  - A `switch` over a launch's `kind` with no default has one more case, which only Settings is ever given.
  - To use it: build the native module again.

- **New. Starting an app by its id: `startApp(appId)`** of `@rouge-kit/apps` (T773;
  [packages/apps/README.md](../packages/apps/README.md), "Starting an app"). For the desktop's parts and the
  apps we ship.
  - It answers `activated` when the app ran and was asked to come forward, `started` when it did not run. An
    app that only its command line reaches is `started` every time, also when a copy runs.
  - The ids are those of `apps.names` in `@rouge-kit/system`. There is no second list.
  - Call it first thing in the press's handler: the app then comes in front with the keyboard. `openFile`
    and `openFiles` do the same from now on, for a press in a piece of the shell.
  - To use it: build the native module again.

- **New. Several files in one call: `openFiles`, `openFilesWith`, `appsForFiles`** (T850;
  [packages/apps/README.md](../packages/apps/README.md), "Several files").
  - Files that go to the same app reach it in one launch, in their order. Each path has its own answer.
    `appsForFiles` gives the apps that every file of a selection has, for the Open With menu.
  - At most 256 files a call and 16 programs started by it; past either, `refused` with `tooMany`.
  - An app's `onLaunch` can now be given up to 256 paths in one open, where 64 was the most.
- **New. A menu opens out of a shell surface** (T879; [shell-surfaces.md](shell-surfaces.md), "Menus"). A
  `Menu`, a `MenuBar` or a `ContextMenu` in a `<ShellSurface>` opens in a surface of its own, under a
  bar of any height, and has the keyboard while it is open, though the bar never takes it. Nothing
  is written differently from a window.
- **New. An accessible description: `aria-description`** (T544; [component-style.md](component-style.md),
  "Names and descriptions"). A longer text that a screen reader offers after the name, on any element.
  - An empty state, a notice or a card is named by its title (`aria-label`) and described by its
    sentence. Before, it was named by all of its texts, or the sentence was left out.
  - The name that a status, an option, a row or a cell takes from its own texts stops at 400 bytes; a
    button's is all of its texts. Give a name to what may hold more than a few words.
  - The inspect interface's tree has it as `description`.
- **Note. Fix: a write that was saved no longer looks failed because of a reader** (T514;
  `packages/live-query`). Nothing to change in an app that reads with `useLiveQuery`.
  - What was seen: when a reader threw as it was told of a commit, `LiveDb.run` and
    `LiveDb.transaction` threw its error to the writer, although the write was saved. An app that
    tries again on an error could save twice. The readers after it were not told.
  - Now the writer gets its value, every other reader is told, and the error is written to standard
    error: `[live-query] a reader threw when told of a change`.
  - Whom it concerns: an app that calls `LiveDb.subscribe` itself. A callback there that calls
    `LiveDb.current` can throw, since `current` throws when its query failed to run again.
  - The same for a commit by another process (`watchExternal`), where such an error was one that
    nothing catches, which ends an app.
  - One case still throws to the writer after the write was saved: writes that go round without end,
    as an effect that writes each time its component is drawn. React's error ("Maximum update depth
    exceeded") or the stack's overflow is what ends the round. Correct the effect; do not try again.
  - New: `tellReaders(readers)`, the same guard for an app that keeps a set of readers of its own, of
    a change that no query shows. Use it instead of a loop with a `try`, and never match React's
    error text. Where a query does show the change, subscribe each reader with `LiveDb.subscribe`.

- **New. Go to a place in the song: a `seek` write on `player.current`** (T837). `canSeek` says where
  it can be asked; `set({ action: "seek", player, track, seconds })` asks. It names the song, so a press
  as the song changes moves nothing in the next one.
  - Ask once, as the pointer lets go, and show the position read back.
    [packages/system/README.md](../packages/system/README.md).

- **Act. `player.current` gives the app behind the player, not the player's name** (T825, D408).
  `name` is gone: it was what the player says of itself, which any program can say. `appId` is new:
  the id of the app the player's process belongs to.
  - It is `undefined` for a program that is no app, such as one started in a terminal. Show its track,
    and no app.
  - No app on `main` read `name`.

- **New. An element can appear from, and leave to, a size you choose** (T310; docs/protocol.md,
  "From and to a size").
  - `enter-scale-94` and `exit-scale-106`: any whole number from 50 to 110, in percent, with the
    fade of `enter-scale` and `exit-scale`.
  - `enter-zoom-94`: the same way in, whole, with no fade. It is for a screen that something over
    it uncovers. There is no `exit-zoom`: what leaves fades.
  - For a large part of a window or a whole screen, add a blur (`blur-fade-8`) and take every
    frosted panel in it out for the length of the move (no `backdrop-blur-*` while it moves). The
    renderer then draws it once and moves that drawing. With one frosted panel in it, or no blur,
    it is drawn again at every size.
  - What it costs: the drawing's memory while it moves, about 20 MB for a whole screen of 1440 by
    900 at scale 2. For a small thing (a menu, a popover) `enter-scale` is enough.

- **New. A `CrossFade` can take 600 ms: `duration={600}`** (T310), beside 200, 250 and 300. It is for
  a whole screen's background going into another. The default is still 250.

- **Note. A curve or a duration of its own in an app fails the checks** (T291; [motion.md](motion.md)).
  No app has one today. Name a purpose instead: `motion-resize` for a change of size, `motion-state`
  for a color, `enter-scale exit-scale` for something that appears and leaves.
  - Found: `transition`, `duration-*`, `ease-*`, `spring-*`, `delay-*` and `enter-delay-*` in a style,
    a `spring` given as a prop, and curves in an app's own style sheet.
  - One that the owner has settled is listed with its reason in
    `packages/components/test/motion-one-offs.test.mjs`.

- **Note. A window's edge is a dark line outside and a light one inside, in light as in dark**
  (T622; [design/tokens.md](../design/tokens.md), "A window's edge is two lines").
  - Nothing to write. An app's own window on our desktop has both lines, over whatever the app
    draws at its edge, and neither when it fills the screen. On macOS the system draws the edge.
  - `WindowFrame`, drawn in a page, has a white line inside in light where it had a black one. A
    picture of a drawn window changes along its edge.
  - An app that draws a line of its own along its window's edge takes it out.

- **Note. On a Mac, an app's menus are the Mac's own** (T624;
  [proposals/system-menus.md](proposals/system-menus.md)). Menu, ContextMenu and Select open as the
  system's menus, with their icons, checks, shortcuts, submenus and red for a destructive item.
  - No prop changes, and Linux draws our menus as before. So does the canvas on a Mac.
  - A menu shows its entries as they were when it opened, and the app cannot close it. `align`
    has no effect on it: it opens at its button's start.
  - The inspect interface does not see such a menu. A check that opens one on a Mac starts the app
    with `KIT_SYSTEM_MENUS=0`.
  - A right-click in a text field opens the system's menu there too, with the app's own words.

- **Note. On Linux a window's `inactive:` look follows the desktop's word, not the keyboard**
  (T593; [backend.md](backend.md), "The active look"). Nothing to change in an app.
  - A window that opens behind another is drawn inactive once it is shown. Before, it was drawn
    active until the person had used it and left it.
  - A window whose open menu loses the keyboard to another app's window is drawn inactive. Before,
    it could stay active.
  - A window keeps its active look while a shell piece, such as the launcher, has the keyboard, as
    on macOS with Spotlight (D63). Before, it was drawn inactive. Its open menus still close.

- **New. A picture's own size before it is decoded: `onFacts` in `readPicture`'s request** (T912;
  [packages/pictures/README.md](../packages/pictures/README.md)). For a window that takes its size from
  its picture: give the size to `initialContentSize`.
  - It is told once, before the picture, with the upright size, the format and the pages. It is not told
    when nothing is known of the file, nor once the request's `signal` has fired.
  - Its size is a hint for the window. Where the picture's own size differs, the picture's is right.
  - Start no decoding or request from inside it.
  - Leave it out for thumbnails: it costs a second, short run of the picture helper.

- **New. A window that opens at its document's size: `<Window initialContentSize>`** (T668;
  [app-structure.md](app-structure.md#a-window-that-opens-at-its-documents-size)).
  - `initialContentSize={{ width, height, isProportional }}` is the size of the content alone, in
    points. The framework adds the title bar, the insets and a sidebar, keeps the window within the
    screen and over `kit.minSize`, and shows no resize.
  - The last size given before the window is first shown counts. Give it before the picture itself
    where it can be read first: past 150 ms of `isLoading` the window opens at `kit.size`.
  - An app that adds the height of our title bar to its `kit.size` by hand can stop doing it.
  - Our compositor now tells every window a room 8 points smaller at each end of the screen, less
    the bar and the dock: a window that keeps within it no longer touches them.

- **New. Calls to the system's own services: `callService` and `followService` in `@rouge-kit/system`**
  (T817, D237; [packages/system/README.md](../packages/system/README.md#calling-a-service-of-the-systems)).
  One answer, or progress and then an end. No app writes socket code.
  - A result says first whether the service may have acted: `done`, `failed` (its own error), `notSent`,
    or `unknown`. An empty list is only ever a `done`. Nothing is sent again by itself.
  - `appsService` is the apps service (T807): `list`, `look`, `access` and `refresh`, typed, for the App
    Store, Settings and Files. No image has the service yet: the answer there is `notSent`, `noService`.
    Its interface is now `com.rougeos.Apps`; one that knows only `io.rouge.Apps` is asked by that name.
    Name an error with `appsServiceError`, never by its whole text.
  - What an app may do is in `look` (the build the source offers) and in `access` (the
    installed one, as it is now): what it gets without asking the person, what it asked for and is
    refused, and what it gets of that.
  - `startFakeService` in `@rouge-kit/system/testing` stands in for a service in an app's tests.

- **New. Bring an element into view, and focus the first thing in one** (T779; [protocol.md](protocol.md),
  `rv` and `ff`). For a strip of columns, a side panel, anything that is not a list's row.
  - `native.reveal(node)`: the smallest move that shows all of it, up and down and sideways; none if it
    is in full view. From a layout effect, it is in view in the first frame that draws it.
  - `native.focusFirst(node)`: the keyboard's focus to the element or the first thing inside it that can
    take it, and the element you name into view. One call for "Right goes to the next column". It
    resolves to `true`, or to `false` when nothing inside can take the focus, and then nothing moves.
  - For an element that the same handler adds, give `focusFirst` its ref object:
    `setOpen(true); native.focusFirst(ref)`. After an `await` or in a timer, call it from a layout effect.
  - `native.show(area, "start" | "end")` now goes to the left and right ends of an area that scrolls
    sideways only; before, it did nothing there.
  - `native.focus(node)` still scrolls nothing: use `focusFirst` for what may be out of sight. Tab and
    the arrow keys bring what they reach into view by themselves.
- **New. A move can be told which item is meant: `{ item }` of `moveWithoutReplacing`** (T834;
  [packages/fs/README.md](../packages/fs/README.md)). Optional; without it nothing changes.
  - `item` is the identity `identifyEntries` gave. If another item has taken the name since, the
    answer is `otherItem` and nothing is moved: tell the person, and do not try again without `item`.
  - An app that names every answer in a `switch` has one more to name.
  - A Rust app gives `kit_core::fs::move_without_replacing` the item, or `None`, after the name.
  - The native module must be built again: an older one refuses the call.

- **New. A copy with a count and a cancel, never replacing anything: `copyWithoutReplacing` in
  `@rouge-kit/fs`** (T800; [packages/fs/README.md](../packages/fs/README.md)). For one regular file,
  between two folders the app has open.
  - Nothing has the name until the copy is whole and on the disk. A cancel or a refusal leaves
    nothing.
  - `isShared` says that the volume made the copy at once, without writing: show no speed then.
  - The count is of what reached the disk (T847), so on a slow stick it grows at the stick's speed. On
    macOS and in a container's own layers it is of what was written. The phase `finalizing` is the
    rest of the wait for the disk, and can be long there: show it as a wait.
  - Given `item`, only that file is copied, not another that has come under its name.
  - A folder, extended attributes and sparse files are not covered yet.
- **Note. Quick Look decodes nothing in the app** (T102). `<QuickLook>` reads the file through
  `readPicture`, at the panel's size on the display it is on. The interface is the same.
  - **It may now be shown on a person's own files.** The act "not on a person's own files yet", in the
    entry of 2026-12-23 on the panel, is lifted.
  - Where there is no picture helper there is no picture: on macOS, and in a Flatpak until a later
    step, the panel says that there is no preview. A canvas entry gives its own pictures, as before.
  - A file that changes while it is read is read once more; one that changes again shows "This file
    can’t be read." until its item has another id. In a folder that tells of no changes, the panel
    shows what it read until it is opened again.
  - `QuickLookPicture` is `{ pixels, originalSize }` alone: a fake that gave `{ bytes }` gives pixels.
- **Note. The chrome of an app's window takes the wallpaper's tint on our desktop** (T815, D238;
  [protocol.md](protocol.md), "The window's material"). An element marked `isWindowMaterial`, as
  `WindowFrame` marks its frame in the unified layout, has its background painted by the compositor:
  the same color, brought toward the wallpaper's. Nothing to change in an app, and nothing tells it
  the wallpaper's color.
  - A picture an app makes of its own window there (the inspector's `snapshot`) has no chrome in it:
    a check that judges the chrome reads the compositor's picture. `node` gives the same `fill` as
    before.
  - An app that marks an element of its own: give it one plain background and no motion of its own.
    With a gradient, an opacity or a `transition`, it paints itself, with no tint.
  - Content is not tinted: it is the app's own.
- **Note. A launch of an app that cannot start is answered** (T714;
  [app-structure.md](app-structure.md), "Launches"). When an installed app ended before it had its
  name on the session's bus, whoever launched it waited two minutes for nothing. Now the call is
  answered at once with `com.rougeos.Launch.DidNotStart` and the app's id, and a start from a
  terminal says it and ends with status 1.
  - It is the same when the app's code fails as it loads. A launch that had the app started is
    answered once the code has loaded, 10 s at most; before, it was answered before the code ran.
  - `openFile` and `openFileWith` answer `startFailed` for it (T625, below). An app that launches
    others by itself handles the error. How it is shown to the person is still to be designed.
  - The app's unit has one line more (`ExecStopPost=`), written by `kit-react service-files`.
- **New. `kit-react dev` gives the app data and cache folders of its own** (T894), so `appFolders()` answers in
  development as it does for an installed app. They are the `.Devel` id's, never the installed app's, and
  need nothing set up: a new `HOME` is enough for a check.
  - Where they are, for each way to start an app from a checkout: [the README](../packages/system/README.md#the-apps-own-folders).
  - `kit-react start` in a checkout runs under the installed app's id and still gives none.
- **New. `kit-react package --id ID` makes a trial build of an app under another id** (T883;
  [making-an-app.md](making-an-app.md#packaging-it)). On Rouge an app under `com.rougeos` will start only
  from the image (T527), so a package that you install in an account to try it needs an id outside that
  namespace. The app's bus name, entry, icon and folders follow the id, and its
  name reads "Notes (Trial)". Without `--id` nothing changes.
- **New. The names of the apps installed: `apps.names` in `@rouge-kit/system`** (T613). A map from an
  app's id to its name, from our apps' declarations and other apps' desktop entries, in the session's
  language ([packages/system/README.md](../packages/system/README.md), "`apps.names`").
  - The menu bar takes its names from it, and its own table is gone. Your app shows its `kit.name`
    there once it is installed, with nothing to add anywhere.
  - An app run from a checkout is not installed: the bar shows its id.
  - Show a name, never decide by it: an app names itself.
- **Note. The menu bar runs in the desktop's one program, `apps/shell`** (T809, D236;
  [shell-surfaces.md](shell-surfaces.md), "How it behaves"). Nothing changes for an app with a window.
  - A part of the desktop is one line there, `<Part name="menu-bar"><MenuBar /></Part>`, with `Part`
    from `@rouge-kit/react`. An error in a part stops at it: the part is mounted again, its space
    kept, and the other parts go on.
  - In a program that uses `Part`, an error in a timer or a promise is logged and the program goes on.

- **New. The icon of an installed app: `<AppIcon>`** (T869). `apps.names` also gives `icons`, each app's
  icon file by the same ids, and `apps`, each app once with `isSystem` and `isUnlisted`
  ([packages/system/README.md](../packages/system/README.md), "`apps.names`").
  - `<AppIcon icon={installed.icons.get(id)} size={48} standIn={…} />` draws it. Its `standIn` is drawn
    until the icon is decoded, and for an app with none.
  - A table's rows take pictures: `useAppIcons(ids, installed.icons, 16).pictures.get(id)`, the same
    object until that icon is drawn anew. Missing, the row shows your stand-in.
  - A list of apps to start goes over `apps`, never over `names`, which has the ids of windows too.
  - On a Mac and in a canvas entry nothing is decoded: `fake(useAppIcon, …)` puts a picture there.
  - Our own apps have no icon in the image yet, so they show their stand-in.

- **`ToolbarTitle` leaves 2 pt more between the title and the subtitle** (T667). The subtitle's
  capitals now start 6 pt under the title's baseline, 4 before (owner, 2026-12-23: "Title: let's do
  2px more."). The pair stays centered on the controls' line, and a title alone does not move.
  **Note.**

- **New. The size of an element, as a value a component renders with: `useViewSize(ref)`** (T865;
  `packages/react/src/viewSize.ts`). For what needs the number, such as a picture made at the size it
  is shown. A layout that a style can express stays a style, which is right in the same frame.
  - `{ width, height }` in points, of an element that the same component draws and names by `ref`. The
    component renders again when the size changes, and not for a move or a scroll.
  - `undefined` means "not laid out yet" and nothing else. So it is in the first render; the real size
    comes one render later, and the first frame is drawn without it unless the window waits (above). An off-screen picture is rendered
    once, before its layout, so there it is always `undefined`.
  - In a window that opens at its document's size (`initialContentSize`) the first size is the one it
    opens at, never one from before.
  - `useViewSize(ref, { when: "settled" })` gives the first size at once, then a new one only after
    200 ms without a change: one request for a picture when the drag of a window's edge rests, not one
    a frame. The example is in [images.md](images.md), "A picture at the size it is shown".
  - A hidden element keeps its last size, with no render. It is a controller, so a canvas entry can give one
    with `fake(useViewSize, () => ({ width: 400, height: 300 }))`.

- **Note. An app with no window open ends when its JavaScript thread ends** (T809;
  [threads.md](threads.md), "When the app's worker ends"). An error that nothing catches, in a timer
  or a promise, ends that thread. A piece of the desktop then stayed on screen and answered nothing
  until the session ended.
  - Its process now ends with status 1 and is started again: a piece by the compositor, an app with
    `kit.runsWithoutWindow` by its unit.
  - An app with its window open is as before: the window is drawn busy. A kept app ends once the
    person closes that window.
  - The compositor no longer gives a piece up after three restarts in a minute. It waits longer each
    time, 30 s at most ([shell-surfaces.md](shell-surfaces.md)).

- **New. The apps that run, and the processor time and memory of each: `apps.running` in
  `@rouge-kit/system`** (T788). Read with `useSystemValue(apps.running)` in a controller of the app's: a list of
  `{ id, cpu, memory }`, read about once a second while it is watched
  ([README](../packages/system/README.md#appsrunning)).
  - `cpu` is 1 for one core kept busy. Either figure is `undefined` while it is not known: show that as
    unknown, not as 0.
  - `noService` in a sandbox and on a Mac. No names or icons: they come with the list of installed apps (T773).

- **Note. A source read in the app's own process can say `noService`** (T788): `OwnSource.observe` takes a
  second function for it. A fake of one that ignores it keeps working.

- **New. The scale of the display a component is shown on: `useDisplayScale()`** (T762;
  `packages/react/src/displayScale.ts`). For an app that reads or makes pictures at the size they
  are shown: a thumbnail 200 points wide is sharp at `Math.ceil(200 * useDisplayScale())` pixels. At
  1 it is soft on a sharp display, and always at 2 it costs four times the memory on the others.
  - A number, always: 1, 2, or one between such as 1.5. The component renders again when it
    changes: the window moved to another display, or its display's scale changed. No other does.
  - Before the window has its display it is the last scale known, else 1, and the component renders
    again with the real one. So cancel the request made for the scale before (its signal).
  - In an off-screen picture it is the picture's own. It is a controller, so a canvas entry can
    give one with `fake(useDisplayScale, () => 2)`.

- **Note. Fix: a page left and opened again quickly keeps its system values** (T793). A helper that
  was still ending made every value of its family `unknown` again, and a second or so later the app
  had two of them. It is no longer heard once its last watch has ended.
  - `power.battery` finds the power service by itself when the system bus comes late or is restarted.
  - `player.current` finds the session bus by itself in the same way (T719). With a bus that takes the
    connection and never answers it now says `noService`, after 3 seconds, and one player that never
    stops changing no longer keeps the others from showing.
  - Where the service does not say whether there is a battery, `power.battery` is `unknown`. Before,
    it read as "no battery".

- **Note. A commit by another connection reaches the live queries while that connection stays open**
  (T806). On macOS an app that uses `watchExternal` saw it only when the other one closed the
  database. On both systems one that came about a quarter of a second after another could be missed.
  - It holds for another process and for a second connection in the same one. A write that must show
    in the next render still goes through `run` or `transaction`.
  - The database is watched only while a live query has a reader. The first reader gets what was
    committed before it.
  - Call the function `watchExternal` returns before you close the database.

- **New**: a `Table` with no rows can show more than a text: `emptyContent`, in the place of
  `emptyText`, for a message with a button (Try Again, Clear Search).
  - It is centered under the header, which keeps its columns' widths.
  - Tab goes from the table to the button and Space presses it. While it is shown the table takes no
    keys, so its `onKeyDown` hears none.
  - When the button has the focus and goes, or is disabled, the table takes the focus: a second try,
    rows that arrive. A focus that is elsewhere stays there.

- **Note. The compositor draws the wallpaper itself, a gradient** (T810;
  [desktop/compositor/README.md](../../desktop/compositor/README.md)). A check that starts our compositor
  and reads one plain color beside or behind its windows gives it `--wallpaper none`; every check in
  `kit/` that does so has it. Behind see-through material the gradient shows, as on the desktop.

- **Note. An app that closes a window and opens another no longer ends by itself, on our
  compositor** (T668, T766). An app that runs without a window could end as its window closed, or
  as it opened the next one, with the line "the toplevel is gone" or with none. It was a fault of
  the framework. Nothing to change in an app.

- **New. A piece of the shell that starts a program lets it come forward: `launchEnvironment()`**
  (T511; [app-structure.md](app-structure.md), "Launches"). Ask first thing in the press's handler
  and pass what it gives on in the program's environment:
  `const more = await launchEnvironment()`. For a `<ShellSurface>` only; from an ordinary window it
  is empty for now, and the program opens all the same.

- **Note. A new window nobody asked for opens under the one in use** (T511), without the keyboard, on
  our desktop. The development strip names its app under "Asking for attention". An app does nothing
  for it: one started from the strip or typed in a terminal opens in front, and so does a second
  window of the app that has the keyboard.
  - An app that opens its first window long after its start (over 10 s, or after you pressed something
    else) opens it behind.
  - A check that starts our compositor with several apps gets each a token for its window:
    `{"cmd":"test_token"}` on the control socket, handed on as `XDG_ACTIVATION_TOKEN`.

- **Note. An app that is open comes forward when the person asked for it, and only then** (T511).
  On our desktop, a launch from a press brings the app's window to the front with the keyboard. A
  launch nobody pressed for leaves it where it is, asking for attention. An app does nothing for
  either.

- **New. Opening a file in another app: `@rouge-kit/apps`** (T625;
  [packages/apps/README.md](../packages/apps/README.md)).
  - `openFile(path)` opens it in the default app for its kind, `openFileWith(path, appId)` in a
    chosen one, and `appsForFile(path)` gives the apps for the Open With menu.
  - Each answers what became of the request by name, and never tries a second app. With several
    apps and no default it answers `needsChoice` with the apps: there is no chooser yet.
  - `appsForFile` says whose choice the default is (`defaultFrom`: `person`, `system`, `onlyApp`), or
    the `reason` there is none. With `choicesUnreadable`, do not offer to save a choice.
  - An answer can take about 35 seconds when a disk or an app does not answer: show that the app
  - An answer can take about 45 seconds when a disk or an app does not answer: show that the app
    waits. A `signal` gives the request up.
  - An app is offered only for the kinds its entry declares by name: `image/*` counts for none. An
    editor that declares `text/plain` is offered for scripts and JSON too, by the system's own list.
  - An app started by its command cannot be given a name that is not text: the answer is
    `nameNotCarried`. An app reached on the bus can, ours included (T663).
  - An app opened this way is a service of its own: it goes on when yours ends, and has none of your
    app's folders or variables.
  - An app that opens only what is in Home says so: `refused`, with the reason `notInHome`.
  - A file in `/tmp` or `/var/tmp` is given to no app, which may have a folder of its own there: `refused`,
    with the reason `temporaryFolder` and no `app`, from `appsForFile` too. Say that a copy elsewhere opens.
  - To use it: add `"@rouge-kit/apps": "*"` to the app's dependencies, run `npm install` at the
    root, and build the native module again.
  - A command typed in a terminal is asked for too: `kit-react start` of an app that is open brings
    it in front of the terminal, unless you typed on meanwhile.

- **Note. React's transitions and `Suspense` work; before, using one ended the app** (T733):
  `startTransition`, `useTransition`, `useDeferredValue`, `useActionState`, `useOptimistic`,
  `Activity`, and a `Suspense` boundary whose data comes late.
  - How an app loads its data is as before: controller hooks and live queries
    ([app-structure.md](app-structure.md)).
  - Put a `Suspense` boundary inside `<Window>`, not around it. React takes the effects of a waiting
    boundary's content down, so a window in one closes, and opens again when the data comes.
  - `<ViewTransition>` draws its children and animates nothing: motion is the elements' classes.
  - A ref on a `<Fragment>` stays `null`, and the app's log says so once. Put it on an element.

  - Known fault: when a boundary waits the first time it is shown, the elements of React's first try
    are never given back. Avoid it in an app that stays running, until T736 lands.

- **Note. Wi-Fi has our own drawing everywhere** (T676; `packages/icons`). `wifi` is the menu bar's
  fan of solid bars in place of Lucide's thin arcs. Nothing to change where an app draws it.
  - **New: the signal's strength.** `wifi` is the full signal, `wifiHigh` has one bar unlit,
    `wifiLow` two, and `wifiZero` has none lit. The unlit bars are drawn faint, in the icon's own
    color. `wifiOff` is the same drawing with a slash.
  - These icons are only filled. They need no `isFilled`, in an `Icon`, a list or a menu; giving it
    changes nothing.
  - An app that kept its own copy of the menu bar's Wi-Fi drawing should use `wifi` instead.

- **New. Pictures and PDF pages an app did not make: `readPicture` in `@rouge-kit/pictures`** (T681;
  [packages/pictures/README.md](../packages/pictures/README.md)). For Files' thumbnails, Quick Look and
  Preview.
  - It takes an open file (`OpenFile`), a size in display pixels, the formats wanted and a signal, and
    gives a `DecodedImage` with the file's own size and its pages, or one word for why there is none.
    The base's picture helper decodes the file in a sandbox, never the app.
  - `noRoom` is no fault of the file: the app holds too many decoded pictures. Release some and ask
    again.
  - The caller closes the file, and keeps to one request for each picture being looked at and two for
    thumbnails (`isBackground: true`).
  - It answers `unsupported` where there is no helper: on macOS, in the canvas, and in a Flatpak until
    a later step. The size is points times `useDisplayScale()`.

- **New. `appFolders()` gives an app its own `data`, `cache` and `temporary` folders** (T757, D513), from
  `@rouge-kit/system` ([README](../packages/system/README.md#the-apps-own-folders)).
  - `cache` is `undefined` where the system gives the app none. The app then goes on with memory: it does
    not write such files in `data`, in the person's shared cache or in a folder it makes itself.
  - On the image the base names all three since 2026-12-24 (T756; until then `data` and `cache` were
    `undefined` there). An app that has a database keeps its path.
  - An app that starts programs: a tool for its own work inherits the folders, another app must not
    ([making-an-app.md](making-an-app.md#writing-it)).

- **New. An entrance can start a set time after its element appears: `enter-delay-40`** (T744;
  [motion.md](motion.md), "Writing it"). In milliseconds, beside the motion and the effect:
  `motion-appear enter-scale enter-delay-40`. For content that follows something else that moves.
  - The renderer keeps the time, so it is not late when the app is busy. Use it where you mount
    something from a timer so that it comes in a little later.
  - The element takes its place at once, is not seen while it waits, and can take the focus.
  - An exit has no delay, and `delay-*` is still an error.

  - `player.current` finds the session bus by itself in the same way (T719). With a bus that takes the
    connection and never answers it now says `noService`, after 3 seconds, and one player that never
    stops changing no longer keeps the others from showing.
  - Where the service does not say whether there is a battery, `power.battery` is `unknown`. Before,
    it read as "no battery".

- **Note. A table that is rendered again with nothing changed prepares no row again** (T734). Every
  render of a `Table` went over all its rows, three times as a folder of Files opened. It now does so
  only when `rows`, `rowKey`, `columns` or `isDisabled` is another object, or the selection or a
  picture differs.
  - Keep `rowKey`, `columns` and `isDisabled` outside the component, or in `useCallback` and
    `useMemo`: written in the JSX they are new at each render.
  - `selected` may be a new array each time: the same keys are the same selection. `picture` is read
    at each render as before, so a picture that arrives shows though `columns` is the same.

- **New. The picture of the song playing: `player.artwork` in `@rouge-kit/system`** (T677). Read with
  `useSystemValue(player.artwork)`, beside `player.current`: 128 by 128 pixels as `decodedImage` takes
  them, or `undefined`.
  - `player.current` has a new field, `track`, the song's number. Show a picture only when its own
    `track` is that one: it comes after the song.
  - Watch it only where it is drawn: each new song then starts a program.
  - The program that finds it is not in the image yet (T675): until it is, no song has a picture.
    First it takes one that a player sends inside its message, and a file of a sandboxed app's own;
    not a web address ([packages/system/README.md](../packages/system/README.md),
    "`player.artwork`").

- **New. A cell of a Table edited in its row: `edit`** (T754; `packages/components/src/table.tsx`,
  `TableEdit`). For a name changed where it stands, as Files' Rename:

  ```tsx
  <Table … edit={editing && {
    row: editing.id, column: "name", label: t`Name`, text: editing.name,
    initialSelection: { start: 0, end: stemEnd }, error, onChange, onCommit, onCancel,
  }} />
  ```

  - It lasts as long as you give it. `onCommit(text)` comes at Return and when the focus leaves the
    field (a press elsewhere, Tab); `onCancel` at Escape. To accept, give no `edit` any more: the
    table has the focus again. To refuse, keep giving it: the field keeps its draft, its caret and
    the focus, and `error` says why (T887; until 2026-12-26 this was `isInvalid`).
  - End it in `onCommit` itself when the write takes time, and open it again if the write is refused.
    An edit still given after a press on another row reads as refused, and that press selects nothing.
  - `onCommit` comes for an unchanged text too. A row that leaves `rows` takes its field with it, with
    neither call.
  - What starts it is yours: a command on Return (`file.rename`), enabled with one row selected.
    While it lasts, Return and Escape are the field's, and your commands of those keys do not run.
  - The canvas has it to try: "Table: a name edited in its row".

- **New. One row of a `TemplateList` drawn by React: `reactRow`** (T754;
  [lists.md](lists.md)). For a row that needs what a template cannot express, such as a text field.

- **Note. Starting an installed app again reaches the one that is open** (T661;
  [proposals/second-start.md](proposals/second-start.md)). A click on its icon arrives as an activate, a
  file opened with it as an open, as for an app of the image. Before, the second start found the name
  taken and ended. A launch from another app's sandbox is still refused.
  - Nothing to change in an app. Still to be tried on the image.

- **New. `Draggable`, the element that anything the user drags starts from** (T135, D233;
  [drags.md](drags.md)). It is at the pointer in the frame of each input, however busy the app is.
  - `const Knob = tiwi(Draggable)`, then `place`, `handle` (a ref to what is pressed; default: the
    element itself), `grab`, `constraints` and `onDrag={(e) => setPlace(e.placed)}`.
  - The constraints come from `@rouge-kit/react`: `axis`, `step`, `stops`, `within`, in order, the last
    one winning. The place they give is the one the app is told, so it keeps no limits of its own.
  - Use it in place of `onTrack` for an element that moves. `onTrack` stays, for a press that moves
    nothing.

- **Note. A table's columns stay at the pointer while they are resized** (T135), the header and every
  row together, however busy the app is. `onColumnResize`, `isResizable` and the limits are as they
  were.

- **Act. The `follow` prop is gone**, with the slider's `shouldFollowPointer` (T135). Use
  `Draggable`. No app on `main` used either.

- **Act. `WindowChromeContext`'s `onBarTrack` is now `barRef`** (T135): a ref the window frame fills
  with its title bar, to give a `Draggable` as its `handle`. Only a desktop that draws its windows
  itself used it.

- **Note. The slider's knob and fill stay at the pointer while the app is busy** (T135). Nothing to
  change; its value, its keys and its look at rest are as they were.
- **Note. The arrows go on from a selection the app sets** (T763). In a `List` or a `Table` given
  `selected`, the first Down went to the first row and the first Up to the last, whichever row was
  selected. They go to the row beside it now, at opening and after the app selects another.
  - With several rows selected they go on from the one last clicked or moved to, else from the last
    in `selected`. With none selected, Down goes to the first row, as before.
  - Such a list focused from the keyboard shows the focus on the selected row, not a blue ring
    around itself.

- **Note. No blue ring around a menu or a web view after a key press** (T697). The renderer draws a
  ring of its own, blue and 3 points wide, around an element that takes the focus and says nothing
  about it. `Menu`, `ContextMenu`, `Select`, `MenuBar` and `WebView` had it; they draw none now.
  - An element of your own that takes the focus (`focusable`, `onPress`, `tiwi(Pressable)`) still
    gets it if its style says nothing. Give it `focus-visible:ring-2` and `ring-focus-ring`.

- **New. An app can declare that it opens only what is in Home: `kit.opensWithin`** (T630;
  [app-structure.md](app-structure.md), "Launches"). For Files, which shows Home and nothing else.
  - In the app's `package.json`, beside `opens`: `"opensWithin": "home"`. Without it nothing changes.
  - An open of a path outside Home, or of a link that leads out of it, is refused before any of the
    app's code runs and brings no window forward, whether the app is running or not.
  - The program that asked gets the error `com.rougeos.Launch.NotInHome`, "this app opens only what is
    in Home". It names no path. `kit-react start --open` prints the same and ends with 1.
  - A path in Home that is not there is still `com.rougeos.Launch.Unreadable`.
  - Keep the app's own checks: a link can change after this one.

- **Note. A web view that takes another's place is told its size** (T688; [web-view.md](web-view.md)).
  Two `WebView`s that take turns in one place under one `testID`, as tabs do, left the second blank,
  or at the size it last had, until the window was resized. It is now drawn at the box's size. An app
  that gave each its own `testID` to get around it may go back to one.
- **Act. The framework's own defaults are the standard motion now** (T291, D229;
  [motion.md](motion.md)). An app that sets nothing gets it:
  - An element with an `enter-*` or `exit-*` and no spring of its own appears in 0.25 s and leaves
    in 0.2 s, on springs with no bounce. It was 150 ms ease-out and 120 ms ease-in.
  - A dragged element whose `drag` names no spring returns in 0.3 s with no bounce. It was 0.5 s,
    passing its rest by about 7%.
  - The `layout` prop moves in 0.3 s with no bounce. It was 0.45 s, bounce 0.2.
  - A CrossFade's box moves on `motion-resize`, 0.3 s with no bounce. It was `spring-settle`.
  - An AnimatedNumber is unchanged: it stays on its own `spring-settle`.
  - **To do:** a box you gave `spring-settle` so that it follows a CrossFade takes `motion-resize`
    instead, or it drifts from what it follows. No app in this repository does. A box that follows
    an AnimatedNumber keeps `spring-settle`.
  - An element that only appears and leaves needs no `motion-*` class.

- **Note. A scroll area appears and leaves on its own motion** (T291). An `enter-*` or `exit-*` on
  a `scroll` or a virtual list that draws its scroll bar played on a spring of 0.3 s, whatever its
  `motion-*` class said. It now plays on the class, or on the default. Nothing to change in an app.

- **New. To the Trash and back, never replacing anything: `moveToTrash`, `putBack` and
  `readTrashRecord` in `@rouge-kit/fs`** (T784; [packages/fs/README.md](../packages/fs/README.md)).
  - Over a Trash folder the app has open, in the freedesktop layout. One item a call.
  - The record also holds the identities of the item and of the folder it came from. After a restart
    they tell whether the folder and the item are still the ones they were.
  - Another program's record says what it lacks; ask the person then.

- **New. Knowing later whether an item is still the same one: `identifyEntries` in `@rouge-kit/fs`**
  (T794; [packages/fs/README.md](../packages/fs/README.md)). For an app that remembers a file and
  must not take another of the same name for it.
  - `identifyEntries(directory, names)` gives the open folder's identity and one answer for each name:
    `identified` with opaque bytes to keep and compare, `missing`, `unavailable`, `invalidName` or
    `failed`. It opens nothing.
  - It stays through an edit in place, a rename and a restart. A save that replaces the file makes
    another item. On a USB stick, a share or a portal's document the answer is `unavailable`.

- **Note. An app may be quit and opened again as often as a person likes** (T693;
  [proposals/app-lifetime.md](proposals/app-lifetime.md), section 4). An installed app's unit had a
  limit on its starts: three a minute with `kit.runsWithoutWindow`, five in 10 s for the others. The
  next launch past it had no answer for two minutes. No unit has one now.
  - An app that runs without a window and crashes at every start is started again after 1 s, then
    later and later, 30 s at most. A launch does not wait for that: it starts the app at once.
  - A start by the bus whose calls were all refused, or that had none, waits 10 s for a valid one,
    not 60 s (the entries of T584 and T579 below say 60 s).
  - Nothing in an app changes. The unit is written by `kit-react`, so an app's own copy of an older
    one (`StartLimitBurst`) is to be written again.
- **New. `isFloatingPanel` on a view: a panel beside the work** (T102). A press on it does not reach what is
  under it, and leaves the keyboard focus where it is. Without it, a press on a control that takes
  no focus (`isFocusable={false}`) still takes the focus from the list or field that had it.
  `QuickLook` has it already.
  - A field in it still takes the focus. It does not place the view, draw it above others, handle
    Escape or close it, and it is not modal.

- **New. A List that is a window's sidebar: `isInSidebar`** (T691; `packages/components/src/list.tsx`).
  For a sidebar of conversations or mailboxes, drawn with `List` rather than `Sidebar`:
  `<List isInSidebar … />`.
  - Its rows fade out at both ends as the Sidebar's do. In a unified window it keeps 8 points under
    its last row at the end, and its scroll bar stops where the Sidebar's does. So give the pane no
    bottom padding of its own, and let the list run to the window's bottom.
  - Its first row keeps the List's own 3 points above it. The other lists are unchanged.
  - The Messages prototype uses it.

- **Note. An app with a private `/tmp` takes launches** (T661, T657). A program of the image whose unit
  says `PrivateTmp=yes` refused every launch, because it could not read who called. It now tells a
  caller by its user, its control group and its name. A sandboxed app's launch is still refused.

- **Note. A window's chrome now does show the blur of what is behind it, on our compositor**
  (T530). Since `translucent:` landed, the framework's own window background lay under the frame,
  so the tint was over that background and the chrome was one flat color. The background is now
  painted beside the window's material only. Nothing to change in an app.
  - A window is translucent from the first frame that has its content. Before, its first frames
    were the opaque form.

- **Note. A wrapping text breaks a word longer than its line** (T687). A file's name with no space
  ran on past its text's box and over the button beside it. It takes more lines now, in every text
  with `whitespace-normal` or `line-clamp-*`.
  - A line still breaks between words where it can. Only a word that does not fit a line by itself
    breaks, between whole characters: an accent stays on its letter, a joined emoji in one piece.
  - Give the text the whole string: nothing is cut or added, and a screen reader gets it whole.
    A title on one line keeps `truncate`.
  - The text needs a width to wrap at. Beside a button that is a `Column` with `flex-1`. The canvas
    shows it under Components, Text, "Text: long names".

- **New. A picture in the place of a table row's icon, and pictures from decoded pixels** (T642;
  `table.tsx`, `decodedImage` in `@rouge-kit/react`; [images.md](images.md), "Decoded pixels").
  - `const made = decodedImage({ width, height, rgba })` makes a picture of pixels decoded in another
    process: RGBA, straight alpha, sRGB, the top row first. It answers `{ kind: "decoded", image }`, or
    `corrupt` or `tooLarge` when the size and the bytes do not agree or are over the limits. The
    pixels are copied once: let the array go. Nothing is decoded in the app's process.
  - A table's first column takes `picture: (row) => thumbnails.get(row.path)` beside `icon`: a
    `DecodedImage`, or `undefined` for the row's icon. It is fitted whole in the icon's 16 pt box, at
    its own shape; no row is taller and no text moves. Ask the decoder for 32 pixels on the longer
    side. `picture` is read for every row at each render, so it looks a picture up and makes none.
  - When a picture arrives, put it in state and render: that row's record alone is sent. Keep one
    object for a picture; a changed picture is a new object, and writing over the array of an old one
    does nothing.
  - `<Image source={{ pixels: image }} label="…" />` draws one at any size, for a preview.
  - A border on any `Image` is now drawn over the picture, along its edge; an opaque picture hid it.
  - Pictures go when nothing holds them. For large ones, call `image.release()` in the handler that
    shows the next: what is on screen stays until that render.
  - With `onRowsInView` (below) Files writes: ask for the pictures of those keys, put each in a map
    as it comes, and drop the ones it no longer wants from the map.

- **New. The person's Projects folder: `projects` in `folders.standard`** (T689, D407), beside
  `documents` and `downloads` and under the same rules: a directory that is there now, strictly
  inside Home, links followed, never guessed by its name.
  - It is `undefined` for an account whose settings have no line for it (`XDG_PROJECTS_DIR`), as
    those written before the line existed: the app decides what to do then.

- **New. A window is first shown with its content, never blank; `<Window isLoading>` for an app that
  reads its data first** (T590; [app-structure.md](app-structure.md#when-the-window-is-first-shown)).
  - Every app has the first part with nothing to change: its window appears at its first render that
    has something in it, not before. An app that never renders anything shows no window, however
    long (the owner's choice), and its log says so after 1 s.
  - An app that reads a database or a folder first passes its controller's state:
    `<Window isLoading={folder.isLoading} onClose={…}>`. The window waits for it, 150 ms at most
    from the first render, then shows the loading state.
  - The loading state draws the window's frame and what is known, never an empty window: a new line
    of the review checklist.
  - A check that waits for an app's window now waits for its first content too.
  - The renderer's pin moves to the commit that holds a window's first frame
    (kit/patches/rune/README.md).

- **Note. `kit-react package` refuses an id of ours that has not exactly three parts** (T656, T661):
  `com.rougeos.<Name>`. Another installed app could take the bus name of a longer one. Starting such
  an app is as before, and so is packaging another author's app.

- **New. `kit-react package`: the folder an app's Flatpak is made from** (T656, D402, D406;
  [making-an-app.md](making-an-app.md#packaging-it)). It builds the app, writes the folder from the
  app's `package.json` and checks it. It installs and signs nothing.
  - Three new fields of the declaration, needed only by a package: `kit.summary` (one line),
    `kit.description` (a few sentences) and `kit.icon` (one square SVG drawing in the app's
    folder). An app without them builds and starts as before.
  - A new app gets all three from the template, with a placeholder icon. Files has them too, with the
    same placeholder until its own drawing lands (T224).
  - A production bundle (`kit-react build` too) no longer depends on the folder the sources are in.
  - A package is refused when `kit` holds a field that is not one, or asks for a permission: there
    is no word for one yet. **An app that will need one, the network included, says so in a task of
    area `kit`**, and the owner is asked.

- **Note. A picture shown twice stays when one of the two goes** (T102). Two `Image`s with the same
  `bytes` array share them. When one that had rendered more than once was removed, the other lost
  them too, and stayed empty from the next time it had to decode: a thumbnail shown right after
  another panel with the same one, or a row's after the panel closed and the row changed size.

- **Note. A key event says whether the key is repeating** (T102). `repeat` is on the window's keys
  and on `onKeyDown`, and a stroke's `doesRepeat: false` now counts.
  - No shortcut changes: a held key or chord acts at each repetition, as before (`Mod+Z` goes on
    undoing). A command that should act once a press says so in the shortcut table:
    `{ key: "Space", modifiers: [], doesRepeat: false }`, as Quick Look does.
  - **Act** for a table with its own `"file.quickLook": "Space"`: take
    `STANDARD_SHORTCUTS["file.quickLook"]` instead, or a held Space shows and dismisses the panel
    at each repetition.

- **New. `QuickLook`: a file shown over the window it is chosen in** (T102;
  [proposals/quick-look.md](proposals/quick-look.md)). Render it while shown, with the item, and
  `onStep`, `onOpen` and `onClose`; the app keeps the selection, and the list keeps the keys.
  - The app gives an open file, not a path (`open`), and a small picture it already holds
    (`thumbnail`, a `DecodedImage`, or `undefined` for the kind's icon). The panel closes the file,
    also when it comes too late.
  - The open file is `OpenFile` of `@rouge-kit/fs`, which `openRegularFile` gives. `open` is given a
    signal that fires when the item is no longer shown, for an open that waits.
  - Two standard commands: `ShowQuickLook` (Space), which the app handles in its list's scope, and
    `CloseQuickLook` (Escape), which the panel handles. Both go in the app's shortcut table.
  - A canvas entry gives its own pictures with `fake(useQuickLookPicture, …)`, as pixels and the size
    of the file they stand for (`{ pixels, originalSize }`), and wraps the screen in `<Preview>` so
    that the panel lies over the screen and not over the canvas.
  - Its look is plain until its design round is done (T650). It draws pictures only, in a fixed
    place and size, inside its window. The entry "Quick Look decodes nothing in the app" says how it
    reads a file now.

- **New. Space reaches the window's commands from a focused table or list** (T102). Until now it
  was dropped: a command bound to Space did nothing while a list had the focus. While a name is
  being typed (type-select), Space is a part of the name, so "my report" finds that file; a second
  after the last letter, or after an arrow or a press on a row, it is the window's again.
  - **Note** for a table with an `onKeyDown` of its own: it now sees Space too, before the table does.
  - `passKey(e)` of `@rouge-kit/react` is the call behind it, for an app's own element that takes a
    key only at times.

- **Act. Every Sidebar has the scroll fade, and its `scrollFade` prop is gone** (T539;
  `packages/components/src/sidebar.tsx`). The rows fade out toward the list's top and bottom
  instead of meeting a hard edge, with nothing to ask for.
  - Remove `scrollFade` from a `Sidebar` that has it. `ScrollFadeSizes` and `scrollFadeStyle` are no
    longer exported; a scroller of your own asks for the fade with the class `scroll-fade`, its
    sizes with `scroll-fade-*` (packages/style/README.md, "Scroll fade").
  - Remove the padding a pane gives above its sidebar (a `pt-1`, usually). The list starts on the
    content panel's top line, and its first section's title with it, so such a sidebar's rows move
    up by that padding. Left in place, the padding puts the list, its fade and its scroll bar that
    far below the panel's line.
  - New: `topInset`, the room above the first row, inside the list. Only for a sidebar whose first
    row is level with another list's (the Tasks app gives 7); without it, none.
  - A selected first row with no title above it has the top 4 points of its highlight softened at
    rest: the fade's 4 points at rest lie over it.
  - In a unified window the list keeps 8 points under its last row at the end, so do not add them.
  - The owner, 2026-12-22: "we should scrollfade in all sidebars"; and 2026-12-23, on the Tasks app
    and the Files prototype: "Your defaults here look good. ship it."

- **New. The person's Documents and Downloads: `folders.standard` in `@rouge-kit/system`** (T660,
  D407). Read with `useSystemValue(folders.standard)` in a controller of the app's: each folder's
  path from Home (`$HOME/user`) exactly as on disk, or `undefined` for none.
  - A path is given only for a directory that exists strictly inside Home, links followed to the
    real folder. A folder is never guessed by its name: an account whose settings name none has
    none.
  - The path is a string, or a `Uint8Array` where a name on it is not UTF-8.
  - It is `unknown` until read, and follows changes while watched
    ([packages/system/README.md](../packages/system/README.md), "`folders.standard`").

- **New. A move to another folder that never replaces: `moveWithoutReplacing` in `@rouge-kit/fs`**
  (T726; [packages/fs/README.md](../packages/fs/README.md)). The rename of the same package, between
  two open folders; `renameWithoutReplacing` stays as it is.
  - `moveWithoutReplacing({ directory, name }, { directory, name })` gives a `kind`: `moved`,
    `exists`, `missing`, `otherVolume`, `intoItself` (a folder, into itself or below), `unsupported`,
    `invalidName` (with `name`, `from` or `to`) or `failed` (with the system's `code`).
  - It never copies and deletes: what to offer on `otherVolume` is the app's. Two folders of one disk
    can answer it too, so do not tell the person "another disk".
  - It gives no access: the app needs its own to both folders.
  - The native module must be built again.
  - A Rust app has the same operation as `kit_core::fs::move_without_replacing`.
  - Also: `openRegularFile` answers `missing` for a document that is withdrawn while it is being
    opened. It said `failed` with `ENOSYS`, which means that `/proc` is not there.

- **New. Opening an item only if it is a regular file: `openRegularFile` in `@rouge-kit/fs`** (T690;
  [packages/fs/README.md](../packages/fs/README.md)). For an app that opens what a folder lists, to
  show it: a thumbnail, a preview.
  - `openRegularFile(directory, name)` gives a `kind`: `opened`, `notRegular` (a link, a folder, a
    pipe, a socket, a device), `missing`, `invalidName` or `failed` (with the system's `code`).
  - `opened` has `file`, an `OpenFile { fd, close }`, and `facts`: `dev`, `ino`, `size`, `mtimeNs`
    and `ctimeNs` as it was opened, to compare with `fstat` once the file has been read.
  - The app closes `file`, also after a failure or when it no longer wants it, and keeps the object
    for as long as it uses the `fd`.
  - On Linux a pipe or a device is never opened. A Mac cannot promise that: use it there on made-up
    files only.
  - The native module must be built again.
  - A Rust app has the same operation as `kit_core::fs::open_regular_file`.

- **New. A rename that never replaces another item: `@rouge-kit/fs`** (T641, D505;
  [packages/fs/README.md](../packages/fs/README.md)).
  `renameWithoutReplacing(directory, from, to)` renames an entry of an open directory only if the
  new name is free, in one call of the system's, so a file another program creates meanwhile is
  kept.
  - `directory` is a `FileHandle` or a descriptor; each name is a string, or a `Uint8Array` for a
    name that is not text.
  - It gives a `kind`: `renamed`, `exists`, `missing`, `unsupported`, `invalidName` (with `name`,
    `from` or `to`) or `failed` (with the system's `code`).
  - An SMB share always answers `unsupported`, and so does NFS: neither can promise it.
  - On `unsupported`, tell the person: never fall back to a check and `node:fs`'s `rename`.
  - To use it: add `"@rouge-kit/fs": "*"` to the app's dependencies, run `npm install` at the root,
    and build the native module again (an older one makes the call reject, and says so).
  - A Rust app has the same operation as `kit_core::fs::rename_without_replacing`.

- **Note. Autocorrect also corrects the common slips: "teh" becomes "the"** (T343; the owner's
  choice; `crates/autocorrect/README.md`). On Linux, in a field that corrects (a `TextArea` as it
  is, or `spelling="correct"`).
  - A misspelling common in print, which the rule used to leave alone, is corrected when two
    letters are swapped or one is doubled or left single by mistake: "teh", "untill", "adress".
  - Any other word people use stays as typed, one letter from a common word or not: "wifi", "perf".
  - Nothing to change in an app. A field whose text is not prose still says so: `spelling="off"`.

- **Note. Another picture in the same place is drawn** (T672). An `Image` whose `source` changed
  while its box kept its size went on showing the old picture; one replaced by a new `Image` with
  the same `testID` and the same box stayed empty. Both now draw the new picture, from a file and
  from bytes.
  - An app that gave each picture a `testID` of its own to get around it may go back to one.
  - An `Image` that mounts with a picture another one already shows now loads too (`onLoad`).

- **Note. `enter-scale` and `exit-scale` are the standard's 4% now** (T291; [motion.md](motion.md)):
  they start from 96% of the element's size and end there, where they drew 90%. No control uses
  them. The point they turn about is `transformOrigin` in the element's `style`, the center unless
  given.

- **New. A text field that opens with part of its text selected: `initialSelection` on `TextInput`**
  (T639). For a rename field: "Book list.txt" shows with "Book list" selected, so typing replaces
  the name and keeps ".txt".
  - The app chooses the range, in the string's own indexes:
    `initialSelection={{ start: 0, end: name.lastIndexOf(".") }}`. For a name with
    no dot (`lastIndexOf` gives -1) or one that starts with its only dot (0), that is a caret at
    the start: give the whole name's length instead if the whole name should be selected.
  - The ends are clamped to the text and widened to whole characters as a person sees them (an
    emoji sequence, a letter with its accent). Equal ends place the caret there.
  - It applies once, at the field's first focus: `shouldAutoFocus`, Tab and a focus by code show
    it; a click places its own caret. After that the selection is the person's: a render, a new
    object or a new `value` does not set it again. To have it again, mount the field again (a new
    `key`).
  - Without the prop nothing changes. The canvas shows it under Components, Text input, "Text
    input: initial selection".

- **New. A table tells its app which rows are in view: `Table`'s `onRowsInView`** (T642;
  `table.tsx`). For work an app does only for the rows a person sees, such as a file's thumbnail.
  - `onRowsInView={(keys) => …}` gives the rows' keys in the order shown: every row at least
    partly in view, and at most two more just outside it. `[]` when the table has no rows.
  - It is called when those keys change: the table opens, scrolls, changes height, is sorted, is
    given other rows or another folder's. Never twice in a row with the same keys, and not at all
    while nothing changes.
  - During a fast scroll it is called as often as every frame. Bound the work in the app: keep only
    the last call's keys waiting, run a few at a time, and drop what left the view.
  - `TemplateList` has `onVisibleRange={(first, last) => …}`, the indexes alone, for a list of an
    app's own.

- **Note. An open on a slow disk no longer holds the app's other launches** (T584, step 3;
  [proposals/opens.md](proposals/opens.md), "A running app"). An open whose paths are not read
  within 20 ms is answered later, when they are (within 10 s as before), and the app takes other
  launches meanwhile. One such open at a time: another open that comes while it is read is
  answered `com.rougeos.Launch.Busy`, before anything of it is read, and `kit-react start` sends it
  again every 250 ms, within its 12 s.
  - An app's `onLaunch` may now see an activate or an action before an open that came earlier and
    is still being read.
  - An open being read when the app closes is answered `com.rougeos.Launch.Ending`, so the
    launcher sends it to the app's next process.
  - An open of more than 64 URIs, or of one over the length bound, is refused before any path is
    read; an open of no URI is an activate. An open whose reading fails inside the app (a fault
    of ours, not a slow disk) is answered `org.freedesktop.DBus.Error.Failed`, not `Stalled`.
  - At most four reads for launches are under way at once, those in flight counted with those
    stuck: with four, an open and a caller that must be looked under are refused `Stalled` at
    once, as before.
  - A start by the bus (`--from-bus`): a launch taken while its first call, a slow open, is read
    is its first launch, whatever the order. A start with no call opens nothing, even if it
    loses its bus connection at once. A call that comes once its quiet time is over is answered
    `com.rougeos.Launch.Ending`: our launcher sends it again, another caller must.
  - The renderer's pin moves to `c1ac1d45` (`pin-2026-12-23b`), for the bus library's deferred
    reply (kit/patches/rune/README.md); it also holds `b6b84cf9`, which changes nothing unless a
    host asks for it.
  - Nothing in an app changes.

- **Act, for an app's own checks. Test input goes through `kitapp.send_input(text)`** (T596). A
  check that sends lines to the session's virtual pointer and keyboard calls it, or `pointer`,
  instead of opening `$SESS_STATE/vinput` itself.
  - A send that fails prints `FAIL session.input` and the script goes on to its end, then exits 1,
    so the checks after it still print what they see. Before, a broken pipe there stopped the
    script.
  - With the tool gone, a send fails at once instead of waiting forever.
  - The tool (`tests/tools/vinput`) holds its FIFO open for writing too, so a line sent at any
    moment is read. Before, a line sent just as the tool reopened its FIFO could be refused
    (`BrokenPipeError`) or taken and lost.

- **New. `translucent:` and `isWindowMaterial`: the window's chrome over a blur of what is
  behind it, on our compositor** (T530). An element marked `isWindowMaterial` is the window's
  material. On our compositor the backend asks for a blur of what is behind the window, behind
  that element; while the compositor draws it, the window is `translucent`, which the
  `translucent:` variant reads (at the rank of `dark:` and `inactive:`).
  - Paint the opaque form by default and the tint only under `translucent:`. The app window's
    frame does it already: in the unified layout it is `bg-chrome translucent:bg-material`, marked
    by `WindowFrame` itself. Nothing to change in an app that uses it.
  - Never `backdrop-material` on such an element: the compositor blurs.
  - An app that paints its own root or sidebar with `bg-chrome` can add `translucent:bg-material`
    and mark that element, where nothing opaque of the window's lies under it. The blur is behind
    the whole window, so a sidebar over an opaque frame shows the frame, not the blur.
  - The compositor can turn its blur off for a while (its blurs failing): the window is told,
    and `translucent:` styles stop applying until it is back.
  - The inspect interface's `window` report gains `material` (what was told and the compositor's
    answer; null where nothing is asked). A check that compares the whole report must expect it.
  - Elsewhere (macOS, other compositors, the canvas) nothing changes.

- **New. The standard motion: six purposes as classes, each a spring with no bounce** (T291,
  D229; [motion.md](motion.md)). Something that moves names what it is doing and takes its class,
  the same in TSX and in Rust's `tiwi!`:
  - `motion-appear` (0.25 s) and `motion-appear-out` (0.2 s): a popover, menu, tooltip or banner
    appearing and leaving in place.
  - `motion-move` (0.4 s) and `motion-move-out` (0.3 s): a panel, sheet or column travelling.
  - `motion-resize` (0.3 s): a change of size or place in a layout, and what it pushes.
  - `motion-state` (0.2 s): a color, a check, a selection.
  - `motion-follow` (0.3 s): a release from under the finger.
  - `motion-dismiss` (0.4 s) and `motion-dismiss-out` (0.25 s): something cleared, and brought back.
  - The values are tokens in `design/theme.css` (`--motion-*`). Nothing bounces; the switch keeps
    its own motion. No control changes its motion yet: an app may start using the classes for its
    own motion instead of a `spring-*` or `duration-*` class.

- **New. The media player's track length and position** (T610, D228). `player.current`'s value
  gains `length` (seconds; `undefined` for a stream) and `position`, `{ seconds, rate, at }`:
  where the track was at `at`, the app's own `performance.now()` as the line came, moving at
  `rate` (0 when paused or stopped). [packages/system/README.md](../packages/system/README.md).
  - A new position comes with each change of track, state or rate and each seek, never while the
    track merely plays: the app advances it itself with `mediaPositionAt(position, length, now)`.
  - Advance it only while it is drawn: a timer at the step the text needs, started with the row
    and stopped with it. The README's `usePlayerTime` does so.
  - A player that buffers while it says it plays is ahead in the app until its next change.
  - **Note** for an app with a source of its own: `Source.read` now takes a second argument,
    `at`. A reader that ignores it needs no change.

- **New. A launch whose caller cannot be read in time is refused `com.rougeos.Launch.Stalled`**
  (T584, step 1; [proposals/opens.md](proposals/opens.md), the limits). An app's launches are
  bounded against one local client:
  - A caller whose own root is not the app's (a chroot, a mount namespace of its own) has its root
    looked under for a sandbox's mark. A look that does not answer within 200 ms is refused, and
    so is any such caller while four looks are stuck. An open while they are stuck is refused too,
    with the same error, saying that earlier reads still wait.
  - A caller that gets `Stalled` asks again later: nothing reached the app. Our launcher says so
    and ends, status 1. The launcher, a terminal and the shell share the app's root and are never
    looked under.
  - A caller is remembered by its name on the bus, allowed or refused. One that could not be read
    is refused again for a second without a question.
  - Nothing in an app changes.

- **Note. A start of an app's unit with no launch opens nothing now** (T584;
  [proposals/opens.md](proposals/opens.md), "An app the bus starts"). For an app without
  `kit.runsWithoutWindow`, its unit started by hand (`systemctl --user start app-<id>.service`),
  or by the bus for a message that is no launch (a ping, an introspection), shows no window and
  runs none of the app's code. It serves its name for 60 s, so a launch that comes meanwhile is
  still its first, and then ends.
  - To open an app from a terminal, run its launcher, as its desktop entry does (`kit-react start`
    in the app's folder, or the entry's `Exec`). It starts the unit and hands it an `activate`.
  - A kept app (`kit.runsWithoutWindow`) whose start was made for a refused call no longer ends
    after its 60 s. It goes on windowless, as at sign-in, so a start of it with no window that met
    that start in the meantime holds.
  - The 60 s are counted from the first refused call; later refused calls no longer move the end.
  - Nothing in an app changes.

- **New. System values: the media player shown, and pressing it** (T587, D228).
  `useSystemValue(player.current)` gives the player the bar shows, among those on the session bus
  (MPRIS): `player` (a number), `name`, `title`, `artist`, `state` (`playing`, `paused`,
  `stopped`), and `canPlay`, `canPause`, `canGoNext`, `canGoPrevious`. `isPresent: false` with no
  player; `noService` with no session bus.
  - The player shown is the last to start playing, and the one before it when it goes.
  - `useSystemWrite(player.current)` gives `set({ action, player })`, the action `play`, `pause`,
    `next` or `previous`, and `player` the number of the player it was pressed on: a press that
    lands after another player is shown is `superseded` and touches nobody.
  - The text is another app's: bounded, with control characters made spaces and the bidirectional
    controls dropped. The value changes at most ten times a second.
  - The package's README has an example controller, `useNowPlaying`: `kit/packages/system/README.md`.
  - Not on the image yet, as for the battery and the sound.

## 2026-12-22

- **New. System values: the sound output, and setting it with `useSystemWrite`** (T570, D228).
  `useSystemValue(sound.output)` gives the default output: `name`, `volume` (1 is full, above 1
  amplified, as volume controls show it), `isMuted`, and `isPresent: false` when the server has no
  default output. `noService` when no sound server or session manager answers.
  - `useSystemWrite(sound.output)` gives `set({ volume })` or `set({ isMuted })`, `isPending`,
    and `refusal`: the last write's `refused` (the service's words in `detail`), `unavailable`
    or `invalid`, until the next write.
  - A write is a request: show the value read back, never the one asked for. A write that waits
    behind another is replaced by the next of its kind (volume, mute), so a slider sends its last
    value and a mute made meanwhile is kept.
  - The package's README has an example controller: `kit/packages/system/README.md`.
  - Not on the image yet, as for the battery; it also needs the sound server's own tools there.

- **Act. Our apps' ids are under `com.rougeos`** (D227, T533). The placeholder `io.rouge` is
  gone from the framework: its own apps, the template, the docs and the tests now name
  `com.rougeos.<Name>`, and `APP_ID_NAMESPACE` is `com.rougeos`. An app whose `kit.id` is still
  under `io.rouge` must move it (`io.rouge.Notes` becomes `com.rougeos.Notes`), with every
  place that names it; until then the build warns that the id is outside our namespace.

- **New. System values: `@rouge-kit/system`, the battery first** (T570, D228). Read a system value
  in a controller hook of the app's own with `useSystemValue(power.battery)`, and fake the
  controller on the canvas. The value is `{ kind: "unknown" }`, `{ kind: "noService" }` or
  `{ kind: "value", value }`. A field the service does not know is `undefined`, never 0. No
  battery is a value (`isPresent: false`), not `noService`. A change shows at once.
  - The package's README has the fields and an example: `kit/packages/system/README.md`.
  - The values come from the framework's helper process, `kit-system`, which the package starts
    at the first watch and ends after the last. An app that reads no value starts nothing.
  - Not on the image yet: there, until the helper is in it, every value stays `unknown`.
  - The study named the source `power.displayDevice`; it is `power.battery`. The sound output and
    `useSystemWrite` came the same day, above.

- **Act. An app that opens files or folders declares what it opens** (`kit.opens`, T558;
  [app-structure.md](app-structure.md), "Launches"). An open launch of a kind the app does not
  declare is refused before any of its code runs, by the bus and by `kit-react start --open`; an
  app without `kit.opens` is given no `open` at all. Files declares `["inode/directory"]`, with its
  handler (T557). Also:
  - its desktop entry's Exec ends with `--files %F` (new: `kit-react start --files PATH...`, every
    argument after it a path, none included), and its unit starts with `--from-bus`: an app the
    bus starts for a refused call shows nothing and runs none of its code, stays 60 s for a call it
    takes, and then ends;
  - an open's paths are judged within 10 s; a disk or a network folder that does not answer by
    then is refused (`com.rougeos.Launch.Stalled`);
  - the argument after an option that takes a value is its value, never an option
    (`--app --open` is the folder `--open`);
  - a name that is not valid UTF-8 is refused on the bus (`com.rougeos.Launch.NotText`), and a
    real U+FFFD in a name is delivered as it is (refused by the command line only);
  - every visible start delivers exactly one first launch, `activate` or `open` (unchanged; now
    said and checked on each route).

- **New. A shell surface can take the pointer by regions, and reserve less than its thickness**
  (T555). `<ShellSurface pointer="regions">` lets presses through to the windows under it except
  on the elements inside it marked `takesPointer`; `reservedThickness` keeps windows out of only
  that part of the thickness, from the edge. For the menu bar, whose surface will be taller than
  the bar for what grows out of it. A piece declaring `takesSystemKeys` (with `readsShellFeed`)
  is told of the system keys and Caps Lock on the compositor's feed; only the menu bar does.
  Nothing changes for an app with a window.

- **Note. A kept app gives its JavaScript heap back at its last close** (T541). Nothing to change.
  An app that runs without a window now has its worker's heap collected once (the collection
  that gives its pages back), 50 ms after its window's tree is released, unless a launch, a
  window or the process's end comes first (an action that shows no window holds it only while it
  is handled). Files held 40 to 43 MB at rest after 60 closes with it, against 115 to 123 MB.
  Its price: a pause of about 8 ms with no window open, and perhaps 3 ms on the first open after
  a rest (not shown beyond the noise). What the app keeps across
  the close (a cache above the `<Window>`) stays and is not collected: keep only what makes the
  next window fast. The app's code never sees a `gc`. See app-structure.md, "An app that runs
  without a window".

- **Note. An app's unit follows its bus name** (T579): `kit-react service-files` writes
  `Type=dbus` and `BusName=` the app's id. A launch that comes while an app ends is held by the bus
  for its next process, where before it could hang and leave the app unopenable through the bus
  for two minutes. The service manager's stop, which follows the name's release at once, is the
  closing already under way: `onClosing`'s handlers run to their end, as before. So is the first
  signal during a closing that a signal began (a SIGTERM, then the manager's stop); the signal
  after it ends the process at once, where before the second did. A call that had
  already reached the ending process is answered `Ending`, with nothing of it judged (our launcher
  sends it again; T558's second review). Nothing in an app changes; an installed app's unit file changes with its next build.

- **Note. Fix: a kept app's start window no longer flashes while the app loads** (T569). Before, at
  a visible start, a first render without a `<Window>` (a root that returns null while it reads
  its data, the commonest pattern) hid the start window, and the `<Window>` showed it again. Now a
  visible start's window stays until the first `<Window>` claims it, and a close the person makes
  meanwhile is told to that `<Window>`. An app that relied on `render(null)` to hide the window at
  a visible start uses `<Window isShown={false}>` (new: `isShown`, default true; turned true, it
  shows the window). A windowless start is unchanged.

- **Note. An open menu, popover, select or context menu closes when its window stops being the
  focused one** (T560), as on the Mac: a press on the desktop, on another window or on a shell
  piece that takes the keyboard, or a window that opens and takes it. Each is asked to close as a
  press outside asks it (`onClose`), so nothing in an app changes. A dialog stays open (only
  Escape or its buttons close it), and a select inside it closes. A window that never had the
  focus (a picture, an off-screen snapshot) closes nothing. Under our compositor a press on the
  desktop, where no window or shell piece is, or on the background piece, now makes the window
  inactive (`inactive:` styles), where it changed nothing before; a press on the menu bar still
  leaves the focus where it is.

- **Note. Fix: a window closed before the app's first render** (T569). An app that renders late,
  after preparing its data (Files reads its first folder first), needs no change. Before, a close
  the person made before the app's first `render()` was lost: a kept app's first `<Window>` counted
  as open with no window there and a later launch showed nothing, and any other app ended without
  its `onClosing`. What `onClose` now guarantees, for an app that runs without a window: every
  close of the person's reaches it, once, including one made before its first render, which comes
  just after its first `<Window>` mounts. A launch to show the app that came before the close and
  still waited for the first `onLaunch` handler is dropped, so that the window stays closed. A
  launch after the close (a second start, an action) reaches `onLaunch` only once that `onClose`
  has run and rendered, so `onClose` comes first even when the window is shown again at once,
  and an action that shows nothing leaves the window closed. Any other app gets its `closing` (`closed`) as it renders, at most 2 s
  after the close, its window hidden meanwhile. `KIT_TRACE_WINDOW` traces the window's state
  ([environment.md](environment.md)).

- **Note. Fix: a text in a `CrossFade` longer than its room ends in an ellipsis** (T547). Before, it
  was drawn past its box, and an author had to pass `className="shrink"` (and still saw it drawn
  past, since its text did not shrink). Now the box, its layer and its text shrink by default, at
  rest and while a change plays (both texts are cut to the box). Remove a `shrink` passed for
  this. An element shown in a `CrossFade` does not shrink below its own size, and
  `AnimatedNumber` is unchanged (its digits never truncate).
  - For a row's author: while the text grows into all the room it has, the box and what follows
    it (a header's button) pass the room's end by the spring's own overshoot, 0.63% of the way,
    under a point for a title, for a few frames. Where a row clips its content, give it a point
    of room or do not clip it.

- **Note. A removed element's descendants let go of their handlers** (T541). Nothing to change.
  When a part of a screen was removed (a window's content closed, a list's row, a dialog), its
  outermost element was forgotten, but every element inside it stayed reachable with its props:
  about 1.7 MB of private memory a cycle in a kept app opening and closing a window of 1,000
  buttons. Now each is forgotten after the commit that removes it.
  - What an author can see: an event already on its way to an element inside a removed part (a
    press, a key, a scroll that crossed the removal) no longer calls that element's handler, as
    it already did not for the part's outermost element. A ref the app kept to a removed element
    still names it, as before; a measure of it answers nothing.

- **Note. Buttons on a window's material changed look** (T185; `material-context.ts`, the
  `material-control` tokens in `design/theme.css`). Nothing to change in an app.
  - The owner, 2026-12-22: "Ok. Ship it."
  - On the unified window's chrome (its bar, its sidebar, what is beside the content card), the
    light text button, the icon button (filled or bare), joined buttons and the segmented
    control are drawn in light as an opaque white with a short shadow, in dark as a translucent
    white that brightens when pressed, with a faint light top edge and no dark ring.
  - The window frame sets it; there is no prop for it. On the content card, in a popover or a
    dialog, and in a divided window, nothing changes.
  - Unchanged on the material for now: the search field and text fields, a select's trigger, the
    base and bare text buttons, and the light and accent icon buttons.
  - An app that draws its own button on the chrome with `tiwi(Pressable)` does not get the look:
    start from `bg-material-control`, `active:bg-material-control-pressed`,
    `open:bg-material-control-pressed` and `shadow-material-control`, or use a `Button` or an
    `IconButton`.

- **Act. An app's window size and title bar go in its package.json: `kit.size`, `kit.titleBar`**
  (T561; docs/shell-surfaces.md, "The app's id"; docs/app-structure.md, "The window's first size
  and its title bar").
  - What to do: move `--size WxH` and `--title-bar hidden` from your `start` and `dev` scripts to
    the `kit` section: `"size": [W, H], "titleBar": "hidden"`. Every way of starting the app then
    has them: `kit-react start` and `dev`, the unit and the desktop entry the image ships (which
    carry no window flag), a start by the session's bus, and a window a kept app opens again.
    Until you move them, a start that is not your script opens at 1000 by 760 with a title bar.
  - `size` is the window's first size, at least `minSize` on each side; an app that keeps its last
    size (D501) will restore that over it, once kit has the call for it.
  - The flags still go over the fields, for development. A malformed field or flag is refused at
    the start, with a message naming it.
  - A check that read `--size` from your `start` script (as Files' `test/check.py` does) reads
    `kit.size` instead. Kit's template and prototypes have moved.

- **Act. One material: `bg-material` with `backdrop-material`; `frosted-1`, `frosted-2` and
  `blur-popup` are removed** (T061, the owner's choice in its design round). A menu, a popup, a
  bar or a panel with something of its own behind it is painted `bg-material` over
  `backdrop-material`: white at 80% (`#1e1e1e` at 76% in dark) over a 30 pt blur with the
  backdrop's saturation raised 2.4 times; the two always go together. Replace
  `bg-frosted-2 backdrop-blur-popup` (and `bg-frosted-1` with a blur) by
  `bg-material backdrop-material`. None of the apps under `apps/` used the removed names.
- **Note. A window's content is `window-content`, and the chrome is the material made opaque**
  (T061). `WindowContent`'s card is `bg-window-content` (white; `#040404` in dark, where it was
  surface-1's `#121212`); a bar over that content takes its colour at 80%
  (`bg-window-content/80`). `surface-1` is unchanged for cards and panels. `bg-chrome` is now white
  in light and `#181818` in dark (it was `#ececec` / `#262626`): a window's chrome shows the
  material, opaque, until the compositor can blur behind windows (T530). An app that paints its
  own sidebar or root with `bg-chrome` (Tasks, the dev strip) follows with no change.
- **Note. The menu bar, an early version** (T430; `apps/shell-menubar`). Nothing to change.
  - A new shell piece: a black band 28 pt high along the top of the screen, its height reserved,
    never taking the keyboard. At its start, the system menu's place (the icon set's asterisk, a
    placeholder that opens nothing yet) and the focused app's name; at its end, the battery when
    the machine has one, then the date and time.
  - The name comes from the compositor's feed (`readsShellFeed`). Our apps are named from a small
    table in the bar (`focusedAppName.tsx`); any other app is shown by the id its window gave. An
    app that wants its name there sets the same `kit.id` it already declares; a new app of ours
    gets its line in that table until the shell reads installed declarations.
  - `kit/tests/lib/kitapp.py`: `App` takes `pass_fds`, descriptors the app inherits (the bar's
    check hands it a feed that way). A check that starts an app needs nothing new.
  - Its check is the behaviour part `menubar` (shard 1).

- **Note. A Sidebar with `scrollFade`: its rows start on the content panel's top line, and its
  scroll bar ends 2 points inside the panel's lines** (T298; `packages/components/src/sidebar.tsx`,
  `FADE_TOP_INSET`, `FADE_BAR_INSET`). Nothing to change.
  - The owner, 2026-12-22: "Let's go for Lines -2 for now." and "Let's do 0 for now."
  - The list's content inset above its first row is 0 (it was 4), so the first section's title
    sits 4 points higher. In the unified layout the bar's thumb stops 2 points below the
    content card's top line and 2 points above its bottom line (it was on the lines), which is
    10 points above the window's bottom. A Sidebar without `scrollFade` is unchanged.

- **Note. What surrounds an animated size follows only when given the same spring** (T532;
  docs/protocol.md, "Motion"). A `CrossFade` (with `resize` animated) moves its own size on
  `motion-resize` (`spring-settle` until 2026-12-23), an `AnimatedNumber` on `spring-settle`, and
  what is beside it in the same row follows. A box around it (a row centered in a wider box, a
  wrapper between it and its row) takes its new size and place at once unless the box is given the
  same spring too: give it that spring where it should follow.

- **New. A table's icon column can draw its icons filled** (T521; `table.tsx`, `TableColumn`).
  - Set `isIconFilled: true` on the column that has `icon` (the first): its icons are drawn as
    their filled twins, in the outline's place, size and ink, on a selection too. A glyph with no
    filled twin keeps its outline. Without it nothing changes. Canvas: "Table: filled icons".

- **Act. Removed: `TableColumn.tone`** (T523; `table.tsx`). Every cell of a table is now in the
  primary ink (the owner, 2026-12-22, in the Files round: "Let's have the table content text be
  white, not grey (change base component)."), which reverses the lighter columns of 2026-12-18.
  - What to do: delete `tone: "secondary"` from your columns; the type checker names each one.
  - A selected row keeps its ink and a disabled row its dimmed text, as before.

- **New. A table's icons can take a tone by row: `TableColumn.iconTone`** (T523).
  - `iconTone: (row) => "primary" | "secondary" | "accent"` on the column that has `icon`: the
    icon's ink at rest, `secondary` by default (today's look). A fixed set, never a free color.
  - On a selected row: on the accent (with the focus) the icon takes the selection's ink and on
    the tint the primary ink, as the text does; on a gray fill (the fill look, the accent without
    the focus, an inactive window) it keeps its own tone, so a selected folder stays in the accent.
  - Both are opt-in: an app's table keeps outline icons in the secondary ink until its column
    sets `isIconFilled` and `iconTone` (kit's Files prototype has not, and stays as it was).
    Canvas: "Table: filled icons".

- **Note. A table's rows have an 8 pt inset above the first and below the last** (T523; the owner,
  2026-12-22: "The table should have a little bit of y padding (change base component).", then
  "More y padding.").
  - It is inside the scrolling content: the rows scroll under the header through it, Home and End
    and the keyboard's move to the first or the last row show it, and the scroll bar's track keeps
    its ends. It is not a prop: an app that added its own padding around a table's rows drops it.
  - Row heights do not change (20, 24 and 28 pt by size). Pictures of tables move down 8 pt.

- **New. A shell piece's inspect tree holds its content, and the requests take a surface** (T543;
  `crates/backend-rune`, `docs/backend.md`, "The inspect interface"). For the authors of shell
  pieces and of their checks.
  - `tree`: each `shellSurface` node now holds the surface's content, as a window's tree does
    (roles, test ids, labels, states, bounds in the surface's points). A check finds a test id or
    reads a text in a piece with `find`, instead of reading the display's pixels.
  - `act`, `idle`, `drawn` and `snapshot` take `"surface"`, the surface's name
    (`app.inspect.idle(5, surface="menu-bar")` in `kitapp`). Without one they take the one surface
    shown, and answer an error when none or several are. Name the surface in a piece's checks, so
    that a second surface in the same app does not break them.
  - On a surface, `act` sends a press only, as a pointer press at the node; `focus` answers an
    error. `snapshot` answers an error: a surface's picture is what the display shows there,
    `kitapp.surface_picture(app, surface, rect, path)`, at the place the check gave the surface.

- **New. Launches that reach the running app** (T486, D225; docs/app-structure.md, "Launches").
  - On Linux an app with an id and a window is one process: it owns its id on the session bus. A
    second `kit-react start` of it hands the running process its launch and ends with 0, instead
    of starting a second process. Who starts an app twice on purpose (a check, a script) passes
    `--new-instance`; the test harness's session sets `KIT_NEW_INSTANCE=test` for every check.
  - `onLaunch(launch => …)` from `@rouge-kit/react` gives each launch: `activate`, `open` with
    absolute paths (`kit-react start --open PATH`, or `Open` on the bus), or `action` with one of
    the actions the app declares in `kit.actions`. The start's own launch comes first.
  - An app whose window is open has it brought forward; an app that runs without a window opens it
    in its handler.
  - What a caller may send is checked before the app sees it; a refusal is an error with its name
    for the caller. Not on macOS yet.
  - An `open`'s paths come as given, decoded but not resolved (`/a/b/../c` stays so): compare
    paths the app has opened, never their text.
  - An id whose unit name (`app-<id>.service`, escaped) is over 255 bytes is refused.

- **Note. Fix: a live query first read inside a transaction that fails no longer shows the undone
  write** (T509; `packages/live-query`). Nothing to change in an app's code, and a query may
  still be created (`useLiveQuery`, `LiveDb.entry`) while a write is open.
  - What was seen: a query first read inside `transaction`, after a write in it, kept what it
    read when the transaction threw. Its next read gave rows that were never saved, and a reader
    that subscribed to it kept them until the next write to its tables. Readers made before the
    transaction were not affected.
  - Now such a query is run again as the rollback happens: its next read is what SQLite holds, and
    a reader subscribed meanwhile is told. A nested transaction that throws does the same for
    what was read inside it, which then reads the outer one's state.
  - A query that cannot run after the rollback (it read a table the transaction made) gives its
    error to its readers. The caller of `transaction` always gets the transaction's own error.
  - A transaction that commits is unchanged: no extra run, and a query first read inside it shows
    what was committed. A workaround in an app (reading outside the write first) can stay.
- **Fix. A flick glides under Reduce Motion** (T469; docs/scrolling.md, "Under Reduce Motion").
  Nothing to change in an app.
  - With the system's Reduce Motion on, a list stopped dead where the fingers lifted, and did not
    stretch past its end. Now it glides, stretches and returns as it does with the setting off.
    That is on a touchpad, a mouse that scrolls with phases and a touch screen, on Linux and macOS.
  - The owner, 2026-12-22: "Glide as usual: the glide is the person's own gesture, not an
    animation we start".
  - What an app starts still jumps under the setting: a scroll asked by code, a scroll into view,
    a wheel click's smooth step, a fling asked by code.
- **Act. CrossFade's `whileChanging` is removed** (T342; D214, refined).
  - An app that passes it deletes the prop. Nothing else changes.
  - A change during a cross-fade now always waits for it to end and then goes to the latest:
    the behaviour the owner chose, and what the default did before.
  - The owner, 2026-12-22: "Ok yeah the held strategy is good. Ship it."
  - In this repository, the now-playing prototype's title was the one user; it now uses the
    control with no prop. There is no `apps/` folder on `main` yet, so no app uses it.

- **New. An app that runs without a window** (T486, D225; docs/app-structure.md, "An app that runs
  without a window").
  - Declare `"runsWithoutWindow": true` in the `kit` section of the app's `package.json`. The
    person's close of its window then closes the window and leaves the process, with everything
    the app holds (a cache, live queries, watches), so that its next window opens at once.
  - Render the window's content inside a `<Window onClose={…}>` from `@rouge-kit/react`. Rendered,
    the window opens; removed, it closes. In `onClose` the person has closed it: remove the
    `<Window>` (and retire the window, D501). One window at a time for now.
  - `onClosing` then gets `"quit"` and `"ended"`, never `"closed"`. `kit-react start --windowless`
    starts the app with no window, and `isWindowlessStart()` says so.
  - Who: our own system apps (Files first). An app without the field sees no change, and a
    `<Window>` in it only renders its content.
  - Not yet: a launch that reaches the running app (opening a folder in it), several windows, a
    status icon for apps that are not ours. They come as the next steps of
    `docs/proposals/app-lifetime.md`, section 9.

- **Note. Fix: a virtual list that does not move no longer tells its app its range again** (T471;
  `crates/backend-rune/src/rows.rs`, `report_range`). Nothing to change.
  - Before, a `VirtualList` or a `TemplateList` sent `onRange`'s event again at every build of
    its element, that is at every run of the view: one per commit anywhere in the app, and one
    per key while typing. Measured on 600 rows with a commit every 50 ms: 18 events a second, all
    the same range; Messages, sending in its long conversation, `[601, 600]` at each run of its
    view. The app's commits were not changed by it: no loop. Now the range is sent only when it
    changes.
  - At a list's end, the range is the last rows a viewport holds, ending at the row count. Its
    first row is never past its last: a list whose rows are taller than their estimate told
    `[627, 600]` before. The range is empty only for an empty list (`0, 0`).
  - Checked by the behaviour part `range` (`packages/components/test/range.py`).

- **New. A text area corrects a typing slip on Linux** (T343; D216, D221;
  `crates/autocorrect/README.md`).
  - By default a `TextArea` corrects (`spelling="correct"`), a `TextInput` only marks misspelled
    words (`"check"`), and a `SearchField` does nothing (`"off"`). A secure field is always off,
    whatever it is given.
  - What correcting does: when a word ends (a space, Return or punctuation), a slip is replaced
    only when one correction is near certain ("becasue" becomes "because"). Backspace or Undo
    right after gives back what was typed, and that word is then left alone in that place.
  - To turn it off in a field: `spelling="check"` to mark only, or `spelling="off"` for nothing.
    Do so for a field whose text is not prose, even in a text area (code, a list of names or
    identifiers). The Rust interface takes the same value.
  - Where: on our OS (and any Linux with the checker's dictionaries). On macOS nothing is
    corrected yet: the system's own correction is not built. The canvas entry "Text fields:
    autocorrect" stands a word list in for the dictionary there, as a dev setting.
  - In the apps today: the Tasks app's text areas (a new task's goal, the thread's message, a
    choice's text) and the Messages prototype's draft now correct on Linux; nothing changes for
    them on a Mac. The fields that already set `spelling="off"` are unchanged.
- **Note. The request `{"op":"lift-return"}` is gone** (T331). It set, for a whole process, how
  far a list springs on after fingers lift past its end; its earlier, deeper value was a switch in
  the canvas's "Glide and stretch" entry, which the owner removed (2026-12-22: "The native setting
  feels right: remove the switch"). A native list's return is now the only one, as it was by
  default. No app in the repository sent it; one that does gets an "unknown request" answer.
- **Note. The light window shadow is macOS's size, as the dark one already was** (T155;
  design/tokens.md, "The window's shadow against macOS's"). Nothing to change.
  - `shadow-window` in light is one layer, 0 18 41 at 42%: it reaches 51 points below the window
    instead of 83. `shadow-window-inactive` in light is 0 7 17 at 24%: a little darker and larger
    than before (18 points instead of 13). Dark is unchanged.
  - Every light picture with a window in it changes around the window's edge.
  - The largest window shadow is now 59 points in both appearances, so the compositor asks each
    window's shadow piece with room for 59 points instead of 104 (`SHADOW_REACH_MAX`).
- **Note. A text selection's highlight has square corners** (T207; docs/caret.md, "Selection").
  Nothing to change.
  - The owner, 2026-12-22: "Let's not round text selection."
  - Everywhere: within one line and over several lines, in text inputs, text areas and search
    fields, and in selectable text that is not a field. Over several lines the selection is still
    one shape, each line it runs past the end of still reaches the text's edge, and the highlight
    is still as tall as the line.
  - It is the framework's one look (a constant of the core, `theme::SELECTION_RADIUS`), not a
    prop or a token: an app's pictures of a selection change at its corners only.

- **Note. A click or a key right after another waits for the app's answer to the first** (T444;
  docs/threads.md, "Input in order"). Nothing to change; the renderer's pin moves to j for it.
  On Linux only for now: on macOS nothing is held yet.
  - Two clicks in one burst, the first enabling the control the second lands on, now both land;
    so does Space then Tab. Before, the second was judged against the tree from before the
    app's answer, and lost.
  - Typing does not wait when the app answers at once. A field whose change handler takes long
    gets the keys typed meanwhile in order, at the pace of its answers; a held key's repeats
    come one an answer.
  - Two clicks made 600 ms apart are two single clicks even when the app's answer let both go
    at once: clicks are counted by when they were made.
  - An input waits for the app's answer to the input before it, never for the events sent
    because something scrolled, loaded or was laid out: a list that sends its ranges without
    pause does not hold the keys typed beside it. `act` and `idle` wait the same way.
  - Checks: the inspect interface's `idle` waits for the app's answers and for held input
    (docs/backend.md). The test pointer tool (`tests/tools/vinput`) has a keyboard whose keys
    repeat (`key CODE down|up`).

- **Note. A behaviour part is a file of its own** (T436). A part of
  `packages/components/test/behaviour.sh` is now a file in `packages/components/test/parts/`,
  `NNN-NAME.sh`, that declares its name and shard (`part NAME SHARD`), may build its test app
  (`build`) and says how it runs (`run`). `tests/ci/behaviour-shards` is gone. Two branches that
  each add a part add a file each and no longer conflict. An app's behaviour check is added the
  same way ([making-an-app.md](making-an-app.md), "Checked in the workflow"). The parts are now in
  four shards, one more job a run on each architecture, for about 3 minutes off a run's verdict.
- **Note. Fix: on macOS a flick glides again after the fingers lift** (T457;
  `crates/backend-rune/src/platform.rs`, the renderer's patch `own-glide.patch`). Since the
  renderer's move to upstream's head on 2026-12-21, a list on macOS stopped where the fingers
  left it. Nothing to change in an app; [scrolling.md](scrolling.md#the-systems-momentum-on-macos)
  says what is done with the system's momentum.
- **Note. The app's language reaches the text engine** (T371, D217). The renderer sends it before
  the first commit and on each change (`onLanguageChange` and `languageTag` in `@rouge-kit/intl`;
  the protocol's `language` request). Nothing to change: the interface is in English today, so
  nothing drawn moves. With a language of its own, Han text takes that language's forms.
- **Note. A script that Inter lacks is drawn in the system's sans-serif face for it** (T371; the
  renderer's pin `pin-2026-12-22e`). On the image, Arabic, Hebrew, Thai and Devanagari came out in
  DejaVu Sans, FreeSerif or FreeSans, at the wrong weights; they now come out in their Noto Sans
  face at the weight asked. Nothing to change. The behaviour part `image-fonts` checks it against
  the image's own fonts.
- **Act. A command's id and a menu role are written in camelCase inside a part** (T094, D220;
  [commands.md](commands.md), "Ids"). The id stays lower case and dotted: `file.new-folder` is now
  `file.newFolder`, `go.enclosing-folder` is `go.enclosingFolder`, and the standard Select All is
  `edit.selectAll` (it was `edit.select-all`). What an app's author changes:
  - every `command("…")` id with a hyphen or an underscore inside a part, and the same id's key
    in the shortcut table (`defineShortcuts`) and its alternates;
  - `role("select-all")` becomes `role("selectAll")`; the other roles are one word and do not
    change;
  - a check, a test or a tool that names an id: the inspect document's `commands[].id`, a menu
    item's value (`edit.selectAll`, `go.place:documents`; the title after the colon keeps its
    hyphens), and a test id built from a value (`…-menu-file.newFolder`).

  The type checker refuses the old spelling where the id is written in the call, and the module
  throws as it loads, with the spelling to write:
  `kit: commands: "file.new-folder" is not a command id (D220: lower case and dotted, at least two
  parts, each starting lower case and holding only letters and digits, camelCase inside a part):
  write "file.newFolder"`.
- **Act. Two enabled handlers for one command at one depth throw in a development build** (T094,
  D220; [commands.md](commands.md), "Resolution"). An app that had such a conflict, which was
  only logged, now fails in development as soon as the commit that made it is done, with a
  message naming the command and the scopes. A release build logs it once, runs nothing and
  draws the command disabled, as before. A panel swapped in one commit, a list re-keyed and a
  strict-mode double mount are not conflicts. Two panels that each handle one command are not
  either, once each is a focus scope (below).
- **New. Focus scopes: two panels of one window, each with its own Delete or Select All** (T094,
  D220; [commands.md](commands.md), "Focus scopes"). `<CommandScope name="…" isFocusScope
  className="grow">` makes a panel that keys and the menu bar reach only while the focus is in
  it, or was in it last; a button or a context menu inside it runs its command whatever the
  focus. It draws one element (a column) around its children; `className` is that element's one
  adjustment in its parent's layout. The inspect document's new `focus` names the current panels.
  The canvas has a page for them, Focus scopes: two lists side by side. Note for the
  lock file: `@rouge-kit/commands` now depends on `@rouge-kit/style` (one line of
  `package-lock.json`).
- **New. A list or a table can take the focus at start: `shouldAutoFocus`** (T094), with a
  field's rule: as it appears, the first element of the change that asks, only when nothing in
  the window has the focus, never inside an `ignoresAutoFocus` container (a canvas entry). It is
  how a window names the panel it starts in. `autoFocus` on a host element is no longer for
  fields only: any focusable element may ask (docs/protocol.md, `autofocus`).
- **Note. `Table`'s `shouldAutoFocus` follows that rule now** (T094). It used to take the focus
  in any case, a canvas entry's included; no app of ours used it.
- **Note. The inspect interface's `act` acts on what the app has answered** (T440;
  `crates/backend-rune/src/inspect.rs`, docs/backend.md). Nothing to change.
  - An `act` now waits, up to 2 s, until the app has answered every event sent before it, then
    acts. Two acts back to back, the first enabling the second's control, used to be refused at
    times ("target declined action"); a check no longer needs a wait between them.
  - A refusal that remains says why, after 200 ms with nothing outstanding or after the 2 s.
  - Real pointer and keyboard input that comes before the app's answer is still judged against
    the tree from before it, and lost on a control that answer enables (T444, being designed).
- **Note. A part of the behaviour suite whose script stops says so** (T440;
  `packages/components/test/behaviour.sh`). A script that ends on an error or its timeout gets a
  FAIL line naming it, the error, its line and the last check it printed.
- **New. `corner-smoothing-bar-pill`: the longer, smoother end of the black pills that grow out
  of the bar** (T347; [design/tokens.md](../design/tokens.md), "The bar's black pills").
  - What it does: written beside `rounded-full corner-continuous`, each end of the pill runs 1.25
    times its half height along the long edge instead of once, its curvature growing from nothing
    where it leaves the edge; the tip stays round. It applies only while the radius is a pill's.
  - Where it is used: the overlay's pill and the now-playing pill that grow out of the black bar,
    and the liquid scene's pill, by the owner's choice (owner, 2026-12-22: "Let's go with 0.25
    for the bigger black pills. Let's keep what we had before for the rest."). It is not a general
    recommendation: every other pill (buttons, switches, badges, tracks) keeps `rounded-full`
    as it is.
  - The utility takes theme values only (`--corner-smoothing-*` in `design/theme.css`); there is
    no arbitrary `corner-smoothing-[…]` value, and Rust's `tiwi!` takes the same classes.
- **Act. A write an app holds is finished in `onClosing`, and nothing else runs as the process
  ends** (T432; [app-structure.md](app-structure.md#when-the-process-ends)).
  - What runs: `onClosing(handler)` from `@rouge-kit/react` is called once when the last window
    closes, when the app quits, and on SIGTERM, SIGHUP or SIGINT, with the reason `"closed"`,
    `"quit"` or `"ended"`. It returns the function that removes the handler.
  - When the process ends: once every handler has settled, or 200 ms after the event.
  - Nothing else runs at the end, on Linux or on macOS: not `process.on("exit")`, not
    `beforeExit`, and not code after `render`. An app that saved anything there lost it.
  - What to do: move such a save into a controller's effect with `onClosing` (the template is in
    app-structure.md), and keep writing as the person works. A crash, a kill or a power cut gives
    no event.
  - Signals: before, each of the three killed the app (in the worker model whatever listener it
    had registered). Now they end it with status 0, after the event. With the interface-thread
    model, an app's own `process.on` for one of them replaces the framework's catch.
- **Note. The canvas's control socket goes when the canvas closes** (T432): its socket file and
  session record are removed in the same event, and `control-closed` is logged with the reason.
  Before, both were left behind until the next session read them.
- **Note. `notifyOnNextCommit` answers every caller waiting for the same commit** (T349, T433).
  Before, only the last caller in a commit was answered and the earlier promises never settled.
  Nothing to change. `AnimatedNumber` now waits for this notice, so its queue counts from when a
  roll is on screen and not from the commit. A place's rolls are drawn at least 120 ms apart
  even on a loaded machine. A frame that the screen never shows (T442) is still not covered.

- **Act. One npm workspace, at the repository's root; our apps in `apps/`** (T244). The
  repository's `package.json` and its one `package-lock.json` hold the framework's packages and
  every folder of `apps/` (the pattern `apps/*`); `kit/package.json` and `kit/package-lock.json`
  are gone, and the packages are installed in the root's `node_modules`. A new app, from the
  root: `npx kit-react create apps/<name> --id com.rougeos.<Name> --name "<Name>"`, then `npm
  install` at the root, which adds the app's two lines to the lock (commit them with the app).
  `npm ci`, `npm test` and `npm run typecheck` still work from `kit/`. A checkout or worktree
  made before this, once, from the repository's root: `rm -rf kit/node_modules && npm ci`
  (`npm test` fails until then; on the Mac, `kit/apps/canvas/dev/build-mac` does both itself).
  The rest is in [making-an-app.md](making-an-app.md), "Where an app lives".

- **New. A piece of the desktop can read the compositor's feed** (T431; `readsShellFeed`,
  `shellFeed()`; [shell-surfaces.md](shell-surfaces.md), "The compositor's feed").
  - A piece that declares `"readsShellFeed": true` (with `hasWindow` false) gets `feed = yes` in
    its piece file, and the feed's descriptor from `shellFeed()` in `@rouge-kit/react`: today,
    which window has the focus.
  - Every other app gets `undefined`. Do not read `ROUGE_SHELL_FEED` from the environment: the
    launcher removes it.
- **Note. A child of a piece no longer inherits the names of the piece's descriptors** (T431).
  The environment an app's code starts with no longer has `WAYLAND_SOCKET` or
  `ROUGE_SHELL_FEED`, and both descriptors are close-on-exec. Nothing to change in an app.
- **Note. A transaction inside another is a savepoint, and a bigint works as a query's parameter**
  (T435; `packages/live-query`). Nothing to change: no app here nests a transaction or passes a
  bigint.
  - A `transaction` called inside another that throws now undoes its own writes, and only them.
    The outer one may catch the error and commit the rest; a table that only the undone part wrote
    is not published. Before, the undone part's writes were committed with the rest. An app that
    caught such an error and counted on those writes being kept would now lose them: none does.
  - A bigint parameter (`1n`) no longer throws in `useLiveQuery` or `LiveDb.entry`. `1n`, `1` and
    `"1"` are three queries with the same result; equal bytes (`Uint8Array`) are one query.

- **Note. The framework's checks draw less of the same thing** (T418). The pictures job draws
  the prototypes (`apps/prototypes`) at scale 2 only; the components, the Tasks app and the
  examples are still drawn at both scales. The conformance group `clean-install` loads every
  entry file after a clean `npm ci` and draws the first entry of each, through a new snapshot
  option, `kit-canvas snapshot --one-per-file`. Two behaviour parts changed shard (`settled` to
  shard 2, `switch` to shard 3). Nothing changes for an app; a check of a prototype that only
  scale 1 would show is now seen on the Mac or in the canvas, not in CI.
- **Note. Two fingers resting on the touchpad stop a glide, on Linux** (T449): our compositor
  now forwards the input library's hold (fingers down and still, about 40 ms after they land), and
  the renderer's Wayland seat takes a two-finger hold as a touchpad scroll's start, which catches
  a glide as a macOS touch does. One finger does not. A list springing back from past an end is
  held while the fingers rest, as on macOS in our framework. Nothing to change in an app. The pin
  moved for it (to `28df50bc`, tag `pin-2026-12-22f`, on T371's `32f51fd9`; `kit/Cargo.lock`
  changed). A new behaviour part, `hold` (shard 2, under our compositor only), checks it.
- **Note. A flick on Linux can go further than the finger moved** (T404): our compositor's
  mapping of a finger's travel can now grow with the fingers' speed (`set_scrolling`'s `top` and
  `v_grow`, desktop/compositor/README.md). Its default is unchanged until the owner has tried it on
  the hardware. Nothing to change in an app: the app still glides from what it receives.
- **Note. A flick glides the same however late an app reads it, on Linux** (T404): the renderer
  now times each Wayland scroll by the compositor's time for it, as it times one on macOS by the
  event's own time. Before, a busy app read a flick's movements together and its glide changed
  with the app's frames. The pin moved for it (to `de03c1af`, which holds this fix, `d86d455f`, and
  T410's; `kit/Cargo.lock` changed); nothing in an app changes.
- **New. A behaviour check of a flick read late** (`flick`, shard 2,
  `packages/components/test/flick.py`): three flicks sent under our compositor must each travel
  their expected distance, and as far when the app reads their movements a frame late, or all at
  once after the lift, as when it reads them at once.

- **Note. Live queries: a saved write is never reported as failed, and each query follows its own
  tables** (T394, T393, T396; `packages/live-query`). Nothing to change in an app that names
  every table its query reads.
  - `transaction` returns its value once the commit is done. A query that fails when it re-runs
    after the write keeps its last result, and `useLiveQuery` throws that error to its own
    component (its error boundary), as at its first run; the other readers draw the write.
    Before, the caller got an error for an edit that was saved, and a retry saved it twice.
  - A transaction that could not begin (a locked database) no longer leaves the next one
    running without a transaction.
  - Two readers of one SQL with different lists of tables are two queries: each re-runs on its
    own tables. A query that left out a table it reads may have been kept current by another
    reader that named it; it is not any more. Readers with the same tables, in any order, still
    share one query.
  - A write between a render and its subscription, from this app or another process, is drawn.

- **Act. A shell surface that reserves space declares its thickness** (T390): `thickness`, its
  size across its edge in points, beside `isSpaceReserved`
  (`<ShellSurface edge="bottom" isSpaceReserved thickness={33}>`). Its space then reaches the
  compositor with the surface's first commit, before it has drawn, so the session's first windows
  are never placed behind it. Without a thickness the surface is not shown, and a line says why.
  Content taller than the thickness is clipped, and said once. The development strip declares 33.
  The rules are in [shell-surfaces.md](shell-surfaces.md).

- **Note. A start that cannot load the app ends with one line and status 1** (T384). A bundle that
  is missing, unreadable or throws while it loads used to leave a process running with no window.
  It now writes `kit-react start: …` with the bundle's path and exits with status 1 within a
  second. Closing an app's last window also ends its process at once: code placed after the
  launcher's call no longer runs, and an app must not keep a write for that moment (T432 decides
  what an app may rely on there).

- **Note. An app at rest no longer wakes the processor 50 times a second** (T416). The thread
  that watches for an app that stops answering (`kit-busy`) used to poll every 20 ms in every
  process of ours, apps and shell pieces alike; it now parks while no script runs on the
  interface thread and no event waits for the app, and polls only while one does. An idle app
  went from about 39 wake-ups a second to about none. Nothing changes for an app: the busy state
  is noticed as fast as before. The inspect request `busy` also answers `watcher`
  (`parked`, `wakes`), and the conformance group `busy` holds both: a stall that begins while
  the watchdog is parked, and an idle app's wake-ups.

- **Act. The library's own words are messages, and its text props take `Text`** (T170, second
  stage; `Text` is `string | Msg` from `@rouge-kit/intl`). What an app changes:
  - `strings` and `Strings` are gone from `@rouge-kit/components`, and so is the `Sidebar`'s
    `strings` prop. A library word (Close, Search, No Items…) is a message like any other; an
    app will change it through its own catalog, when catalogs come (the plan's stage 4).
  - A text prop of a control (`label`, `title`, `subtitle`, `placeholder`, `emptyText`, any
    `…Label`) and a command's or a menu's `title` take a message: write `` t`…` ``.
  - Code that reads such a value back gets a `Text`, not a `string`. To show it as plain text,
    write `String(value)`; to make an id, a key or a test id from it, write `sourceOf(value)`
    (from `@rouge-kit/intl`), which gives the English as written, the same in every language.
  - Key names in shortcuts (Space, Ctrl, Esc…) are messages too; `formatShortcut` gives them in
    the app's language.
- **Act. The build reports text that is not a message.** Text drawn by an element, a string
  child, or a string given to a text prop (the names above, `alt`, `description`, `aria-label`,
  `aria-description`) outside `<Tr>`, `t`, `plural` or `select`:
  - an **error** in the component library (`packages/components/src/`);
  - a **warning** in an app;
  - nothing in a canvas entry (`*.canvas.tsx`) or a test, nor under `test/`, `tests/`,
    `entries/` or `examples/`.

  The level is decided in one place, `unwrappedLevel` in `packages/intl/src/transform.mjs`. A
  local named `t` in a file that imports `t` is also a warning: rename the local. The
  framework's own sources have none of those (`packages/intl/test/workspace.test.mjs` fails on
  one).
- **Note. The renderer moved to a newer upstream** (T042). Nothing in what an app writes changed.
  On Linux a window can now be drawn by the GPU through Vulkan; the inspect interface's `window`
  answer says what drew it (`drawnOn`). Spell checking uses the renderer's own engine.
- **Note. A finger scroll on Linux moves a list by the distance the finger moved** (T369); it was
  about twelve times too far. Nothing to change in an app.
- **Note. On Linux a window is never smaller than the minimum it states** (T410;
  [shell-surfaces.md](shell-surfaces.md), `minSize`). The minimum is `kit.minSize` in the app's
  package.json; without it, 420 by 400, or the size the window opens at where that is smaller.
  A size asked below it is given the minimum on that axis, and the app's log says so in one line
  (`kit: the window was asked to be 528x288 points and was given 528x400, …`). The inspect
  interface's `resize` now answers the size the window was given. On macOS a size asked is given as asked, below the minimum too: the minimum holds only a person's
  resize (checked on the macOS test VM, T410).
  A window cannot change its minimum while it is open; say so to the framework's coordinator if
  an app needs that (a compact mode, a panel that collapses).

## 2026-12-21

- **Act. Text is written localized from the start** (T170, D95, D217; `packages/intl`): `<Tr>` for
  text an element draws, `` t`…` `` for a prop, `` t.string`…` `` for plain text handed to code
  that is not ours, `plural` and `select` for counts and choices. No table of strings. The rules
  are in [component-style.md](component-style.md), "Text". A second stage is about to land: the
  library's text props take a localized `Text`, and a build check reports text that is not wrapped.
- **New. An app from the template** (T244): `kit-react create`, with the commands to run, check and
  build it, in [making-an-app.md](making-an-app.md). Apps of ours will live under `apps/` at the
  repository's root once the workspace has moved there; an entry here will say when.
- **New. Spell checking in text fields**: the `spelling` prop (`"off"`, `"check"`, `"correct"`) on
  the text controls. Autocorrect (`"correct"`) is decided (D216) and not yet built.
- **New. `CrossFade`**, the standard blur cross-fade between two contents (D214), and
  **`AnimatedNumber`**, a number whose digits animate when it changes.
- **Act. A pressable element of an app starts from `tiwi(Pressable)`** (D212); what a parent gives
  a pressable control goes through `PressableContext`. No spreading of props.
- **Act. An app's logic lives in controller hooks** (D209): `useName.ts` beside its component,
  `controller(function useName(…) { … })`; a canvas entry shows a screen over fake data with
  `<Fakes>`. The rules are in [app-structure.md](app-structure.md).

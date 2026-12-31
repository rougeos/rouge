---
id: T372
title: Settings app: the design (areas, layout, first screens)
status: in-progress
owner: Kit design agent (Settings, round 12)
area: kit
created: 2026-12-22
updated: 2026-12-30T14:25Z
waiting: the owner
preview: canvas kit/t372-settings-design: Settings: one subject an area; Settings: Account; Settings: Network; Settings: Keyboard and Language & Time; Settings: Screen; Settings: Screen, gone into one of several; Settings: Appearance; Settings: Wallpaper; Settings: Battery; Settings: Agents, a third tab or none (compare); Settings: Agents; Settings: Maintenance; Settings: search; Settings: at its smallest
priority: high
---

## Goal

The owner, 2026-12-22:

"Let's also start work on a settings app. Just the design for now, but have an agent map the core areas that we'll need to have settings for, mock up the initial screens and general layout, maybe get astra to generate icons where needed, and so on."

Design only: a map of the areas, the general layout, and the first screens as a prototype in the canvas, settled with the owner in a design round. No settings are wired to the system here.

What already bears on it:

- Settings ships in the OS image, with an accounts section that populates the apps, and the backup service inside it (specs/17-first-party-apps.md, D100).
- The form controls and the standard settings panel an app fills in are a queued framework task (T279); this design says what that panel must be able to hold.
- What the system already has or has decided that needs a place: display scale and its two ways (D-records of T268, T292), the touchpad (T370) and scroll feel (T369), Command or Control shortcuts (T094), the appearance other toolkits read through the portal (T340), accounts and sign-in, updates, autocorrect's switches and learned words (D216), languages (D217), the principles on background apps and on camera and microphone indicators.

The app itself, when it is built, is the apps coordinator's; this task is the design.

## Choice

Settings, iteration 9: three things to choose. Open Preview shows each side by side.

(1) The Screen page, and the way to choose the size. A: one page, with five pictures. B: a tab for each screen, with a slider under one large picture. C: a list to go into, with words over a real piece of a window. The page and the size can be mixed. I lean to A.

(2) The name for System & Updates. Two areas (Updates, and About This Computer), This Computer, Maintenance, or System. I lean to the two areas.

(3) The languages you type in: with the keyboard, and offered when you choose a new system language; or in Language & Time. I lean to the keyboard.

1. All three as you lean: A with five pictures; Updates and About This Computer; with the keyboard
2. Not all three: I say which in the thread

Lean: 1

## Answer

- 2026-12-29T07:15Z wrote: I gave feedback.

## Thread

- 2026-12-22T00:33Z agent, iteration 1: The first round: three ways to organize Settings, the macOS reference to beat, search, and the first screens.
  - First try: open 'Settings: ten rooms' and type, without clicking: dark, bigger text, mouse speed, rollback, agents. Return opens the first result with the setting marked. (I could not press keys here myself; if nothing happens until you click once, tell me.)
  - The test, 56 things people open Settings for, without search (steps in all, wrong first look, no obvious place):
  - Ten rooms: 77 steps, 0 wrong, 0 nowhere.
  - Home first: 71 steps, 0 wrong, 0 nowhere.
  - By what you want to do: 79 steps, 6 wrong, 0 nowhere.
  - As macOS does it: 79 steps, 6 wrong, 14 nowhere.
  - Caveat: I wrote both the rooms and the words people would look for, so the zeros are partly by construction; it needs a hallway test with people. The table is in AREAS.md beside the prototype.
  - Agents are in 'Apps, Agents & Privacy' (in the room's name), and typing 'agents' finds them in every candidate.
  - Also to judge: the pane layout (panels or the classic form), the area icons (colored tiles or plain lines), the display's size in five steps with its two ways of drawing.
  - your turn: which organization (my lean: ten rooms), and what in any screen is wrong?
- 2026-12-22T00:35Z agent, iteration 2: A small change while you look: in the sidebar, the line under each area that says what it holds now wraps to two lines instead of being cut, so it reads whole (it is what the test credits for 'no obvious place: 0').
  - your turn: the questions of iteration 1 stand: which organization (my lean: ten rooms), and what in any screen is wrong?
- 2026-12-22T01:19Z agent, iteration 3: The battery, as you asked: its level over time, what used it, and its health. See 'Settings: battery in each organization' and 'Settings: battery: an afternoon, ten days, a desktop'.
  - Two ranges, the last 24 hours and the last 10 days: the level with charging in a lighter green, and the screen-on time under it. Press an hour (try 3 PM) and the list of what used the battery shows that hour.
  - What used it: each app with its share and what it did, then 'The Screen and the System' for what no app can be given, with a note that these are estimates.
  - Health, where the battery reports it: a plain 'Normal', the capacity against when new, the charge cycles. Also 'Limit Charging to 80%', where the hardware supports it.
  - On a desktop with no battery, my lean: the room becomes 'Power & Storage' with the power mode and sleep only.
  - Search finds it from 'battery health', 'cycle count', 'battery usage', 'drain'. The test has two more items (what drained it this afternoon, is it worn out): one step in every organization.
  - your turn: do the charts read right, and is the desktop's room right?
- 2026-12-22T12:44Z agent, iteration 4: One more choice for you, from your answer on T343 ('We'll have a page in the settings, or about or something with all the notices').
  - I placed a Notices row (the licenses of the software and data the system ships) in About This Computer, which sits under Updates & Backup; typing 'licenses', 'open source' or 'legal' finds it. Only placed, not designed.
  - your turn: notices in About This Computer inside Settings, also reachable from the system's About window (my lean), or only in the About window?
- 2026-12-22T15:51Z owner: - Sidebar is too messy. No item should have a subtitle that takes two lines.
  - Content should be full height, like the messages app.
  - Have you looked at screenshots to tweak the result? Please be your own critique and do a first pass of improvements.
- 2026-12-22T15:51Z agent, state: working on it: one-line sidebar, full-height content, then my own critique pass from the stills; about 30 minutes
- 2026-12-22T15:55Z agent, iteration 5: Your three remarks, done. Open 'Settings: ten rooms' (and any other entry: all 19 changed).
  - Sidebar: every area has one line under its name, written to fit and never cut, naming what the title does not already say ('VPN, Sharing, Printers'; 'About This Computer'). Every row is the same height.
  - Content runs the window's full height, as in Messages: the card starts under the window's top edge, and Back and the page's name sit on the line of the window's lights.
  - My own pass, from the stills: the page's big icon and title are gone (the name is in that header), and so are the small tiles on each section heading. The only tile left is the area's, in the sidebar. An app's page now has Back, and no longer shows its size twice.
  - The test without search is unchanged for the ten rooms (79 steps, nothing with no obvious place). 'By what you want to do' lost 5 places with its shorter lines.
  - your turn: is the sidebar calm enough now, or should the second line go entirely?
- 2026-12-23T23:39Z owner: I'm not sure that all these groupings fully make sense. Get some review from other agents to tighten it up a little bit.
- 2026-12-23T23:39Z agent, state: working on it: other agents review the groupings, first without seeing ours, then I tighten them; about 20 minutes
- 2026-12-23T23:57Z agent, iteration 6: The groupings, after three other agents reviewed them: ten areas became fourteen, each about one subject. Open 'Settings: one subject an area'.
  - How they reviewed: they sorted all the settings into groups without having seen ours, criticized our ten areas, then said where they would look for 66 things in the new sidebar. The first place was right for 64 or 65 of them.
  - Now apart, because none of them put these together: Wi-Fi and Bluetooth, battery and storage, updates and backup, apps and privacy, the screen and the wallpaper.
  - Now together, because all three did: Wi-Fi & Network, Bluetooth & Printers, Storage & Backup. Encryption and saved passwords are in Privacy & Security.
  - Also moved: text size is beside the screen's size, turning the screen off is with sleep, and Start Over (reset, erase) has its own page.
  - Where they disagreed, I chose: the keyboard and the mouse stay together, and so do Updates & About.
  - The sidebar has names only. With the second line, fourteen rows need a window about 740 points tall, against 540, and things were found as often without it, though with less certainty. 'Settings: the sidebar's second line (compare)' shows both.
  - Smaller changes: Storage says '212 GB available to you' and its bar is your account's own; Battery & Power has a row for what the last sleep used; each Wi-Fi network shows its strength; 'Settings: updating apps automatically' is new.
  - The window's grays changed too. That is the desktop's current look, not a choice of this round.
  - Your turn: do these fourteen areas make sense to you? And names only, or the second line back?
- 2026-12-26T10:57Z owner: 1. I'm not sure we should use the small control size in settings.
  - 2. We should standardize that setting title + rows + extra text control.
  - 3. I think the titles might need to be left aligned with the text in the rows. Looks a bit busy right now.
  - 4. Hierarchy: accounts might need to be first, with maybe your own account info being very first like on mac.
  - 5. Grouping updates and about can make sense, but I might call it "System & Updates" instead. Also, too many items have "X & Y", let's see if we can find title that encompass both for more clarity.
- 2026-12-26T10:57Z agent, state: working on all five: regular-size controls, the library's own section control, titles in line with the rows' text, your account first, and shorter area names; about 30 minutes
- 2026-12-26T11:08Z agent, iteration 7: All five points are in. Open 'Settings: one subject an area'.
  - 1. Controls: every switch, menu, slider and button is the regular size now.
  - 2. One control: every group is the library's new section (title, rows, note under it), the same one Storage uses. The battery, the backup, the update and your account are rows of it too.
  - 3. Alignment: section titles and notes start where the rows' text starts. I also removed headings that only repeated the page's name or the row under them.
  - 4. Order: your own account is first, with your picture and name, then Accounts (online accounts, other people), then the rest.
  - 5. Names: System & Updates, as you said, now with About This Computer on the page. Twelve names had an '&' and three do: System & Updates, Keyboard & Mouse, Language & Time.
  - One word covers both for Network, Devices, Appearance, Privacy, Battery and Storage. Sound and Notifications are two rows, and so are Apps and Agents.
  - I tried single words for the other two as well, 'Input' and 'Region': three reviewers (agents, not people) were less sure what was in them.
  - Updating apps moved to Apps: with the new names, all three reviewers looked for it there.
  - New since last time: on Screen, one switch lets the screen and the keyboard light follow the light in the room.
  - Your turn: do the order and the names work for you, and is it calm enough now?
- 2026-12-27T02:27Z owner: - Much better. We're slowly getting somewhere.
  - The sections could maybe be a little more rounded.
  - Hierarchy is tricky to read when there's two different sizes of titles. Maybe the big titles need to be bigger?
  - I'm not yet convinced that having the different sections on top of each other in the same page that scroll is the way to do. Propose other options side by side (maybe tabs).
  - In general unbounded lists should only be used in the last section of a page. For apps for example, the default apps and updates should be before the full list of apps.
  - The grouping of internet accounts + local accounts makes no sense. Let's separate accounts and other users. Accounts can maybe be made part of Your Account.
  - The Your Account item looks 100% exactly like on macOS, we can maybe do something a little different here.
  - Two different pages have "start over". It should probably be in system & updates.
- 2026-12-27T02:27Z agent, state: seen, all eight: rounder sections, clearer titles, ways to split a page side by side (tabs among them), long lists last, accounts inside Your Account and other users apart, your account's row less like macOS, Start Over in one place; about 25 minutes
- 2026-12-27T02:39Z agent, iteration 8: Iteration 8: all eight points, and four ways to show a page's parts, side by side in the first entry.
  - The four are tabs, one page with bigger titles, the parts in the sidebar, and rows that go in. Each window is live.
  - I lean to tabs, and every other page uses them. Pages are short, there is one size of title, and a long list can end its tab.
  - The cost of tabs: of 58 things people open Settings for, 35 are one press away, against 50 on one long page.
  - Sections are rounder: 14 points, from 10.
  - Long lists are last on their page. Apps starts with the default apps and updates, and ends with the installed apps.
  - Internet accounts are a tab of Your Account, with sync beside your password. Other Users has its own row.
  - Your Account is now a row like the others, with your picture where the icon is.
  - Start Over is only in System & Updates.
  - Battery changed with this: what used it, and the graph, are on a Usage tab.
  - Your turn: tabs, or one of the other three?
- 2026-12-28T07:56Z owner: This is going in the right direction.
  - I'm not sure I love having shortcuts to different sections at the bottom... this gives multiple entry points to the same thing. Or maybe we should make it more clear that these are shortcuts to another section, and keep the name consistent with what we call that other section.
  - The light/dark appearance previews are kind of bad, and we leave tons of white space to the right, take inspiration from macOS.
  - Wallpaper options should have different collections to pick from, are there should be enough options in each collection that they scroll horizontally. Let's pull from Unsplash for actual photos (all 5k and then normalized size before bundling). Same picture on lock screen also needs to have a blurred/not blurred option.
  - The sync for "your account" should be a "coming soon" feature.
  - The Screen panel needs some love. I need to see what the arrangement editing will look like, what multi-display settings will look like. The size setting is a little bland, let's also take inspiration from Apple. Give me multiple options.
  - There's no reason for the order of volume/device to be inverted for output and input. Also, the top section should have a title.
  - When section rows are pressed, we should hide separators, like we do in other similar controls.
  - For trackpad/mouse: By Keyboard should just be auto.
  - No need for tabular numbers in section rows, unless they are clearly aligned with other numbers.
  - Separate "apps" into two tabs, with the first one having the app list.
  - Agents should have all settings, including managing which agent accounts are connected, just like for internet accounts.
  - For Battery, I might have usage in the first screen, with the mode, and apps at the bottom, and have health in its own tab.
  - System and Updates. It technically works, but I don't love that something called System and Updates takes you to Updates first. Should we call it maintenance or something? Give me options.
  - I liked when the "start over" options had an icon.
  - The keyboard languages are separate from the language & time settings. Many systems have that tension. Do you have other ideas or is this something we should just accept?
- 2026-12-28T08:09Z agent, state: seen, all fifteen; working on iteration 9. Screen, the wallpaper photos and Agents are the large ones: if they take longer than the rest, Screen comes as a second posting
- 2026-12-28T08:43Z agent, iteration 9: Your fifteen points, each in the canvas. The Screen page has three ways to choose from, and the screens can be dragged.
  - Your turn, three questions:
  - 1. Which Screen page, and which way to choose the size? My lean: A, one page, with its five pictures.
  - 2. Which name for System & Updates? My lean: two areas, Updates and About This Computer.
  - 3. Are the typing languages right with the keyboard? My lean: yes, with the bridge from Language & Time.
  - Screen: A puts the arrangement and the chosen screen's settings on one page. B gives each screen a tab. C is a list to go into, with arranging in a dialog. Each has its own way to choose the size, and the two choices can be mixed.
  - Not decided or not built, drawn only to be judged: the menu bar on every screen, and one screen showing the same as another.
  - Appearance: three larger pictures of this desktop that fill the row and follow your wallpaper and accent.
  - Wallpaper: five collections that scroll sideways, and the lock screen's picture blurred or not. The pictures are drawn stand-ins, because the photo site does not let automated readers in; where the photos come from is asked of you apart.
  - Names for System & Updates: four, side by side. With two areas, each opens on what its name says, for one more row in the sidebar.
  - Shortcuts at the end of a page: gone everywhere. The marked link, with the other area's exact name, is beside it to compare.
  - Typing languages: I would accept the split. macOS and GNOME part them too; Windows joins them. What the computer speaks is set once, and what you type in changes. The bridge: a new system language offers its keyboard with one press. The other idea, the same tab in Language & Time, is beside it.
  - Agents: three tabs. Accounts (add, sign in, what is used of each), Access (files, internet, each app) and Work (how many at once, spending, what they did, the key that stops them all). The limits and the spending are proposals; nothing of it is built.
  - Battery: Usage with the mode and the apps last, then Health, then Sleep. Apps: Installed, then Defaults.
  - Sound: device then volume in both, and Output has its title. Sync says Coming Soon. Command or Control follows the keyboard. Start Over has its icons again.
  - Rows: a pressed one hides the lines beside it, and digits are of equal width only where numbers stand under each other. Both are changes to the library, so every app gets them once this lands.
  - Not tried by me: dragging in a real window. I only have pictures of it. If a screen does not follow the pointer or lands oddly, tell me.
- 2026-12-29T07:15Z owner: Can you put the variants in a radio control or in multiple lines of tabs or something. Using the dropdown is annoying to quickly go back and forth.
- 2026-12-29T07:19Z agent, iteration 10: The pages are now tabs above the design, on several lines and always seen, so one press goes to any of them. The three questions above still wait for your answer.
- 2026-12-29T10:54Z owner: - We could maybe try something where we it only says "Account", and Other users is the 3rd tab in there.
  - In Wi-fi, the check for sign-in pages item is way too technical. Let's call it "help with public wifi or something".
  - In network: what's private networks?
  - For languages, let's just duplicate the "languages you type in section" in both "Keyboard" and "Language & Time", at the end in both cases.
  - Let's go with no shortcuts for now.
  - We also need to preview what search will look like. And because the nav design has changed, it's going to be at the top instead of above the sidebar.
  - Screen: let's go for a mix of A and C. But it will reconfigure based on the situation: if there's more than one display, show the arrangement (no need for the menu bar on every screen setting for now, let's default to yes), and under show the display list to navigate to each display (Like C). If there's only one display, no need for the arrangement section (no main screen either), and show the single screen settings directly inline. For the single screen setting, let's go with teh A option, where we see little mignatures of the screen. Let's use the real wallpaper for that + arrangement.
  - Agents: Add an agent should be closer to the actual accounts. The "Work" page doesn't really make sense. Let's go back to the drawing board on that.
  - Let's go with the maintenance option that starts on Updates.
- 2026-12-29T11:03Z agent: Seen. I am on all nine points now, as iteration 11.
  - I will post when it is on screen.
- 2026-12-29T11:10Z agent, iteration 11: Your nine points are drawn.
  - Account is one area: You, Internet Accounts, Other Users. System & Updates is now Maintenance and opens on Updates. No shortcuts.
  - Wi-Fi: the row is now "Help With Public Wi-Fi".
  - Private networks means this: your own computers and phones reach each other wherever they are, as with Tailscale. I renamed the row "Reach Your Devices From Anywhere". It is not built.
  - Languages You Type In ends both pages: the Keyboard tab (not Typing) and Language & Time.
  - Search is at the top right. Its entry shows: at rest, results, nothing found, and a result opened.
  - Screen: several screens give the arrangement and a list; one screen gives its settings on the page. The pictures use the wallpaper you chose in Appearance. It is still a drawing until we have photos.
  - Agents: "Add" is now with the accounts, and Work is gone. One choice for you, in "Agents, a third tab or none": A, nothing more (what agents do is in the Agents app). B, a Usage tab: what each account used, and a spending limit. C, a While Away tab: when it tells you, and sleep and battery. None of this is built.
  - I lean to A: one place to follow their work, and Settings keeps who they are and what they can reach.
  - your turn: A, B or C for Agents, and what is wrong elsewhere?
- 2026-12-29T11:11Z agent: Repaired: a screen's place now names the screen it stands beside, and the search field (now the small size) has room around it.
- 2026-12-30T11:39Z owner: - Let's have internet accounts be at the end of You.
  - Can we try 1px more of space between title and subtitle in the rows?
  - Help with public wifi desc is too long. Also, no semi colons.
  - Screen is good. But the scale picker looks too much like the theme picker. Let's have a zoomed out top left corner of a window maybe, with some text visible inside?
  - Appearance should have automatic first.
  - Wallpaper screen is good. Let's have an agent curate some high quality wallpapers on unsplash so that we also have real photos. Ideally in various dominant colors so that they can match accent colors. Let's scrollfade the horizontal wallpaper strips.
  - Keyboard: let's integrate typing into keyboard. Only three tabs.
  - The battery bar should look more like the storage bar.
  - Rest is pretty good.
- 2026-12-30T11:42Z agent, state: All of it is in hand: the changes on screen as the next round, and an agent looking for wallpaper photos.
- 2026-12-30T11:55Z agent, iteration 12: Your points are drawn. Press Open Preview.
  - Account: Internet Accounts is at the end of You. Two tabs are left, You and Other Users.
  - Rows: 1 px more between title and subtitle. It is a change to the shared row, so every app would get it. Keep it?
  - Help With Public Wi-Fi now says "Opens a café or hotel network's sign-in page for you." No semicolons are left in Settings.
  - Screen: the sizes are now the top left corner of a window with some text in it. A screen turned upright gets upright pictures.
  - Appearance: Automatic is first. The small windows also have our own window buttons now.
  - Wallpaper: the strips fade where there is more. Photos has its place and is empty until the photos are found.
  - Keyboard: three tabs, Keyboard, Trackpad and Mouse. Typing is a section of Keyboard, "Help While Typing".
  - Battery: its bar is the storage bar.
  - Your turn: is the 1 px right, and which for Agents? A: no third tab. B: Usage, what each account used and a limit. C: While Away, when it tells you. I would take A.
- 2026-12-30T14:25Z agent: The Wallpaper page has real photos now: 35, sorted by color. To choose from them, see the task "Wallpapers: curate real photos" (T2788).

## Done when

- [ ] A map of the areas: each area, what is in it, where the setting lives in the system today (or that it does not exist yet), and how macOS, GNOME, Windows and one tablet system group the same things; what we leave out on purpose
- [ ] The general layout as a whole-window prototype in the canvas, two or three candidates where the choice is real (navigation, search, how a pane is laid out), on fake data
- [ ] The first screens mocked up in the chosen layout: the ones a person meets first and the ones that are ours alone (accounts, backup, updates, display, trackpad and keyboard, appearance)
- [ ] Icons for the areas: a proposal of the set and its style, drawn where our icon set lacks them
- [ ] The owner has gone through it in a design round and said what is right; the map proposed to the coordinator as a spec

## Log

- 2026-12-22T00:05Z started
- 2026-12-22T00:07Z Started on branch kit/t372-settings-design (from main at 568ee781).
  - Reading the rules (design rounds, component style, app structure, review checklist) and the prototypes; the specs and decisions behind each area are being gathered for the map.
- 2026-12-22T00:07Z Owner, 2026-12-22, a note for the design:
  - "I find the macOS settings utterly confusing. We need to really find a way to crack a simpler organization structure and layout that makes it truly easier for people to find what they're looking for. Also: great, fast search."
  - So macOS's settings are not the model for the organization: the map starts from what a person is looking for, and the structure and the layout are the design problem of this task, with search as a first-class way in. Given to the agent.
- 2026-12-22T00:08Z Changed course on the owner's note (passed on by the coordinator): the organization and search are the design problem; macOS is the reference to beat, not the model.
  - Outline sent to the coordinator: a list of 52 things people go to settings for, three candidate structures (ten rooms; flat things; home first) tested against it, and search over an index of every setting.
- 2026-12-22T00:33Z preview: canvas kit/t372-settings-design: Settings: ten rooms; Settings: home first; Settings: by what you want to do; Settings: as macOS does it (reference); Settings: search; Settings: pane layout (compare); Settings: area icons (compare); Settings: Screen & Look; Settings: Wi-Fi & Bluetooth; Settings: Sound & Notifications; Settings: Keyboard & Mouse; Settings: Language & Time; Settings: Apps, Agents & Privacy; Settings: an app's page; Settings: You & Accounts; Settings: Updates & Backup; Settings: Battery & Storage
- 2026-12-22T00:34Z First round posted (iteration 1). Branch kit/t372-settings-design, commit 13f8a3b4 [skip ci].
  - 17 canvas entries under Prototypes/Settings: three organizations (ten rooms, home first, by what you want to do), the macOS reference, search, pane layout (compare), area icons (compare), and ten screens in the lead.
  - Map, comparison, test table, search index and the list for T279: kit/apps/prototypes/settings/AREAS.md.
  - Checked: type-check clean; every entry rendered off-screen in light and dark and read.
  - Not checked: typing with no click first (no synthetic input allowed here).
- 2026-12-22T00:34Z The coordinator rendered the round's 17 entries off-screen from 13f8a3b4 and looked at three (ten rooms, home first, search): they draw as described. Asked of the agent for its next push: plain names for two made-up devices, and the sidebar's second lines readable whole (they are cut in almost every row). Typing with no click could not be verified by anyone but the owner.
- 2026-12-22T00:35Z Coordinator's three changes done (b8f19190 [skip ci]): plainer made-up names; the sidebar's second line wraps to two lines and is never cut (iteration 2); where settings are stored is now an open point for the coordinators in AREAS.md, not an owner's choice.
- 2026-12-22T01:13Z Owner, 2026-12-21, to the coordinator: 'For the settings (but that might be an OS thing too), on laptops, it would be cool to have a battery graph with usage over time, and maybe battery health for supported hardware.'
  - Passed to the Settings design agent (a Battery screen in the prototype, over invented data: the level over the last day and the last ten days, what used it, and health where the hardware reports it) and to the base system's and the Mac hardware coordinators (who records the level over time, and what health the hardware gives).
- 2026-12-22T01:13Z For the Battery screen: the Mac hardware coordinator reports that the laptop gives capacity now against design capacity and a cycle count through the kernel's standard power-supply interface, and also charge limits there (a start and an end threshold), which would allow a 'limit charging to 80%' setting later. The base system's coordinator holds the data side as a task of its own, queued; the standard power service is in the image.
- 2026-12-22T01:14Z Owner, 2026-12-22 (passed on by the coordinator): "For the settings (but that might be an OS thing too), on laptops, it would be cool to have a battery graph with usage over time, and maybe battery health for supported hardware."
  - Adding it as the round's next iteration: level over two ranges with charging marked, screen-on time, what used the battery, health, a charge limit where the hardware supports it, and the desktop with no battery.
- 2026-12-22T01:19Z preview: canvas kit/t372-settings-design: Settings: ten rooms; Settings: home first; Settings: by what you want to do; Settings: as macOS does it (reference); Settings: search; Settings: pane layout (compare); Settings: area icons (compare); Settings: Screen & Look; Settings: Wi-Fi & Bluetooth; Settings: Sound & Notifications; Settings: Keyboard & Mouse; Settings: Language & Time; Settings: Apps, Agents & Privacy; Settings: an app's page; Settings: You & Accounts; Settings: Updates & Backup; Settings: Battery & Storage; Settings: battery in each organization; Settings: battery: an afternoon, ten days, a desktop
- 2026-12-22T01:19Z Iteration 3, the battery (09c7d1d8 [skip ci]): level over 24 hours and 10 days with charging marked, screen-on time, what used it per hour or day, health where reported, a charge limit where supported, and the desktop without a battery.
  - Two new canvas entries; the map's battery entry lists the data each part needs from the base system.
  - Charts drawn from views (no chart component in the framework); noted for T279.
  - Checked: type-check clean; both entries rendered off-screen in light and dark and read.
- 2026-12-22T03:24Z No word from the owner in the thread since iteration 1 (about 3 hours; iterations 1 to 3 posted). Listening on the task with tools/task listen.
  - The new rule on localized text applies to the prototype's words (now in a local strings table); asked the coordinator whether to convert now or after the owner's choice.
- 2026-12-22T03:24Z The prototype keeps its words in a local table of strings, from before the localization package was on main. Ruled by the coordinator: it is converted to the localized form once the owner has chosen the organization, as the first step of verification, not in the middle of the round (it touches every file the owner is looking at, with nothing they would see change). Screens added during the round are written localized from the start.
- 2026-12-22T03:24Z Coordinator: the text is converted to localized form (Tr, t, no strings table) once the owner has chosen the organization, as the first step of verification. New screens added in the round are written localized from the start.
- 2026-12-22T03:42Z Sent the apps coordinator (T398, pages owned by system components) the design's model and search's static fields; told the coordinator the contribution model leaves the layout as it is.
- 2026-12-22T06:53Z From the OS coordinator, 2026-12-22, for the Updates screen when it is designed: the update command now reports everything Settings needs after a person went back to the previous version (what is running, staged and kept, which version was set aside and why, whether going back or installing again is possible). The fields are in os/docs/install.md, section 7. The owner's rule for it (D185): the version set aside is still shown as a possible update, with a big warning about what happened and no prompt to update. Not built yet: a way for an app to ask for these actions without being root.
- 2026-12-22T07:36Z For the Language screen, from the fonts work (T371): Chinese characters are drawn in a regional form chosen from a language. An app's own language decides it today; a person with an English interface who reads Japanese needs a list of preferred languages in Settings for the right forms.
- 2026-12-22T07:42Z For the Trackpad screen: 'Tap and drag' is a switch that is off by default (T370: with it on, every tap waits for a possible second touch, and the owner found the click late).
- 2026-12-22T12:44Z Owner, 2026-12-22, answering T343 on the data under attribution licences (D221): "We'll have a page in the settings, or about or something with all the notices."
  - So the Settings design owes a place for a notices page: every NOTICE of data and code we ship that is not under our own licence, readable in the product. Where it lives (Settings, or an About screen) is the owner's to choose in the design round; it is owed before a release.
- 2026-12-22T12:44Z From the OS coordinator, 2026-12-22, for the notices page: the image already keeps every licence text in one folder, one subfolder for each element, our own and the base's. The autocorrect data's two notices go there with the desktop pin that brings T343. So the page reads one folder and needs nothing new from the base; if it wants an index (name, licence, where the text is) instead of walking the folder, that is a task of area os from whoever builds the page.
- 2026-12-22T12:44Z Notices placed (commit on the branch, [skip ci]): a row of About This Computer, found by search from licenses, open source, legal, credits; put to the owner as iteration 4, with the About window as the other option.
- 2026-12-22T13:45Z The display's drawing way is taken out of Settings, as the owner chose on T292.
  - Owner (2026-12-22, on T292): "Let's do exact for now", and "No need to expose in settings though."
  - Screen & Look now offers the size in five steps and nothing about how it is drawn.
  - The open choice it was (AREAS.md §6, number 6) is gone; notices is now choice 6.
  - Commit 6f9f143d on the branch. All 19 entries render. The Screen & Look stills were checked in light and dark.
- 2026-12-22T15:51Z Owner, 2026-12-22, in the thread: "Sidebar is too messy. No item should have a subtitle that takes two lines. Content should be full height, like the messages app. Have you looked at screenshots to tweak the result? Please be your own critique and do a first pass of improvements."
- 2026-12-22T15:51Z Quiet because the round waits on the owner: iteration 4 is posted in the thread and nothing is owed by the agent until they answer.
- 2026-12-22T15:55Z Iteration 5 posted (owner's remarks of 15:51Z).
  - One-line sidebar lines written by hand; content full height as in Messages, with Back and the page's name on the lights' line.
  - Own pass: no page title block, no tiles on section headings, Back on an app's page, size shown once.
  - Test: ten rooms unchanged (79, 0 wrong, 0 no place); By what you want to do now 5 with no obvious place.
  - All 19 entries render; read in light and dark: ten rooms, updates, app's page, battery, pane layout, search, home first, by what you want to do.
- 2026-12-23T06:23Z Default apps, from the owner's answer on T572 (2026-12-23), recorded in AREAS.md (map only, no design change).
  - Owner: option 1, "Settings has common choices and a searchable list. Files can also change defaults."
  - Owner: "We will need to make sure that settings can be deeplinked by apps that want to invite the user to change a default app." Contract T646 (kit), Settings side T645 (apps).
- 2026-12-23T06:30Z Restarted after the session ended; the thread was read first and the owner has not written since iteration 5.
  - Sent the agent on T646 the ids of the panes and of the default-app settings, as a proposal: a link names a thing or a setting, never a room, since the organization is not chosen.
  - Told it what is missing: the list of file types has no id or drawing yet, and the framework cannot scroll to a marked row.
- 2026-12-23T06:41Z The keyboard backlight (T601) was missing from the design; it is now in AREAS.md, and not drawn.
  - Level, automatic adjustment, and turning off when the keyboard is idle; each shown only where the hardware has it.
  - The screens stay as they are until the owner answers iteration 5.
- 2026-12-23T11:01Z The owner, 2026-12-23, answering the review of Omarchy (T607), point 4: "Yes, let's have a comprehensive battery/power panel in settings." The point listed: battery health, what the last sleep used, a day of history, a charge limit. The graph and the health were asked for earlier; the sleep report and the charge limit are new. What the system records is T379's.
- 2026-12-23T11:34Z The canvas's zoom fix from main (T674) is on the branch, 5fe0aa16c [skip ci]: a zoomed page scrolls to its edges.
  - The open preview has it. The hot reload blanked the window for just under two minutes; the coordinator brought it back without closing it.
  - Type check clean. Zooming was not tried by hand. No screen of Settings changed.
  - From now on, before each iteration: check main for a newer canvas and take it the same way, then search the window's log for 'uncaught'.
- 2026-12-23T12:02Z From the coordinator (T498, the battery's live hook): the Battery screen gets canvas entries for what is missing: no battery, no history yet, no health figure, state unknown, service not reachable. Storage the same way. The layout of the round does not change.
- 2026-12-23T12:09Z What the battery and the disk cannot say is drawn: seven canvas entries over a copy of the battery hook's shape (T498). 548e71c3 on the branch [skip ci].
  - No battery: nothing about a battery on the page, and the room is Power & Storage.
  - No history yet: the live level, and one line in the graph's place.
  - No health figure: its rows are left out; capacity and charge cycles each stand alone.
  - Not known yet, and cannot be read: said in words, no reading; the preferences stay.
  - Storage: a part with no figure is left out and counted in Everything Else; no disk answer, no bar.
  - Search does not offer a row that is not shown.
  - Checked: type check clean; 26 entries rendered, 0 failed; the 19 of the owner's round are the same pictures, byte for byte, light and dark. The new ones are not in the task's preview.
  - Not in the design yet: what the last sleep used, from the owner's answer on T607.
- 2026-12-23T12:20Z Storage by app, file and user (the owner's ask of 2026-12-23, T802 and T803) is in the map as asked for and not drawn here; so is what the last sleep used (T607).
  - T802 draws the drill-down in its own worktree. The round's layout does not change.
  - The parts and rules it can match were sent to the apps coordinator.
- 2026-12-23T12:23Z The storage headline cannot stay as drawn ("212 GB free of 512 GB"): T803 measured that the disk's own free space is not usable, since it is handed to a signed-in person in advance.
  - Lean: the headline says what this person can still use, and the disk's size apart from it. File history has no figure yet, so its part goes until it has one.
  - Recorded in the map; the screen changes with T802's breakdown, after the owner has answered iteration 5.
- 2026-12-23T12:29Z T802's first storage samples read against this design; ten remarks sent to its agent.
  - Fits: the column, the groups, the rows, largest first.
  - To correct: the partial state contradicts itself (64 GB with no owner in the bar, 56 GB given to apps below).
  - To simplify: one look for a list on both pages, and an app's storage on the app's own page.
  - No change on this branch.
- 2026-12-23T12:37Z T802's storage pages reviewed again: they fit this design and are ready to show from this side. Advice: register them on T802, not here, and say there that the page around them still waits on iteration 5.
  - They come into this screen after the owner has answered iteration 5.
- 2026-12-23T13:02Z The Wi-Fi icon of the shared set (T676, on main) replaces this prototype's own at the next merge of main, with the iteration after the owner's answer.
  - Then the networks list also shows each network's strength, with the set's weaker-signal versions.
  - Not taken now: it touches the renderer's icon code, so the native module has to match, and it would change the pictures of the round.
- 2026-12-23T14:51Z On it again after the stop of 14:37Z. The owner has not written since iteration 5.
  - Iteration 6 is being prepared apart from the preview: the storage headline and bar from T802, what the last sleep used, the shared Wi-Fi icon with each network's strength. It is posted after the owner's answer.
- 2026-12-23T15:01Z Iteration 6 is ready and held: it is posted after the owner answers iteration 5. The preview still shows iteration 5.
  - Storage: '212 GB available to you', the account's own bar (T802's card), no File History in it.
  - Battery: a Last Sleep row under the history, absent with no battery or no record. Wi-Fi: the shared icon with each network's strength (T676).
  - Two faults found in the stills and fixed: the mark on a found setting stopped short of its panel's right edge (iteration 5 has it too), and 'sleep' would have put Last Sleep before Sleep After.
  - Checked: types, 26 entries drawn in light and dark, search over 1,279 words, and the test list unchanged (ten rooms 79 steps). Not checked: a live window, typing and zoom by hand.
- 2026-12-23T15:56Z Iteration 6, still held, now has the setting T852 asked for: Update Apps Automatically, with the words proposed there.
  - The line under the title says the state in the description's place, so the row keeps its height: saving, not saved, checking what was saved, cannot be read, service unavailable.
  - When it cannot be read there is no switch, only Turn Off and Turn On with neither chosen. A search result turns the switch itself only when its value is known.
  - Checked: types, 27 entries drawn in light and dark with the other 26 unchanged, and no first search result moved. Not checked: a live window.
- 2026-12-23T15:58Z Update Apps While You're Away now waits for the switch above it, as the apps coordinator answered: off, unreadable or not settled pauses every automatic app update.
  - Its switch then takes no press and keeps showing its own choice; changing the first never writes the second. It is marked as a proposal, since the update service has only the first switch so far.
  - Checked over the 24 combinations of state and value, in the page and in search. In iteration 6, still held for the owner's answer to iteration 5.
- 2026-12-23T18:03Z For posting iteration 6: the board's tool may refuse it because main's canvas has one change the branch lacks (T858). That change belongs to a merge of main with new framework code, so it is not taken by itself.
  - If T823's repair is not in by then, the iteration is posted with the tool's own option for this, which says so in the thread. The branch has the zoom's repair (T674).
- 2026-12-23T23:39Z The owner answered iteration 5: "I'm not sure that all these groupings fully make sense. Get some review from other agents to tighten it up a little bit."
  - Three reviewers that did not make the design get the settings as a flat list and sort them, and say where they would look for each of the test's tasks from the sidebar alone. Then they read our groupings and say what is out of place.
  - What they agree on goes into iteration 6, which waits for it.
- 2026-12-23T23:57Z preview: canvas kit/t372-settings-design: Settings: one subject an area; Settings: the sidebar's second line (compare); Settings: home first; Settings: by what you want to do; Settings: as macOS does it (reference); Settings: search; Settings: pane layout (compare); Settings: area icons (compare); Settings: Wi-Fi & Network; Settings: Bluetooth & Printers; Settings: Screen; Settings: Desktop & Appearance; Settings: Sound & Notifications; Settings: Keyboard & Mouse; Settings: Apps & Agents; Settings: an app's page; Settings: Privacy & Security; Settings: You & Accounts; Settings: Battery & Power; Settings: Storage & Backup; Settings: Updates & About; Settings: updating apps automatically; Settings: Language & Time; Settings: battery in each organization; Settings: battery: an afternoon, ten days, a desktop
- 2026-12-23T23:57Z Iteration 6 is posted (commit e6d7f9c76): the groupings, reviewed and tightened, as the owner asked on 2026-12-23.
  - Three reviewers in fresh sessions sorted 75 cards without seeing ours, criticized the ten rooms, and looked for 66 things in the new sidebar. The method, the counts and what was not followed are in AREAS.md, "The groupings, reviewed".
  - The areas are now fourteen: network, devices, screen, look, sound, input, apps, privacy, you, battery, storage, updates, language, accessibility. Two new things: sleep and reset. No setting id changed.
  - The first look was right for 64, 64 and 65 of 66 with names only. The prototype's own test: 70 steps for 58 tasks, 79 before.
  - Checked: types clean; 32 entries rendered in light and dark, 0 failed, and the same pictures from the preview's own worktree.
  - Not checked: a live window, and people. The reviewers are agents.
  - The branch's canvas lacks two commits of main's (T858, T439). Both come with framework changes, so with a merge of main and a new native module.
  - Waiting for the owner: do the fourteen areas make sense, and names only or the second line?
- 2026-12-23T23:58Z The map says what T646's links need from the design: Default Apps is a group with an id of its own, a page a link can open, and a row to bring into view. Links never name an area, so the areas can still move. Only AREAS.md changed; the preview shows the same.
- 2026-12-24T00:40Z Prepared for the next iteration, not in the preview yet: automatic brightness, as the owner settled it on T601 on 2026-12-24.
  - "Also, we'll have a setting to disable automatic brightness. Also: we'll remember keyboard brightness per user."
  - One switch in Screen, Adjust Brightness Automatically, for the screen and the keyboard's light together. It is absent where the light in the room cannot be read, and search does not offer it then.
  - The keyboard's light gets no settings of its own: its level is on the keys and is remembered for each person.
  - 33 entries render in light and dark, 0 failed; only the Screen pictures changed. Iteration 6 stays on screen until the owner answers it.
- 2026-12-24T00:45Z The automatic brightness row matches D300, and the map names what it reads from the power service: whether automatic can work, the saved value, and which of the two lights can follow the room.
  - Waiting with the rest of the next iteration.
- 2026-12-24T05:50Z For the page with the switch for updates (from Apps, T1260): the Settings root makes one `appUpdates(appsService)` and gives it to every reader of `useAppUpdates`, so that one connection serves them all. The code comes with the batch that holds the apps service.
- 2026-12-24T07:28Z Automatic brightness has its value on main now (T1137), and the design needs nothing more from it.
  - The line under the switch reads "The screen and any keyboard light follow the light in the room.", true on every computer, so the source need not say which light follows.
  - The map takes the row's rules from the source: no row where the computer cannot, the row disabled while the service is away, never Off; a refused change says "Couldn’t save this change."
  - Waiting with the rest of the next iteration.
- 2026-12-25T12:25Z For the battery page, both on main in the base system (5a715184c), told by the OS coordinator:
  - The battery's history survives a restart (T1537), read through UPower's GetHistory.
  - Each sleep is one line in /run/rouge/sleep/history, the newest 100, readable by every program: from, to, how it ended, the battery before and after, and what woke the computer (T090; specs/22-sleep-and-power.md, 12.6).
  - So the page can show use over time with the sleeps in it, and answer why the computer woke. Nothing of it is in the design yet.
- 2026-12-25T22:53Z For the About page: the system's version comes from the updater (`rouge-update status`, or its service once the Settings interface has it), in the form 1.<date>.<N>. The image's release file names no version any more (T568, OS, on main in 5501e726b).
- 2026-12-26T09:36Z The group of rows of the settings screens is now a part of the library (T1589: Section, SectionRow, SectionRows), in the next build. What this design takes over then, on its own branch:
  - ItemRows and the battery's health return SectionRows; FormRow's isFirst goes, a control that carries the row's name says isLabelOfControl
  - a part that is no row insets itself, since the panel has no padding any more; the form look without a panel keeps its own code
  - in a trial 58 of 64 pictures changed, by row heights: rows with a second line are 5 to 6 points shorter, a row under a line is 1 point taller; long names wrap where they were cut
  - the pictures are looked at anew before the owner sees them.
- 2026-12-26T10:57Z The owner answered iteration 6 in the thread, 2026-12-26T10:57Z:
  - "1. I'm not sure we should use the small control size in settings."
  - "2. We should standardize that setting title + rows + extra text control."
  - "3. I think the titles might need to be left aligned with the text in the rows. Looks a bit busy right now."
  - "4. Hierarchy: accounts might need to be first, with maybe your own account info being very first like on mac."
  - "5. Grouping updates and about can make sense, but I might call it "System & Updates" instead. Also, too many items have "X & Y", let's see if we can find title that encompass both for more clarity."
  - Iteration 7 answers all five. Point 2 is the library's Section (T1589).
- 2026-12-26T11:06Z Iteration 7: shorter names tried on three reviewers (agents), from the sidebar's names alone, 66 things to find.
  - One word wherever it says it all: first look right for 62 of 66 with each reviewer, and all 66 by the second look.
  - Broader words (Input, Region, Desktop, Power, Security, System): 61, 62 and 60, and less often sure.
  - Two misses are fixed: updating apps moves to Apps, where all three looked, and Appearance leads to the text's size.
  - Counted again with those two, and not asked again: 63, 64 and 64. The long names had 64, 64 and 65.
- 2026-12-26T11:08Z preview: canvas kit/t372-settings-design: Settings: one subject an area; Settings: Your Account; Settings: Accounts; Settings: Network; Settings: Devices; Settings: Screen; Settings: Appearance; Settings: Sound; Settings: Notifications; Settings: Keyboard & Mouse; Settings: Apps; Settings: an app's page; Settings: updating apps automatically; Settings: Agents; Settings: Privacy; Settings: Battery; Settings: battery: an afternoon, ten days, a desktop; Settings: Storage; Settings: System & Updates; Settings: Language & Time; Settings: Accessibility; Settings: search; Settings: home first; Settings: by what you want to do; Settings: as macOS does it (reference); Settings: area icons (compare)
- 2026-12-26T11:08Z Iteration 7 posted (710527d38): the owner's five points of 2026-12-26.
  - Checked: 35 entries drawn off screen in light and dark, none failed; the preview's pictures are the same as the ones looked at; types clean.
  - Not checked: a live window, and people instead of agents.
  - The library's section (T1589) has its title and note moved 8 points in, to the rows' text: 325d07fd2, a commit of its own on this branch.
- 2026-12-26T14:08Z For the Settings areas Language, Keyboard, Date and Time and About: since 2026-12-26 the computer keeps its language, its keyboard layout, its time zone and its name for good, through the usual system services (localed, timedated, hostnamed). What is kept and how it is asked for is in os/docs/computer-answers.md (T863, D421).
  - Read and set them there; Settings writes no file of its own for them.
  - Two answers of the first start are the computer's and not one person's: the page says which.
- 2026-12-26T14:14Z On main in 49a01ff0a: a section's title and its note start in line with the rows' text, the owner's remark.
- 2026-12-26T14:24Z For Storage: the disk's figures are in /run/rouge/space/<uid>.json (spec 26). From the base system's next landing (T803), shared can be missing for some seconds with shared_missing busy, as system already can. Show the last figure or Calculating, never 0.
- 2026-12-26T20:25Z The list of what the notices page has to show is in the repository now: settings-notices.toml, explained in kit/docs/notices.md (T1595). The page reads its content from there and from the license texts on the image (T1738).
- 2026-12-27T02:27Z The owner on iteration 7, 2026-12-27T02:27Z, in the thread: "Much better. We're slowly getting somewhere."
  - "The sections could maybe be a little more rounded."
  - "Hierarchy is tricky to read when there's two different sizes of titles. Maybe the big titles need to be bigger?"
  - "I'm not yet convinced that having the different sections on top of each other in the same page that scroll is the way to do. Propose other options side by side (maybe tabs)."
  - "In general unbounded lists should only be used in the last section of a page. For apps for example, the default apps and updates should be before the full list of apps."
  - "The grouping of internet accounts + local accounts makes no sense. Let's separate accounts and other users. Accounts can maybe be made part of Your Account."
  - "The Your Account item looks 100% exactly like on macOS, we can maybe do something a little different here."
  - "Two different pages have "start over". It should probably be in system & updates."
- 2026-12-27T02:39Z preview: canvas kit/t372-settings-design: Settings: tabs, and three other ways (compare); Settings: one subject an area; Settings: Your Account; Settings: Other Users; Settings: Network; Settings: Devices; Settings: Screen; Settings: Appearance; Settings: Sound; Settings: Notifications; Settings: Keyboard & Mouse; Settings: Apps; Settings: an app's page; Settings: updating apps automatically; Settings: Agents; Settings: Privacy; Settings: Battery; Settings: battery: an afternoon, ten days, a desktop; Settings: Storage; Settings: System & Updates; Settings: Language & Time; Settings: Accessibility; Settings: the other tabs; Settings: search; Settings: home first; Settings: by what you want to do; Settings: as macOS does it (reference); Settings: area icons (compare)
- 2026-12-27T02:39Z Iteration 8 posted: e7ec433b3 (prototype) and df26838d0 (library: a section's panel at 14 points, from 10).
  - Four ways to show an area's parts are drawn side by side: tabs (the lean), one page with bigger titles, in the sidebar, rows that go in. AREAS.md has the counts.
  - Also taken in: the system can neither show a known Wi-Fi password nor decide whether to ask before joining a new network, so neither is offered (T1919).
  - Checked: types, and all 37 entries drawn in light and dark with no failure. Not checked: pressing the tabs in a live window. The names Other Users and Internet Accounts were not put to the reviewers.
- 2026-12-27T02:40Z Two things wait for the owner's answer to iteration 8 (agreed with the kit coordinator, 2026-12-27).
  - The section's 14 points (df26838d0) stay on this branch until then. After it, they are one small change in the library, with its checks.
  - If the owner chooses tabs, a tab control becomes a task of its own in area kit: real tabs to assistive technology, the arrow keys, and the segmented control's look. The coordinator starts it at once.
- 2026-12-28T06:04Z priority: high
- 2026-12-28T08:03Z priority: cleared
- 2026-12-28T08:09Z The owner on iteration 8, 2026-12-28T07:56Z, in the thread, in their words:
  - "This is going in the right direction."
  - "I'm not sure I love having shortcuts to different sections at the bottom... this gives multiple entry points to the same thing. Or maybe we should make it more clear that these are shortcuts to another section, and keep the name consistent with what we call that other section."
  - "The light/dark appearance previews are kind of bad, and we leave tons of white space to the right, take inspiration from macOS."
  - "Wallpaper options should have different collections to pick from, are there should be enough options in each collection that they scroll horizontally. Let's pull from Unsplash for actual photos (all 5k and then normalized size before bundling). Same picture on lock screen also needs to have a blurred/not blurred option."
  - "The sync for "your account" should be a "coming soon" feature."
  - "The Screen panel needs some love. I need to see what the arrangement editing will look like, what multi-display settings will look like. The size setting is a little bland, let's also take inspiration from Apple. Give me multiple options."
  - "There's no reason for the order of volume/device to be inverted for output and input. Also, the top section should have a title."
  - "When section rows are pressed, we should hide separators, like we do in other similar controls."
  - "For trackpad/mouse: By Keyboard should just be auto."
  - "No need for tabular numbers in section rows, unless they are clearly aligned with other numbers."
  - "Separate "apps" into two tabs, with the first one having the app list."
  - "Agents should have all settings, including managing which agent accounts are connected, just like for internet accounts."
  - "For Battery, I might have usage in the first screen, with the mode, and apps at the bottom, and have health in its own tab."
  - "System and Updates. It technically works, but I don't love that something called System and Updates takes you to Updates first. Should we call it maintenance or something? Give me options."
  - "I liked when the "start over" options had an icon."
  - "The keyboard languages are separate from the language & time settings. Many systems have that tension. Do you have other ideas or is this something we should just accept?"
- 2026-12-28T08:39Z preview: canvas kit/t372-settings-design: Settings: one subject an area; Settings: Appearance; Settings: Wallpaper; Settings: Agents; Settings: Agents, Access and Work; Settings: Screen A, one page; Settings: Screen B, a tab for each screen; Settings: Screen C, a list of screens; Settings: Screen B and C, one of three screens; Settings: names for System & Updates (compare); Settings: the languages you type in (compare); Settings: no shortcuts, or a marked link (compare)
- 2026-12-28T08:39Z Iteration 9 is on the branch (bd84081a6), for the coordinator to look at before it is posted.
  - All fifteen points of the owner's answer are drawn; the canvas has 49 entries and all render in light and dark.
  - Looked at: every page in light and dark, and twelve pages in the smallest window (720 by 480).
  - Found and mended while looking: names cut on small screens in the arrangement, no room to see a screen land above another, long lines under rows, the languages one types in moved last on their page, an open area out of sight in a short sidebar.
  - The table of the test in AREAS.md had wrong totals for two candidates in earlier rounds; corrected.
  - Not verified: dragging in a real window, and the sidebar bringing the open area into view (an off-screen picture shows neither); the library's own check of the section, which runs on Linux only.
- 2026-12-28T08:44Z asked: Settings, iteration 9: three things to choose. Open Preview shows each side by side. (1) The Screen page, and the way to choose the size. A: one page, with five pictures. B: a tab for each screen, with a slider under one large picture. C: a list to go into, with words over a real piece of a window. The page and the size can be mixed. I lean to A. (2) The name for System & Updates. Two areas (Updates, and About This Computer), This Computer, Maintenance, or System. I lean to the two areas. (3) The languages you type in: with the keyboard, and offered when you choose a new system language; or in Language & Time. I lean to the keyboard. (1: All three as you lean: A with five pictures; Updates and About This Computer; with the keyboard; 2: Not all three: I say which in the thread)
- 2026-12-28T08:44Z Iteration 9 is posted and the three questions are asked (the coordinator looked at the pictures first and said to post it whole).
  - Two words changed before that: the store is called Software (D552), and no caption names a decision by its number. The branch is at f458d2a8b.
  - Next, ahead of the design: the pressed row's lines and the digits' width, alone on kit/t372-section-rows, with its Linux check in a hosted job.
- 2026-12-28T08:45Z The library piece is alone on kit/t372-section-rows, from today's main, at a3900c3f4: the pressed row's lines, isAlignedNumber, the change note, and a new check, section.press.lines.
  - Its four canvas entries were rendered off screen and looked at in light and dark: the lines beside a pressed row are gone, first, middle and last.
  - Two hosted jobs run the section's check: as it is, and with the line's rule taken out, which must be red.
- 2026-12-28T08:52Z The section's check is judged on hosted runners at d6241421f.
  - As it is: 18 passed, none failed (job 52259899479). With the line's rule taken out: section.press.lines is red and nothing else (job 52259907624).
  - The first pair of jobs was red in four places by a fault of the check itself: it looked for the line in the tree, which holds only what assistive technology reads. It asks what is drawn now.
  - The kit run of the branch is started, arm64 only.
- 2026-12-28T09:10Z The kit run of kit/t372-section-rows passed at d6241421f, every arm64 job (run 52260424842). It is ready for the coordinator to land.
  - A correction to the entry before: two of the section's four canvas entries had been looked at then, not four. All four have been now.
  - One small flaw found in the last: between two marked rows that touch, the panel shows for 1 pt at both ends of the line. A search marks one row, so it is seen only in the canvas and the test. Told to the coordinator, who decides whether it is closed first.
- 2026-12-28T09:11Z A correction to the entry before: the gap between two marked rows does show in Settings. When a search leads to a list, every row of the list is marked, so rows that touch are. The coordinator was asked to hold the landing.
  - It is closed at 714666fca on kit/t372-section-rows: rows marked together are one tint, with no line between them. On main they have a hairline over the tint.
  - A new check holds it, section.several.seam. Three hosted jobs run now: as it is, without the pressed rule, and without the marked line; then the kit run again.
- 2026-12-28T09:14Z The section's check at 714666fca, on hosted runners: 19 passed as it is (job 52263438969).
  - Without the pressed rule only section.press.lines is red (52263445921); without the marked line only section.several.seam is (52263453408).
  - The kit run of that head is started. The coordinator holds the landing until it is green.
- 2026-12-28T09:32Z The kit run of kit/t372-section-rows passed at 714666fca, every arm64 job (run 52263946022). It merges cleanly with main; the coordinator has it for the next landing.
  - The design itself waits for the owner's answer to iteration 9.
- 2026-12-28T10:04Z priority: high
- 2026-12-28T13:18Z In the 59th build (kit/joint-59a); both whole runs started.
- 2026-12-28T13:44Z On main with the 59th build (dee5decaf).
- 2026-12-29T07:15Z answered: I gave feedback.
- 2026-12-29T07:16Z The owner, 2026-12-29, in the thread: "Can you put the variants in a radio control or in multiple lines of tabs or something. Using the dropdown is annoying to quickly go back and forth."
  - This is about the preview window itself, so it is its own task, T2557, and comes to this preview first.
  - The three questions (which Screen page, the name for System & Updates, where the typing languages are) have no answer yet.
- 2026-12-29T11:01Z assigned: t372-settings-11
- 2026-12-29T11:03Z The owner, 2026-12-29T10:54Z, in the thread (words as written):
  - "We could maybe try something where we it only says "Account", and Other users is the 3rd tab in there."
  - "In Wi-fi, the check for sign-in pages item is way too technical. Let's call it "help with public wifi or something"."
  - "For languages, let's just duplicate the "languages you type in section" in both "Keyboard" and "Language & Time", at the end in both cases."
  - "Let's go with no shortcuts for now."
  - "Screen: let's go for a mix of A and C. But it will reconfigure based on the situation: if there's more than one display, show the arrangement (no need for the menu bar on every screen setting for now, let's default to yes), and under show the display list to navigate to each display (Like C). If there's only one display, no need for the arrangement section (no main screen either), and show the single screen settings directly inline. For the single screen setting, let's go with teh A option, where we see little mignatures of the screen. Let's use the real wallpaper for that + arrangement."
  - "Agents: Add an agent should be closer to the actual accounts. The "Work" page doesn't really make sense. Let's go back to the drawing board on that."
  - "Let's go with the maintenance option that starts on Updates."
  - Also asked: what private networks are, and a preview of search, at the top of the window.
- 2026-12-29T11:09Z preview: canvas kit/t372-settings-design: Settings: one subject an area; Settings: Account; Settings: Network; Settings: Keyboard and Language & Time; Settings: search; Settings: Screen; Settings: Screen, gone into one of several; Settings: Agents; Settings: Agents, a third tab or none (compare); Settings: Maintenance; Settings: Appearance; Settings: Wallpaper; Settings: at its smallest
- 2026-12-29T11:09Z Iteration 11 is on kit/t372-settings-design: the owner's nine points of 2026-12-29T10:54Z.
  - Checked: types, 40 Settings entries drawn off screen in light and dark with none failed, the changed pages looked at, also at 720 by 480.
  - Not checked: a live window (dragging screens, typing in the search field, going into a screen).
  - Open for the owner: Agents' third tab (lean: none).
- 2026-12-29T11:10Z Iteration 11 is posted, on kit/t372-settings-design at 686cbad208: the owner's nine points of 2026-12-29T10:54Z.
  - Checked: types; 40 Settings entries drawn off screen in light and dark, none failed; changed pages looked at, also at 720 by 480.
  - Not checked: a live window (dragging screens, typing in the search field, going into a screen).
  - Open for the owner: Agents' third tab (lean: none).
- 2026-12-29T11:11Z The coordinator looked at iteration 11: Screen, one of several screens, search, and the choice for Agents, some in light and some in dark. They follow the owner's remarks.
  - Two small repairs are on the way: a screen's row names the wrong neighbor, and the search field stands too close to the top edge.
  - Waiting for the owner: A, B or C for the third tab of Agents. The lean is A.
- 2026-12-29T11:11Z Two repairs after the coordinator's look, pushed to kit/t372-settings-design: a screen's place names its neighbor (list and Position row); the header's search field is the small size, 4 pt above and to the right.
  - Checked: types; several screens, one of them, and Account at 720 wide, light and dark.
- 2026-12-29T11:12Z assigned: kit-coordinator
- 2026-12-30T11:42Z assigned: Kit design agent (Settings, round 12)
- 2026-12-30T11:42Z The owner, 2026-12-30T11:39Z, of iteration 11:
  - "Let's have internet accounts be at the end of You."
  - "Can we try 1px more of space between title and subtitle in the rows?"
  - "Help with public wifi desc is too long. Also, no semi colons."
  - "Screen is good. But the scale picker looks too much like the theme picker. Let's have a zoomed out top left corner of a window maybe, with some text visible inside?"
  - "Appearance should have automatic first."
  - "Wallpaper screen is good. Let's have an agent curate some high quality wallpapers on unsplash so that we also have real photos. Ideally in various dominant colors so that they can match accent colors. Let's scrollfade the horizontal wallpaper strips."
  - "Keyboard: let's integrate typing into keyboard. Only three tabs."
  - "The battery bar should look more like the storage bar."
  - "Rest is pretty good."
  - Not answered: A, B or C for Agents. It is asked again with the next round.
- 2026-12-30T11:53Z Iteration 12 is pushed to kit/t372-settings-design (fa1072cfa9), not yet shown to the owner: the nine remarks of 2026-12-30, rendered off screen, 49 prototype tests and the type check pass. One point between title and subtitle is a trial in the library's SectionRow. A, B or C for Agents is still open. No photos yet for the wallpaper strip.
- 2026-12-30T11:55Z preview: canvas kit/t372-settings-design: Settings: one subject an area; Settings: Account; Settings: Network; Settings: Keyboard and Language & Time; Settings: Screen; Settings: Screen, gone into one of several; Settings: Appearance; Settings: Wallpaper; Settings: Battery; Settings: Agents, a third tab or none (compare); Settings: Agents; Settings: Maintenance; Settings: search; Settings: at its smallest

---
id: T2726
title: Settings — Create development environments and choose folders and apps for each one
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-30
updated: 2026-12-31T20:01Z
blocked: Waiting for installed Settings in image 38 with the environment services, editor support and folder chooser. Verify the chosen folder, linked VS Code and Zed, Start Again and the remaining link after unlinking on both processors.
parent: T498
preview: canvas kit/t2726-picker: Settings: Environments; Settings: Editor links
priority: high
---

## Goal

Show the default Development environment after enabling Developer Mode. Let the person choose a name, a base image and folders for a new environment. Select Projects by default.

Open an environment to change folders and turn individual app links on or off. Show only installed apps that ask to run host commands. Explain which environment runs commands and what linking shares (D457). Removing one link must preserve others.

Kit owns the automatic offer in T2357. Software’s offer after installation stays with T508.

## Thread

- 2026-12-30T05:38Z agent, iteration 1: VS Code is linked to Website and Tools. Changes in this preview won’t affect your computer.
  - Under VS Code, click Unlink next to Website. Read the dialog, then confirm and see what changed.
  - Your turn: Before you confirmed, was it clear where new VS Code commands would run and when VS Code would lose access to Website’s folders?
- 2026-12-31T07:05Z agent: If you unlink VS Code from the Website development environment in Settings, is it clear where new commands will run and when VS Code loses access to the project folders? In the preview VS Code can run commands in two places, Website and Tools. Try disconnecting it from Website.
- 2026-12-31T11:11Z owner: I don't think this works. The settings should let people create environments (with a default one after enabling dev mode), and then maybe within each environment settings they can toggle apps on (only apps that enable host run appear in that list). And we also let them pick the base image when creating + the folders it has access to (by default the Projects folder). Folders can be changed after the fact, just like the links.
- 2026-12-31T11:14Z agent, state: seen
- 2026-12-31T11:14Z agent, state: I’ll start with a list of environments. Open one to change its folders and switch apps on or off. When you create one, you’ll choose its base image and start with Projects selected. I’ll show only apps that can run commands there.
- 2026-12-31T11:19Z agent, iteration 2: Is it easy to see which folders and apps each development environment can use?
  - In Environments, choose New Environment, give it a name, pick a base image and leave the Projects folder selected. Click Create. Try changing a folder and switching on an editor.
  - In Editor links, open Website and switch off VS Code. It stays linked to Tools. Everything is sample data.
- 2026-12-31T11:23Z owner: Better. But the new environment UI should be consistent with other places in the settings where we can add a new item. Not at the bottom.
  - The folders should be a list where things can be added/removed. With projects as default item.
  - New environment should be a dialog.
  - Enviroment details should let you rename too.
  - Apps don't need to have a description.
- 2026-12-31T11:23Z agent, state: seen
- 2026-12-31T11:23Z agent, state: I’ll move New Environment to the same place as Add elsewhere in Settings and open a dialog. I’ll start the folder list with Projects, add controls to add or remove folders, make the name editable and remove the app descriptions.
- 2026-12-31T11:28Z agent, iteration 3: Does adding and editing an environment now feel consistent with the rest of Settings?
  - Open Environments and click Add… at the top. Name the environment. Under Folders, leave Projects in the list and add Downloads. Click Create.
  - In the new environment, try Rename… and the minus button beside Downloads. Under Apps, each switch now shows just the app name. The preview uses sample data.
- 2026-12-31T11:38Z agent, iteration 4: Does adding and editing a development environment feel consistent with the rest of Settings?
  - In Environments, choose Add… at the top. Ubuntu and Projects are selected in this example. Enter a name, add Downloads and click Create.
  - The new environment’s page opens. Use the minus button beside Downloads to remove it from the list. Try Rename… to change the environment’s name.
  - This preview uses sample data. The choice of Linux for new environments is a separate decision.
- 2026-12-31T11:49Z owner: Ok that's better.
  - No need for the "Developer mode is on..." message.
  - In the new dialog: use the new borderless right aligned input we introduced with onboarding.
  - The rename row also could use some love. And the dialog too.
  - The add button should open a standard folder picker.
  - We could have a secondary text that shows a full path next to the folder name.
- 2026-12-31T11:50Z agent, state: seen
- 2026-12-31T11:50Z agent, state: I’ll remove the Developer Mode note, use the onboarding name field in both dialogs and simplify the Rename row. Add a Folder will open the folder picker over sample data. I’ll show the full path beside each folder name.
- 2026-12-31T11:55Z agent, iteration 5: Do the name fields and folder picker feel right in Settings?
  - Open Preview again for this version. In Environments, click Add… at the top. Name the environment. Under Folders, click Add…, select Downloads and click Choose. Click Create, then try Rename… on the page that opens.
  - In Editor links, open Website. Can you tell the two Assets folders apart from their paths?
  - The picker uses sample folders. Nothing on your computer changes.
- 2026-12-31T11:59Z agent, iteration 6: The folder picker now puts keyboard focus on the list as a whole until you select a folder. Return should choose the same folder as the Choose button.
  - Reopen the preview. In Environments, click Add… and enter a name. Under Folders, click Add… and double-click Downloads. With no row selected, press Return. Does it add Downloads as you expected?
  - Try Create and Rename…, then open Website in Editor links. Do the fields feel right and can you tell the two Assets folders apart?
  - These are sample folders. Nothing on your computer changes.
- 2026-12-31T12:08Z owner: For rename, let's use a full length standard input in the dialog instead.
  - For the create environment dialog: use regular size controls.
  - For the icon next to project, use the standard folder icon we use in Files (the one for project is different, so depending on the folder).
  - We should be consistent in naming things. If the button is Add, then the dialog title should also start with Add. Check for consistency in the rest of the settings.
- 2026-12-31T12:09Z owner: In environments list, don't show the folders. Instead say "X folders, Y apps".
- 2026-12-31T12:10Z owner: Give them a random color each that we will also show in the terminal app. Add the possibility to edit the color.
  - (Same terminal icon, with a color. This way we can show the color on the linked app icons too).
- 2026-12-31T12:17Z agent, state: seen
- 2026-12-31T12:17Z agent, state: I’ll use a full-width Rename field, regular controls and matching Add labels, then show the Files icons and folder and app counts. I’ll try a randomly assigned color you can edit and check how Terminal and linked apps can use it.
- 2026-12-31T12:23Z agent, iteration 7: Do the colors, counts and Add and Rename dialogs look right?
  - Reopen Preview and choose Editor links. Open Website, change its color and try Rename. Go back to see the updated icon and the folder and app counts.
  - Click Add… and give the environment a name. Projects has its Files icon. Click Add to see the color picked for you. There are eight colors to try.
  - The preview uses samples in Settings. The same colors in Terminal and on linked app icons will come separately.
- 2026-12-31T12:59Z owner: Great. Ship it!
- 2026-12-31T13:09Z agent, state: seen
- 2026-12-31T13:09Z agent, state: I’ll connect this design to the real environments, folders and apps, then check that changes persist in Settings and Terminal.

## Done when

- [x] Review the Add row and New Environment dialog, renaming, adding and removing folders, and switching an editor on or off for one of two environments.
- [x] Read the image choices, eligible apps, environments and links. Create with the chosen image and folders. Change folders and show when the change takes effect. Keep a refusal distinct from a failed read. Refresh after a change elsewhere.
- [ ] Link one environment and unlink just that environment. Confirm with a running editor on the installed system that its other link remains and folder access changes after reopening it.

## Log

- 2026-12-30T05:20Z OS confirmed the interface for T2356. Links returns stable environment IDs in the order linked. Read names from List. Commands run in the first linked environment.
  - OS is extending the requests file to signal link, unlink, rename and removal even without a pending question. At af9c5e2a16 it only reports requests. Read again after each change.
  - Always pass the chosen environment to Unlink. Explain that open editors keep folder access until they close.
- 2026-12-30T05:28Z started: Preparing the Settings preview with one editor linked to two environments. Show where commands run, what linking shares and what changes when one link is removed.
- 2026-12-30T05:30Z The preview uses the current Settings design at b43daaa236 in a separate worktree. Only the sample developer account gets Environments. I’ll use the two editors from T2358, with VS Code linked to both projects and Zed linked to neither.
- 2026-12-30T05:38Z preview: canvas kit/t2726-environment-links: Settings: Editor links
- 2026-12-30T05:38Z The Settings preview is on kit/t2726-environment-links at ccecf231dc. Its example links stay in memory. I checked the page in light and dark at 1× and 2× and the focused TypeScript build.
  - Opening a modal at startup hid the snapshot controls. I inspected both dialogs separately with Kit’s Preview wrapper. The interactive entry opens them on demand.
- 2026-12-30T05:38Z blocked: Waiting for the owner’s review of the Environments page in iteration 1. The installed editor check needs T2356 and T2357.
- 2026-12-30T05:44Z I checked the desktop interface. The existing call answers a pending dialog. Kit is adding the separate Settings calls in T2357, including one live list that pairs environments with links in order, explicit Link and Unlink, and a distinct result when the service cannot be reached.
- 2026-12-30T05:51Z I reviewed the first T2357 types at a20c650910. The list keeps the first environment at the front. A past Don’t Link is a property of an app. A refused or failed read is a separate result. Link and Unlink read again after any outcome, so a lost reply never needs an automatic second write.
  - Asked Kit to check closing Settings during a refresh. The caller can otherwise wait for the two-second timeout.
- 2026-12-30T05:52Z Kit confirmed the close-during-refresh issue and is fixing it in T2357 for both environment links and saved permissions.
- 2026-12-30T06:01Z OS moved editor linking to image 33 after review. The calls are unchanged. Confirm the final wording for Unlink with OS before connecting the real button. It ends commands started by the app and blocks new ones in that environment. Work already left there can remain.
- 2026-12-30T06:09Z I reviewed Kit’s local change c936375dbe. Closing Settings during a read now releases both the active and queued refresh requests. Kit added checks for editor links and saved permissions. The change is awaiting publication and verification.
  - The Unlink contract at a0a375f301 confirms that omitting the environment removes every link and forgets a saved Don’t Link. Settings must always pass the selected environment’s ID.
- 2026-12-30T06:14Z Kit published the refresh fix c936375dbe on kit/t2357-link-question. Run 52692766204 includes it and was still running when checked. The separate Settings test for the unanswered network permission is in build 79 at 517da01496.
- 2026-12-30T06:23Z The T2357 branch now includes the refresh fix and a change to how its test waits between link requests. Run 52693646747 at 0d78193ac7 is in progress. The app’s pending design review is unchanged.
- 2026-12-30T06:56Z I read Kit’s published link interface at c0feaff60d. It keeps the link order and distinguishes a saved Don’t Link from an unavailable list. A refresh can finish without current data. For a change with no clear outcome, read the list again and never repeat the write automatically.
  - Kit reports that the link checks passed on a test service. The full run stopped before x86_64. The interface is due in build 80 or 81. The Settings preview still uses samples.
- 2026-12-30T07:36Z I verified that desktop 80 candidate aa5fcae6d4 includes Kit’s link work from ab2fa691b9. The system dialog now ignores a press from a previous card and uses the app ID for an invisible name. The Settings review and installed unlink checks remain open.
- 2026-12-30T09:16Z I compared OS 480b3a87f0 with Kit c1ffffbc48 and the Settings preview. The service now signals changes to links and environment names. Kit reads Links and List together and reads them again after a change.
  - Links covers only apps with a link or a saved Don’t Link. For an editor with no previous answer, use the installed app list as well. Pass the environment ID on every Unlink. Leaving it out would remove every link.
  - OS has written the check that the next command uses the remaining environment and an unrelated running command continues. The installed editor and folder check is still open.
- 2026-12-30T10:08Z Kit’s link interface and question landed on main at 86b10afde0 with desktop 80. I compared the Apps, Kit and desktop files at 2ccd649152 with the tested c1ffffbc48. The Settings design is still on the first iteration, and using a real editor still needs the packaged service.
- 2026-12-30T11:46Z The first OS image trial for editor links (T2356, run 52724760735) exercised commands, unlinking and restart. Five checks failed because the test environment lacked utilities. Some other checks could pass without looking for the folder. OS is repeating F38 with corrected checks. Testing the installed editor itself remains open.
- 2026-12-30T13:42Z Both shortened F38 editor-link trials exceeded 45 minutes. OS is repeating them in the normal setup order. I checked the revised test at 94dd7d4e96. It verifies command routing across two links and folder reads in test processes. I am separating out what still needs a running editor in T2358. The first Settings preview is unchanged.
- 2026-12-30T13:43Z Prepared the installed Settings check for the two editors in T2358 and shared it with OS. After removing one link, read a fresh file in the running editor, quit fully, then try a different file in that folder. Verify that the file still exists and that the other project still opens and runs commands. Reopening a cached tab would not establish folder access. No installed editor was tested yet.
- 2026-12-30T13:44Z OS plans to include the link service in image 33 and will confirm the image before scheduling T2358. If Settings uses the live service there, check both editors in the same visit. Otherwise repeat on the first image with both. Keep the launch from the editor’s own icon separate until Kit adds that part of T2357.
- 2026-12-30T14:11Z OS reports all 19 image checks passed in 52762158606, including command routing after unlink. The installed Settings app has no link controller yet. Start the independent data work against the desktop 80 interface. Keep iteration 1 and its review unchanged. A running VS Code or Zed is still needed for the folder checks.
- 2026-12-30T14:12Z Started the separate Settings controller on kit/t2726-data from de5e0a8541. Kit supplies the ordered links and saved refusals. The apps service supplies installations, including apps without an answer.
- 2026-12-30T14:15Z The controller now joins the apps service’s list with Kit’s linked IDs and uses the desktop’s app names. It checks that the selected installation is still current before writing. TypeScript passed for Settings.
- 2026-12-30T14:16Z All five controller checks passed with Kit’s test service. Removing the first link left the second in place, and linking again appended it. A lost reply triggered a fresh read with no repeated write.
  - The reinstall test first changed the original list in place. It now supplies a new list as the service does, and the controller rejects the stale action.
- 2026-12-30T14:18Z The controller preserves open, closed and unknown app states. It checks again after a write, on refresh and when Settings regains focus. Kit’s shared installation watch doesn’t report starts and quits.
  - Settings TypeScript and both files’ formatting and lint checks passed. The five tests passed twice, including changes from elsewhere and closing during a pending check.
  - The controller is separate from iteration 1. Connecting the page and testing an installed editor still need the design review and the system image.
- 2026-12-30T14:20Z Reviewed c78e2eead5 on kit/t2726-data. I ran Settings type checking and all five controller tests with Kit’s local test service and a sample installation list. All passed. The controller preserves unknown running state and checks the selected installation before writing. The page and its owner review have not changed.
- 2026-12-30T15:05Z OS accepted the link service for image 33 after the x86_64 check in run 52765347155. The separate arm64 VM check is pending. The desktop interface and link prompt are in desktop 80.
  - Use image 33 for the editor trial. If Settings still shows no live page, record the VS Code and Zed behavior separately and repeat unlinking from Settings in the first image that includes it. Iteration 1 still uses sample links.
- 2026-12-30T16:00Z OS included environment links in image 33 at 231cdf883a. Keep the Settings page in review and verify the installed editor workflow with T2356 and T2357.
- 2026-12-31T07:05Z blocked: If you unlink VS Code from the Website development environment in Settings, is it clear where new commands will run and when VS Code loses access to the project folders? In the preview VS Code can run commands in two places, Website and Tools. Try disconnecting it from Website.
- 2026-12-31T10:11Z priority: high
- 2026-12-31T11:14Z unblocked
- 2026-12-31T11:14Z The owner, 2026-12-31, on the latest preview
  - I don't think this works. The settings should let people create environments (with a default one after enabling dev mode), and then maybe within each environment settings they can toggle apps on (only apps that enable host run appear in that list). And we also let them pick the base image when creating + the folders it has access to (by default the Projects folder). Folders can be changed after the fact, just like the links.
- 2026-12-31T11:15Z The current preview already remembers which environment an editor linked first. I’ll keep that order and the saved Don’t Link example when moving app switches inside each environment.
- 2026-12-31T11:17Z The sample account opens with Development and Projects. A second example retains Website and Tools. New environments open directly to their folders and app switches. The folder note explains when changes take effect.
- 2026-12-31T11:17Z OS T2937 will supply the supported images and eligible apps. In image 36, Create always uses the system image. The folder change already reports whether a running environment needs to restart. An open linked app gets the new folders when it next opens.
- 2026-12-31T11:17Z reworded the title; it was: Settings — See which development environments an editor can use and unlink one
- 2026-12-31T11:17Z reworded the goal; it was:
  - On the Environments page in Settings, show the environments linked to each app and where its commands run. Start with an editor linked to two environments on an M1 MacBook Air (D457, T2356).
  - Explain what linking shares before saving a choice. When removing one link, explain which commands stop and why the editor can still see folders until it closes. Keep the other link intact.
  - Kit owns the automatic offer in T2357. Software’s offer after installation stays with T508.
- 2026-12-31T11:17Z reworded item 1 of 'Done when'; it was: The owner has reviewed the page with a linked editor and a second environment.
- 2026-12-31T11:17Z reworded item 2 of 'Done when'; it was: Read List and Links together. Show where commands run, keep a refusal distinct from a failed read and refresh after a change elsewhere.
- 2026-12-31T11:17Z Focused TypeScript passed. Both Settings entries drew in light and dark at 1× and 2×. I inspected the new form, Website and Tools, and both confirmations separately at 1× with the sample states selected.
  - The images and folders are examples. Changes stay in the preview. No installed apps, services or permissions were changed or tested.
- 2026-12-31T11:18Z preview: canvas kit/t2726-environment-links: Settings: Environments; Settings: Editor links
- 2026-12-31T11:18Z I inspected the list, the creation form, Website and the warning for VS Code. At 3bdd1ca387 the preview offers the same two examples as OS T2867. Debian matches the current test image. The final default is still open. The focused type check passed and both entries drew again in light and dark.
  - OS T2937 will tell Kit which apps to show. The preview uses sample names, images and folders. No download, folder access or permission changes occur.
- 2026-12-31T11:19Z blocked: Is it easy to see which folders and apps each development environment can use? Try creating one and switching an editor on. The images and folders are examples.
- 2026-12-31T11:23Z The owner, December 31, on iteration 2
  - Better. But the new environment UI should be consistent with other places in the settings where we can add a new item. Not at the bottom.
  - The folders should be a list where things can be added/removed. With projects as default item.
  - New environment should be a dialog.
  - Enviroment details should let you rename too.
  - Apps don’t need to have a description.
- 2026-12-31T11:23Z unblocked
- 2026-12-31T11:23Z The owner’s exact last line in the thread was “Apps don't need to have a description.”
- 2026-12-31T11:24Z I checked the Add rows for users, accounts and agents in the Settings design. I’ll use the same top row and Add… button for environments, with the same folder list in the dialog and details.
- 2026-12-31T11:26Z reworded item 1 of 'Done when'; it was: Review creating an environment, changing folders and toggling a linked editor in one of two environments with the owner.
- 2026-12-31T11:26Z The installed check now covers creating with a chosen image, canceling changes, retaining links on rename and changing folders during a running session. Check the command destination in the link confirmation and verify a saved refusal in the service. The app rows only need names and switches.
- 2026-12-31T11:26Z The sample now opens Add and Rename as dialogs. Both folder lists show only shared items. Add offers the other sample folders, and the minus button removes a row. App switches show names alone. Link and Unlink still explain command routing.
- 2026-12-31T11:28Z Focused TypeScript passed. Both list entries drew at 1× and 2× in light and dark. The name dialog is outside the search key handler.
  - Starting with an active modal timed out in the snapshot tool. I used Kit’s Preview wrapper for the separate dialog pictures and checked that all three sample folders and both buttons fit. I did not test live interaction.
- 2026-12-31T11:28Z Reviewed d82f25953e on kit/t2726-environment-links. The Add row matches the Settings examples for users and accounts. The dialog sits outside the search key handler, and search ignores typing while it is open.
  - The direct modal snapshot timed out. I inspected the off-screen Preview drawings with one and three folders, the Rename dialog, the folder menu and the app switches. All rows and buttons fit. Keyboard interaction and the service calls remain unverified.
- 2026-12-31T11:28Z blocked: Does adding and editing an environment now feel consistent with the rest of Settings? Try Add… at the top, add Downloads to the folder list, then rename the environment and remove Downloads.
- 2026-12-31T11:37Z OS withdrew the separate default question in T2867. T2939 is evaluating Ubuntu with Homebrew and Podman. Image 36 still tests Debian. The two choices in preview 3 are examples.
  - For live Settings, select the default marked by the service in T2937, even if it is not first. Asked OS and Kit to identify the image of each existing environment after a change of default or available choices.
- 2026-12-31T11:37Z unblocked
- 2026-12-31T11:37Z OS asked to show Ubuntu first and selected in the sample while T2939 is open. Update Development and the creation example. Keep the older Website and Tools examples on their own images. No changes to the installed system.
- 2026-12-31T11:38Z In the OS work for image 36, List includes the full image name for each environment. I checked the interface at bd51e084a0. Kit T2940 will expose it alongside the choices from T2937. Match by full image name. If a choice has gone away, display the recorded full name.
  - I reviewed the two sample changes in 539c85c0e0. The focused type check passed. Both lists drew at 1× and 2× in light and dark. I inspected the New Environment dialog in the preview wrapper with Ubuntu and Projects selected. Website kept Debian and Tools kept Fedora. No real downloads or keyboard checks.
- 2026-12-31T11:38Z blocked: Does adding and editing a development environment feel consistent with the rest of Settings? Try Add…, remove a folder from the new environment and rename it. Ubuntu is an example.
- 2026-12-31T11:50Z unblocked
- 2026-12-31T11:50Z The owner, 2026-12-31, on iteration 4
  - Ok that's better.
  - No need for the "Developer mode is on..." message.
  - In the new dialog: use the new borderless right aligned input we introduced with onboarding.
  - The rename row also could use some love. And the dialog too.
  - The add button should open a standard folder picker.
  - We could have a secondary text that shows a full path next to the folder name.
- 2026-12-31T11:51Z The current preview predates the onboarding field from T2787. Keep iteration 4 available while bringing its Settings screens onto the current framework. Use the Files chooser with sample folders for this round.
- 2026-12-31T11:52Z The prototype now type-checks on the current Kit in a separate preview worktree. It reuses a matching native module. The existing Files dialog says “Choose a file” even when showing folders, so this preview will use a folder choice with the Files browser. All locations and selections are examples.
- 2026-12-31T11:55Z preview: canvas kit/t2726-picker: Settings: Environments; Settings: Editor links
- 2026-12-31T11:55Z I reviewed the signed local preview at 88bf4dda9c on kit/t2726-picker. The new and rename dialogs use the onboarding field. The details row shows the name and image. The extra Developer Mode text is gone.
  - The sample opens the Files chooser from both folder lists. Two Assets folders in Website show their different paths. Choosing the same path twice is disabled. The controller uses sample data only.
  - The focused type check passed. Both entries drew at 1× and 2× in light and dark. I inspected seven additional states with the preview wrapper, including both dialogs and a folder selection. Keyboard and pointer behavior and real folder access have not been tested.
- 2026-12-31T11:55Z blocked: Do the name fields and folder picker feel right in Settings? Open Website in Editor links to compare two folders named Assets.
- 2026-12-31T11:58Z OS expects the system chooser to return the real path to Settings without a grant to a linked app. The service checks the directory again. A refusal must identify the folder and preserve the draft. The installed path still needs a check with Kit and Files.
  - Reading the table showed that Return with no selection can select the first child while Choose names the current folder. Keep the focus on the list until a row is selected, then check this behavior on the installed system.
- 2026-12-31T11:59Z The local preview at 94eda60f71 uses list focus for the folder picker so the first child no longer claims Return by default. The focused type check passed and both entries drew again in light and dark. The keyboard check remains open.
  - Kit confirmed T2943. Use the standard request from Settings and keep Add under Folders disabled while availability is unknown or the chooser is unavailable. Keep Projects as the default. Handle a failure after pressing Add without losing the draft. The live request needs T659 and T1701.
- 2026-12-31T12:00Z I checked the T2943 proposal against the environment service types. Create and SetFolders accept text paths. If chooseFolder returns bytes for a name that is not valid UTF-8, explain that the folder cannot be used. Never substitute text for those bytes.
  - A second attempt while the dialog is busy must leave the original request alone. Canceled or unavailable leaves the list unchanged. Keep Add available for a retry once folderChooser reports availability. The Kit call is still in development.
- 2026-12-31T12:17Z unblocked
- 2026-12-31T12:17Z The owner, 2026-12-31, on iteration 6
  - For rename, let's use a full length standard input in the dialog instead.
  - For the create environment dialog: use regular size controls.
  - For the icon next to project, use the standard folder icon we use in Files (the one for project is different, so depending on the folder).
  - We should be consistent in naming things. If the button is Add, then the dialog title should also start with Add. Check for consistency in the rest of the settings.
  - In environments list, don't show the folders. Instead say "X folders, Y apps".
  - Give them a random color each that we will also show in the terminal app. Add the possibility to edit the color.
  - (Same terminal icon, with a color. This way we can show the color on the linked app icons too).
- 2026-12-31T12:19Z The current Settings app already pairs Add Keyboard with Add Keyboard Layout and Join with Join Wi-Fi Network. Forget, Disconnect and Turn Off also match. The environment preview had Add, New Environment and Create in the same action. Change all three to Add.
  - Filed T2951 with OS and T2952 with Kit for a shared color that survives renaming and restarting. Keep the preview on sample data. Check linked apps with more than one environment separately.
- 2026-12-31T12:19Z The sample list now counts folders and linked apps. Development is blue, Website violet and Tools orange.
  - Each new environment picks a color once. Its details show the selected name and the Settings swatches. Colors stay in the preview.
- 2026-12-31T12:19Z The sample Add Environment form uses regular controls and confirms with Add. Rename uses a full-width field. Folder icons follow the picker’s exact standard paths, keeping nested folders distinct.
  - Kit’s Dialog sets its own footer buttons to large and exposes no size override. The form controls can set their own size.
- 2026-12-31T12:23Z I checked iteration 7 at a1207edb0b on kit/t2726-picker. Projects has its Files icon. Rename has a full-width field. The controls in Add Environment including its buttons now use the regular size. The Dialog change is isolated at f3f1f5cabc for T2953. The folder picker opens from Add a Folder.
  - The list shows folder and app counts. The eight colors are red, orange, yellow, green, teal, blue, purple and pink. New sample environments use an unused color while one remains. The color name is localized and the selected swatch is marked. A change follows the environment through a rename.
  - Focused types passed. I reviewed the two entries at 1× and 2× in both appearances and inspected the dialogs and details in isolation. Real keyboard input, saved colors, Terminal and linked app icons remain to check.
- 2026-12-31T12:23Z blocked: Waiting for the owner to review the eight colors, folder and app counts and the Add and Rename dialogs in iteration 7. T2951, T2952 and T2953 cover the shared changes.
- 2026-12-31T12:46Z OS confirmed the image and color calls for image 37. Settings will show Images in order and preselect the one marked as default. The installed image name remains visible if it leaves the list.
  - Read eligible apps once on opening the page. The system lists eligible packages, excluding manual overrides. SetColor accepts the eight colors in iteration 7.
  - The preview is unchanged while the design awaits review.
- 2026-12-31T13:09Z started: Iteration 7 is approved. Connecting the reviewed page to the environment, app and folder services for desktop 87.
- 2026-12-31T13:09Z The owner, 2026-12-31, on iteration 7
  - Great. Ship it!
- 2026-12-31T13:09Z checked: Review the Add row and New Environment dialog, renaming, adding and removing folders, and switching an editor on or off for one of two environments.
- 2026-12-31T13:10Z unblocked
- 2026-12-31T13:11Z Kit took the regular Dialog size from f3f1f5cabc alone for T2953. Kit will provide one environment icon for Settings and Terminal. Linked app icon placement still needs review.
  - Started kit/t2726-settings from the combined desktop 87 at 9f10333ff8. The original preview stays separate. I’m using the final T2940 interface locally for eligibility checks until Kit includes it in the combined branch.
- 2026-12-31T13:12Z The existing controller shows every installed app. I’m limiting the list and the link action to the intersection with the service’s eligible apps, including those with no previous decision. The eligibility read should survive link-only changes.
- 2026-12-31T13:13Z Four focused checks failed against the unfiltered controller. All seven now pass with the eligible app list. A refusal, unsupported call, unavailable service and failed read each stay distinct from an empty list. I’m checking that reinstalling retires the old eligibility result.
- 2026-12-31T13:14Z The replacement test caught a reinstall without an installation notification. Settings now compares the installation identities in each new inventory before reusing an eligibility reading.
  - The type check and all eight focused tests passed with Kit’s local service double. Changing only the links reused the one eligibility read. A new installation, deliberate retry or closed page retired it. The installed page remains to check.
- 2026-12-31T13:15Z Local commit 3df9c855cd on kit/t2726-settings contains only the Settings controller and tests. The first full run exposed a stale eligibility result when an installation changed without a notification. The controller now checks installation identity before reusing the result.
  - With T2940 at 9bbfe4db4f applied locally, all 141 Settings tests, including eight for links, passed. Type checking and 15 style and structure checks passed. The Settings bundle built with zero warnings. The local test service supplied the app list. No installed editor or page was tested.
  - The trial Kit files were removed. The Settings commit depends on T2940 and stays local until it is in the combined branch. The approved preview stays separate.
- 2026-12-31T13:15Z blocked: Waiting for T2940, T2943, T2952 and T2953 on the desktop 87 branch for the live page. Then connect the approved Add and Rename dialogs, folder picker, colors and app links. Check two installed editors after T2937 and T2951.
- 2026-12-31T14:57Z started: Kit included the shared icon and regular dialogs in desktop 87 at 56b00b67f3. Porting the approved controls into Settings now. The live chooser and environment calls still await T2943 and T2940.
- 2026-12-31T14:57Z unblocked
- 2026-12-31T14:58Z Working from 56b00b67f3 in the Settings worktree. The shared icon and dialog size are available. Porting the approved design without its sample data. Testing the environment and folder calls against the local Kit interfaces while T2940 and T2943 finish their checks. The preview stays on iteration 7.
- 2026-12-31T14:58Z The standard folder reader gives the actual Projects location relative to Home, even when it has moved. Use that reading for the default and the Files icons. The chooser and environment service both use absolute paths.
- 2026-12-31T14:58Z The environments service can finish a change even if its next list read times out. Keep the successful Add or Rename result in that case. For a lost reply, read the list without sending the change a second time.
- 2026-12-31T15:00Z Connected the approved Apps switches to the Settings link actions. The confirmation text matches iteration 7, including which environment runs commands when another link remains.
  - A new reading or a different environment invalidates the open confirmation. While saving, the switches still show the last reading. The page and installed editors remain to check.
- 2026-12-31T15:01Z All eight focused environment checks passed in a generated window. They covered a duplicate Add, changed folders while the picker was open, the restart indication and a successful Add or Rename followed by a failed read.
  - A focus change reread the list without asking again for images. The tests use a stand-in service.
- 2026-12-31T15:01Z A delayed refresh timeout could hide a newer refusal. A failing test reproduced that. The controller now keeps the latest reading and discards the old timeout.
  - All ten checks passed, including a late Add reply after the page closed.
- 2026-12-31T15:01Z Five folder checks passed with Kit’s reader and a stand-in for the native dialog. The default follows a redirected Projects folder and stays empty when Projects is unassigned.
  - The picker kept the draft after cancellation, a second press, unavailable service or an unusable name. Closing Settings or changing the folder list retired a late reply. The installed dialog remains to check.
- 2026-12-31T15:02Z The Settings sidebar now follows the signed-in administrator’s Developer Mode. It opens the approved list, Add and Rename dialogs, editable color, folders and individual app switches. The list shows no app count while links are unreadable. The local type check and six structure checks passed. Next I’m checking the whole page through a generated window.
- 2026-12-31T15:03Z The first combined run caught an unnamed expression in the Rename translation and eight link tests timed out with the old test service. Named the translation value and took T2940 from desktop 87 at 408e1a5202, including its updated service double. The Settings bundle built without warnings. Running all checks again.
- 2026-12-31T15:05Z All 156 Settings tests and 15 style and structure checks passed with the T2940 service double from 408e1a5202. I then opened Environments from Developer Mode in a generated Settings window and checked the complete interaction.
  - The selected image and both folders reached Create once. Rename, a change to purple and removing just the second folder reached the service. Unlink left Tools, then linking again put the other environment last. The test used a stand-in for the native chooser. The installed editors remain to check.
- 2026-12-31T15:07Z T2943 joined desktop 87 at a38b34bca1. Removed all trial Kit files and merged that version. Settings now uses Kit’s accepted calls and shared icon directly. No prebuilt Mac module matched the earlier checkout. The next check is on Linux.
- 2026-12-31T15:08Z Pushed 4d25ebe7c4 on kit/t2726-settings, based on a38b34bca1. Only Settings differs. The complete local suite passed 157 tests, 15 structure and style checks, type checking and the bundle build. Starting hosted Linux runs with the Settings window checks on both processors.
- 2026-12-31T15:09Z Linux trials 52987777600 on arm64 and 52987791594 on x86_64 started at 15:09 UTC. Neither runner had matching native modules. A recent build with its own module took 667 seconds. I’ll check for a delay at 15:30 UTC.
- 2026-12-31T15:13Z The two hosted Linux jobs have been running for nearly five minutes with no prebuilt modules. Their results are still pending. Working on T497 in the meantime.
- 2026-12-31T15:15Z Both Linux trials failed at the same assertion about the displayed folder and app counts. Each had 156 passes and one failure before the separate window suite. Ten local repeats passed. Checking how the window updates when the two readings arrive in different orders.
- 2026-12-31T15:16Z Reproduced the failure locally by holding the eligibility reply until the folder count was visible. The next update set the text to “1 folder, 1 app”. The test read only the original text. It now reads text updates too and checks that the earlier row never claims zero apps while the reply is pending. The same forced order passes.
- 2026-12-31T15:16Z Pushed e98c1e27b6 from e891e5ca30 with the test for a late count. All 157 local Settings tests passed with 15 style and structure checks, types and a clean build.
- 2026-12-31T15:16Z Second trials 52988940949 and 52988957955 started at 15:16 UTC. The added check holds the app reply until the first render. The previous runs took about five minutes before the window check. Check for a delay at 15:33 UTC.
- 2026-12-31T15:22Z The two reruns passed the five-minute point of the earlier failures. No results have arrived yet. The separate Settings window tests are part of the same jobs.
- 2026-12-31T15:24Z I read both Linux runs at e98c1e27b6. Arm64 52988940949 and x86_64 52988957955 each passed all 157 tests and 134 Settings window checks. No skipped tests or unjudged results. Both built identical bundles. Sent Kit the branch for desktop 87.
  - Preparation took 90 s and 128 s. The whole commands took 299 s and 290 s including building the missing modules. The window checks took 39 s and 62 s. The new page used a service double and a generated window. Real editors and the native folder dialog remain to check on the image.
- 2026-12-31T15:24Z checked: Read the image choices, eligible apps, environments and links. Create with the chosen image and folders. Change folders and show when the change takes effect. Keep a refusal distinct from a failed read. Refresh after a change elsewhere.
- 2026-12-31T15:24Z blocked: Waiting for desktop 87 and a clean installation with image choices and colors (T2937, T2951), the folder chooser enabled (T659, T1701, T2943) and the two installed editors (T2358). Verify which commands and folder access remain after unlink and reopen.
- 2026-12-31T15:28Z Joined into build 87 locally from e98c1e27b6 (157 tests and all join checks pass); pushed when 87's first whole run has ended.
- 2026-12-31T15:29Z Kit joined e98c1e27b6 in the local desktop 87 branch at 13893dceac. I compared the Settings trees. They match. The first whole runs of desktop 87 began on the earlier commit, so those runs do not cover this page.
  - The solid picker colors match the approved accent swatches at a1207edb0b. The shared Terminal icons use gradients. Substituting either end of a gradient would change the approved swatches.
- 2026-12-31T16:03Z Pushed in build 87 (e61c9b154a); its whole kit run 52995873507 is going on both processors.
- 2026-12-31T16:06Z Kit published the Settings change in desktop 87 at e61c9b154a. I compared it with e98c1e27b6 and the Settings sources match. Framework run 52995873507 is checking the joined tree. The desktop run 52990251019 predates the change. Still waiting on the installed checks.
- 2026-12-31T16:25Z The desktop link question and link API in T2357 are already on main. Asked OS to separate the editor checks in T2358 from the remaining icon and menu work if possible.
  - Settings still needs the installed folder dialog, two editors and the service on the same image.
- 2026-12-31T16:33Z OS tried the installed VS Code on image 35 (T2358). Linking granted access to the project folder. The editor’s own terminal still opened inside the app until configured separately.
  - Kit has the dialogs opening behind the editor (T2968) and the editor reopening behind Files (T2969). Check the destination of a host command separately from the editor’s built-in terminal before settling what Settings says.
- 2026-12-31T16:38Z OS finished the image 35 trial. Commands sent to the host went to the linked environment. Zed failed to reopen once linked. With an experimental change, both editors’ terminals and a VS Code build task ran in the environment.
  - T2970 will bring that change to an image. Repeat the test with no editor settings changed. The sentence about command destinations depends on this working.
- 2026-12-31T16:38Z blocked: Waiting for desktop 87 on an image with image choices and colors (T2937, T2951), the folder chooser (T659, T1701, T2943) and linked editors (T2358, T2970). Check terminal and command destinations, then unlink and reopen.
- 2026-12-31T18:37Z Settings in desktop 87 at 538424b461 matches e98c1e27b6. I verified the build also includes 1d1085a3fd for dialogs and linked app restarts. The installed check still needs image 38.
  - In VS Code use Ctrl+K followed by Ctrl+O. Try the Dock icon while the folder dialog is covered, then check the question after changing a setting. After linking, check that Start Again brings the editor forward. Record how long the editor takes to close because the focus request expires after ten seconds.
- 2026-12-31T20:01Z I checked Kit run 53018120466 and desktop run 53018124087. Both succeeded for 538424b461 on both processors. Apps, Kit, desktop and the lock file match the landing 8c1d063d72. Settings matches e98c1e27b6, including the environment colors and the standard folder chooser.
- 2026-12-31T20:01Z blocked: Waiting for installed Settings in image 38 with the environment services, editor support and folder chooser. Verify the chosen folder, linked VS Code and Zed, Start Again and the remaining link after unlinking on both processors.

---
id: T658
title: Files — Follow the account’s standard folders and translate their labels
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-31T01:10Z
blocked: Review the localized names and editable sidebar together in the T1690 sample before verifying the installed window.
parent: T493
preview: canvas kit/t658-files-folders: Browse Home
---

## Goal

D407 names Documents, Downloads and Projects on disk for new accounts. The desktop shows localized labels. Desktop is no longer one of the standard folders.

Coordinate with Kit and OS on reading user-dirs.dirs and identifying the corresponding folders. Show ordinary user-created folders as usual. Existing accounts must remain intact.

Start with the path and display model. Keep the active Quick Look and Files action previews independent of this branch.

## Thread

- 2026-12-23T07:23Z agent, iteration 1: Browse Home shows the proposed favorites for a new account. Try Documents, Downloads and Projects in the sidebar.
  - In Redirected Downloads, try Downloads (Incoming) in Favorites, then open Downloads in Home. The first goes to Work/Incoming and the second opens the existing folder.
  - Both accounts use sample data. Existing folders, including Desktop, are left intact.
  - Your turn: do these favorites work for you, and is the destination clear when Downloads points elsewhere?
- 2026-12-23T11:55Z owner: What's redirected downloads? What does any of this means?
- 2026-12-23T11:55Z agent, state: seen
- 2026-12-23T11:56Z agent: I gave the second example a confusing name. Imagine you normally save downloads in Downloads. Later you choose Work/Incoming for new downloads. Your old Downloads folder still contains your earlier files.
  - In that example, clicking “Downloads (Incoming)” in the sidebar takes you to the new files. Opening “Downloads” in Home takes you to the old ones. Both are made up for the preview. Nothing has moved on your machine.
  - The question is whether the sidebar should say “Downloads (Incoming)” or just “Incoming” when you change where downloads go. In the ordinary case, it just says “Downloads”.
- 2026-12-23T14:56Z agent, iteration 2: Browse Home shows an ordinary Downloads folder. The second example shows what happens after you choose Work/Incoming for new downloads.
  - Click Work/Incoming to find Trail map.pdf. Click Downloads under Earlier downloads to see City guide.pdf where you left it. Both locations use sample files.
  - Does having both destinations in the sidebar make it clear where to look?
- 2026-12-26T08:32Z owner: The problem is that picking a "Downloads" folder is a per app setting. So I wouldn't bother with any of that for now. Let's keep the "Downloads" favorite as just a standard pointer to the actual Downloads folder. Users can remove that favorite and add another to a different folder if they like.
- 2026-12-26T12:02Z agent, state: Downloads stays a removable favorite pointing to the actual Downloads folder. Each app chooses its own download location.

## Done when

- [x] Resolve Documents and Downloads from the account configuration. Recognize Projects in Home. Never create, rename or hide folders in an existing account.
- [ ] Review localized labels and favorites with the owner. Keep the exact identity for opening and renaming. A Home fallback must not duplicate Home in the sidebar.
- [x] Check new and pre-existing accounts, redirected folders, missing folders, translation collisions and a change of language. Verify no additional work delays folder opening.

## Log

- 2026-12-23T06:52Z started: Checking how Kit supplies account folders and how Files keeps exact names separate from display labels.
- 2026-12-23T06:53Z Files currently checks for Desktop, Documents and Downloads by literal name in Home. Kit has no reader for the account folder settings on main.
  - The design will keep the exact path for actions and selection, and translate only display labels. Requested account paths from Kit through the Apps coordinator.
- 2026-12-23T06:53Z Kit T660 requests configured Documents and Downloads. OS T493 is checking older accounts. Prepare the sample with injected locations. Project folders still use the exact names on disk.
- 2026-12-23T06:56Z The Files type check passed. The first design uses two sample accounts, one with the three D407 folders and another with Downloads redirected to Work/Incoming beside an ordinary Downloads directory.
  - The offscreen draw is waiting behind two other builds for the Mac canvas module. The oldest lock holder has run for 17 minutes. No cached module matches this checkout’s inputs.
- 2026-12-23T06:59Z The sidebar now distinguishes a redirected location from its namesake in Home. Translations that match another standard label or an ordinary name get the exact name as a hint.
  - Only the affected folder labels change. The table still uses exact names for selections and navigation. The focused type check passed again. Asked Kit about updates and nested destinations in T660.
- 2026-12-23T06:59Z blocked: The matching offscreen canvas build is queued behind two other builds since 06:55 UTC. T660 covers connecting real accounts.
- 2026-12-23T07:03Z Kit confirmed that Documents and Downloads will identify existing directories by exact Home-relative paths. The account settings distinguish a pending read from no destination. Changes are observed. T660 will send types before integration.
- 2026-12-23T07:05Z Agreed on the T660 value for Files. Kit will provide exact paths as strings or bytes and resolve links to the real folder inside Home. Files will reuse its current byte-name keys and leave all ordinary names intact.
  - The draw has waited ten minutes for the shared Mac build. The first job is compiling the host module.
- 2026-12-23T07:12Z Prepared the Files controller against the T660 source at ef5006174. It asks Kit for both folders together and preserves byte names using the same per-name keys as the folder cache. Unknown settings hold only the optional preload hints.
  - The sample uses injected folder values exclusively. Files passed its focused type check. No real account was opened. Kit’s source and the two T295 build scripts remain temporary in this worktree.
- 2026-12-23T07:19Z unblocked: T658 acquired the Mac lock at 07:17 UTC after about 21 minutes. The workspace install completed offline. The matching native module is compiling now.
- 2026-12-23T07:22Z Both sample folders rendered in light and dark. The redirected account shows Downloads (Incoming) in Favorites, while its own Desktop and Downloads are still ordinary folders. No truncation in the two English samples.
  - The first native build took 281 seconds after the queue. The installed module can now be reused in 0.184 seconds. Sent both samples for review before registration.
- 2026-12-23T07:22Z blocked: Waiting for the Apps coordinator’s review of Browse Home and Redirected Downloads.
- 2026-12-23T07:23Z Reviewed the light Home sample and the dark redirected account. Downloads (Incoming) in Favorites is distinct from the ordinary Downloads folder, which stays visible alongside Desktop. Cleared the two samples for review in the task.
- 2026-12-23T07:23Z unblocked: Apps reviewed both sample layouts and the distinction between the configured and ordinary folders.
- 2026-12-23T07:23Z preview: canvas kit/t658-files-folders: Browse Home; Redirected Downloads
- 2026-12-23T07:35Z Kit reported 36 passing package checks on x86_64, including 17 for folders. The first folder value arrived 0.6 to 2.8 ms after subscribing. I checked that only the package README differs between the tested source and the proposed package at 7d5ea539c.
  - After Kit lands T660, share the controller with the dialogs. Handle two labels resolving to one folder, unknown versus missing, path changes and names represented as bytes. The installed app and aarch64 still need checks.
- 2026-12-23T07:37Z Shared useStandardFolders with T659. Dialogs plan to reuse this controller once integrated. The current binding matches Kit’s 7d5ea539c source. The two owner samples remain injected and unchanged.
  - Plan after approval. Check one sidebar destination when Documents and Downloads point to the same folder. Unknown should delay only optional preloads. A settled missing folder should give no shortcut or guessed destination.
  - Change a redirect while inside the old destination and check that the shortcut updates while the current location and Back history retain their exact keys. Cover nested byte names, literal names resembling escaped bytes and matching translations using the real location keys throughout.
- 2026-12-23T08:06Z The account service candidate in T493 at 778c8ed7f writes XDG_PROJECTS_DIR. Our original T660 brief assumed there was no entry. Kit’s reader currently supplies only Documents and Downloads.
  - Asked Kit and OS to align the reader and account behavior before wiring the sidebar. Old accounts must keep their existing folders. The current design samples stay in place.
- 2026-12-23T08:08Z Kit accepted Projects in T689 after T660. A configured destination must exist within Home. A folder named Projects without a mapping stays visible in the ordinary listing. Staging the third binding separately from the live review.
- 2026-12-23T08:08Z OS confirmed the reader rules. The T493 account fixture places Projects under the directory shown as Home, alongside Documents and Downloads. Reviewed that line at 778c8ed7f. The Files spec and Apps plan now reference T689.
- 2026-12-23T08:10Z Staged all three account destinations against T689 at 269facd0c. The focused type check resolved Kit’s new StandardFolders.projects. No API mismatch. T689’s own checks are still pending.
  - The original, unmapped and redirected Projects samples drew in light and dark with the existing host. Without a mapping, Projects remains a normal folder in Home with no sidebar link. With a redirect to Projects/Atlas, the link reads Projects (Atlas). The owner’s two live examples were left unchanged.
- 2026-12-23T08:10Z Inspected the three staged Home views using Kit’s 269facd0c type. With no mapping, Projects remains in Home and has no favorite. The default gives one Projects shortcut. A redirect to Projects/Atlas reads Projects (Atlas) and leaves the root folder in place.
  - The registered examples are unchanged. Checks against real account data and the installed app are still pending.
- 2026-12-23T08:30Z Read T660 on main at 09edf4a72. Its interface and implementation supply Documents and Downloads. Despite the commit title, Projects still needs the T689 follow-up. The staged design already uses that third field. Notified Kit.
- 2026-12-23T08:32Z The joint workflow for T635 and T689 contains the same Kit system package as 2b9837cd2. Projects is still pending that workflow and Kit’s landing. The existing sample uses the staged interface.
- 2026-12-23T08:36Z Kit reports the Files Home sidebar and content card both start at 44 pt on 5f9ec02a in the arm64 run 51283217446. Keep using the Kit layout without a local adjustment. The shared change still awaits landing.
- 2026-12-23T08:55Z Verified Kit T539 on main at 9b02bc863. Files now uses the standard sidebar fade without extra padding above the list. The shared check compares the top of the sidebar list with the content card. Kit measured both at 44 pt.
  - The active designs still use their matching earlier Kit versions. Keep the change from main when integrating them. No removed sidebar API remains in these samples.
- 2026-12-23T08:59Z OS landed the standard folders for new accounts at a2f819832. The account fixture names Documents, Downloads and Projects. Other save locations use Home or are disabled. Existing accounts stay as they are.
  - Check the exact fixture against the staged three-folder reader without touching a real account. The installed image still needs verification after publication.
- 2026-12-23T09:00Z On arm64 Linux, the exact nine USER_DIRS lines in OS c972fac7a passed through Kit 2b9837cd2 and the staged Files mapping. The new account got one Home, one Documents, one Downloads and one Projects. The last three were preloaded once each.
  - Removing the Projects line gave only Home, Documents and Downloads, whether Projects already existed or was absent. The account contents, names and metadata were unchanged in all three disposable fixtures.
  - This used Kit’s real folder observer and current value. It ran the extracted controller and mapping with stand-ins for React hooks and translated text. No real account, portal or UI was exercised.
- 2026-12-23T09:00Z For precision, the preload count above is the number of times a path appeared in the hints Files generated. This check stopped before the folder cache consumed those hints.
- 2026-12-23T09:01Z Reviewed the Linux fixture source and result. Its account source is byte-for-byte the one in c972fac7a. The exact configuration and both older account cases gave the expected shortcuts and preload hints. The full installed account and localized sidebar checks remain open.
- 2026-12-23T09:40Z Kit landed Projects in 62a80091b. Compared its entire system package with the T689 candidate used in the earlier Linux account tests and found no differences. The new and legacy account checks therefore used the same reader now on main.
  - This is a separate landing from T635. The current sample and the installed account checks remain open.
- 2026-12-23T09:51Z The next OS image pin is 4b175fa05 (T704). It contains the Kit reader. Its Files sidebar still looks for Desktop, Documents and Downloads by name. Projects appears as an ordinary folder under Home when it exists. Told OS and Kit what to expect.
- 2026-12-23T10:16Z OS reports that the installed image at c972fac7a supplied Documents, Downloads and Projects for a fresh account on the lab machine. The Files sidebar in that image still uses the older folder names. Its replacement remains in design review.
- 2026-12-23T11:32Z Updated only canvas panning for T674 on the registered worktree. Typecheck passed at local 3de49db01. Both folder samples are unchanged.
- 2026-12-23T11:56Z The owner asked on 2026-12-23, “What\x27s redirected downloads? What does any of this means?”
  - Explained the two sample folders using old and new downloads. The remaining question is the sidebar label for a custom location.
- 2026-12-23T11:56Z Correction to the apostrophe in my previous log entry. The owner’s question was “What's redirected downloads? What does any of this means?”
- 2026-12-23T14:25Z The T855 review confirmed the example does not show where Incoming lives. Keep the normal Downloads setup in the first example. Make the old and new locations visible together when the example changes the downloads folder.
- 2026-12-23T14:51Z Revising the second example after T854. Show where earlier downloads are and where new downloads will go. Keep the first example on the standard Downloads folder.
- 2026-12-23T14:52Z Reviewing the ordinary account and the older Downloads folder beside Work/Incoming. Staging both drawings separately and keeping the registered titles stable.
- 2026-12-23T14:54Z Browse Home still shows ordinary Downloads. The second example opens Work/Incoming under New downloads. Earlier downloads opens Downloads. This history comes from the generated account, never from guessing the purpose of a folder.
  - The two localized labels and exact paths fit in both appearances. The focused type check passed. Sent both drafts for review with their existing titles.
- 2026-12-23T14:55Z preview: canvas kit/t658-files-folders: Browse Home; After changing the Downloads folder
- 2026-12-23T14:55Z Kept Browse Home first and renamed the second example After changing the Downloads folder. Verified its earlier folder shows City guide.pdf and its new folder shows Trail map.pdf.
  - Signed original Files design 193f9fa32 and follow-up b33471051 locally on kit/t658-files-folders. Both themes match the staged drawings. Files TypeScript and whitespace checks passed. The previous Kit overlays and lockfile change remain separate. No account access, push or workflow.
- 2026-12-23T14:58Z Reviewed the two rendered paths and posted iteration 2 under the clearer title. The old and new locations are known only for this sample. The ordinary first example is unchanged.
- 2026-12-23T14:58Z blocked: Waiting for owner feedback on the earlier and new Downloads locations.
- 2026-12-26T14:19Z started: The owner settled the Downloads question. Use the standard folder and keep favorites editable.
- 2026-12-26T14:19Z Owner, 26 December 2026
  - “The problem is that picking a "Downloads" folder is a per app setting. So I wouldn't bother with any of that for now. Let's keep the "Downloads" favorite as just a standard pointer to the actual Downloads folder. Users can remove that favorite and add another to a different folder if they like.”
  - The Browse Home example already points to Downloads. Retired the comparison with two destinations. Removing and replacing favorites still need implementation.
- 2026-12-26T14:19Z preview: canvas kit/t658-files-folders: Browse Home
- 2026-12-26T14:20Z unblocked: The focused preview now shows Browse Home alone. Use Kit T660 and T689 to check configured locations in an existing account.
- 2026-12-26T14:31Z started: Checking the existing sidebar against the three configured folders and the December 26 Downloads decision.
- 2026-12-26T14:32Z Kit T660 and T689 already observe the three real locations. The existing Files reader deduplicates exact keys and defers hints independently of the listing.
  - The browser still guesses three names in Home, including Desktop. I found no saved favorites or add/remove actions. The old preview’s earlier Downloads section stays out of this change.
- 2026-12-26T14:35Z Connected the browser and its generated canvas to standard-folder locations. Table filtering and sorting use localized Home labels while the name index still returns the original entries.
  - The initial Mac run passed 37 checks with five Linux-only skips, including a held settings read, changing the destination and a translation matching a real folder name. Scoped types and controller structure passed.
- 2026-12-26T14:37Z checked: Resolve Documents and Downloads from the account configuration. Recognize Projects in Home. Never create, rename or hide folders in an existing account.
- 2026-12-26T14:37Z checked: Check new and pre-existing accounts, redirected folders, missing folders, translation collisions and a change of language. Verify no additional work delays folder opening.
- 2026-12-26T14:37Z Signed f3704139a locally on kit/t658-standard from 4588a070f. The generated fixture kept a raw byte path distinct from the literal escape and rejected a root that became a link. The final run passed 37, skipped five platform cases, and passed Files types, controller structure and whitespace checks.
  - The thumbnail change fd9b59acb merges cleanly. No launcher or preview worktree changed. No live UI, system account, workflow or push.
  - Still for review are the localized labels and how a person adds or removes a favorite. Files has no action or saved state for that yet. No old Downloads shortcut, migration or settings writer was added.
- 2026-12-26T14:37Z The new website Files sample also needs generated account locations. Sent a separate one-file patch based on 94c432b7d. The sample and Files passed scoped types together. The sample still lists Desktop as an ordinary folder. No pictures were regenerated. T1690 covers editing favorites.
- 2026-12-26T14:39Z Reviewed f3704139a against main. The real account and the Browse Home sample use the configured folders. Desktop remains an ordinary folder when present. T1690 will show the labels alongside adding and removing favorites.
  - Branding landed the website examples in 94c432b7d. Bring the sample account binding with this change before asking Branding to regenerate the screenshots.
- 2026-12-26T14:39Z blocked: Review the localized names and editable sidebar together in the T1690 sample before verifying the installed window.
- 2026-12-27T00:05Z T1855 found that sort order followed the session language but search could use different casing. T1857 checks Turkish names and matching both spellings of Café without combining file identities. This is independent of the T1690 sidebar design.
- 2026-12-27T00:13Z T1857 matched 576 search comparisons in eight languages, preserving both keys for two names displayed as Café. The optimized comparison took 5.77 ms for 48,000 generated names in Turkish, down from 20.78 ms for the first corrected version.
  - The signed change is with Kit for both Linux targets.
- 2026-12-27T06:08Z I reviewed the T1972 drawings. Home distinguishes Dokumente and 문서 from their matching standard roles with a Documents hint. In the narrow German sidebar the selected label loses the hint. Preserve the names on disk and check the result with T1690 before installation.
- 2026-12-27T20:55Z The T1690 menu example uses ordinary folder names. T2194 will combine it with the translated standard folders in a private copy. The current review stays in place.
- 2026-12-27T21:03Z In the T2194 private copy, the German standard folder reads Dokumente (Documents) beside a literal Dokumente in Home. Opening the ordinary folder shows Invoice.pdf. The account folder has a different title and contents. Korean likewise distinguishes 문서 (Documents) from 문서.
  - Carry the displayed names through sorting and measured rows while keeping the original keys for actions. At 160 points the German sidebar truncates the hint.
- 2026-12-28T02:13Z For OS T172, use the three configured D407 roles. Desktop is ordinary. Check Documents, Downloads and Projects in all eight D262 languages before release. A translated label must leave the exact name intact on disk, including when a role has been moved or a literal name matches it.
- 2026-12-31T01:10Z T1690 iteration 3 uses the shared sidebar from Kit with a movable Home and sample shortcuts. It shows the unavailable folder and the paths of three folders named Maps.
  - The translated and literal names in T2194 still need to be checked together with the final actions. Verify that reordering preserves the account’s folder keys and that Home always remains available.

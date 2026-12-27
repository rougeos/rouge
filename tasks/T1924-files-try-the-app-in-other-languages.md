---
id: T1924
title: Files: try the app in other languages, first the made-up long one
status: done
owner: apps-coordinator
area: apps
created: 2026-12-27
updated: 2026-12-27T20:33Z
---

## Goal

Files shows that the framework's localization works in a real app, and what does not work is found there.

The owner, 2026-12-27, in the chat with the framework's coordinator: "By the way, how are we doing on the kit localization framework? Can the apps coordinator exercise it on the Files app to make sure everything's working as expected?"

It goes in two steps:

- **Now, with what is on main.** `KIT_LANG=pseudo-long` starts an app with every text accented, longer and in brackets. A text without brackets was never made translatable, and a text that is cut shows where the layout has no room. Plurals, counts and sizes of files are worth a look too.
- **When T1921 is on main.** The translation files and the tool that makes them, with drafts for Files in German and Korean. Then the whole way is tried: gather the texts, fill a language, start Files in it.

Names of files, folders and kinds are not the app's own text and stay as they are (T1858 says which language a kind's name is in).

## Done when

- [x] Files is run in the made-up long language: every text that shows without brackets was never made translatable, and each is repaired
- [x] Every text that is cut or pushes something away in the long language is named with a picture, and is repaired or handed to the framework as a task
- [x] With T1921 on main: Files runs in one language written in Latin letters and in Korean or Chinese, and what does not work is reported to the framework

## Log

- 2026-12-27T02:45Z started: Compare the running Files browser in English and the long test language on main. Check file names separately from translated labels.
- 2026-12-27T02:46Z In the current Files browser, only Name and Kind are shown. File sizes are not displayed. Byte counts and rates stay numeric in transferProgress.ts.
  - The four generic kind labels in filesTable.tsx are messages. Directory names in the sidebar and window title come from actual folder names. Home and Favorites are messages.
- 2026-12-27T02:47Z Kit extracted 25 message occurrences with 23 distinct IDs from the 46 production modules. All five TSX files passed its unwrapped text check. Every message gained brackets in pseudo-long.
  - The two toolbar counts and three transfer summaries each passed at 0, 1, 2 and 12,345, including singular forms and digit grouping. These are formatting checks only. The browser uses the total count when nothing is selected.
  - No untranslated app text surfaced in source review. The small probe and results are in build/t1924-text. Layout and real-language catalogs need separate checks.
- 2026-12-27T02:48Z I rendered Browse Home and 11 other views with the current main components and sample folders in English and pseudo-long, in both appearances. Files used 980 by 600 and its 680 by 360 minimum. The pictures and trees are under build/t1924.
  - The app is restricted to Linux at startup. The Mac renders use the offscreen Kit host and the actual Files component. The Home entry uses its own navigation controller. Other views supply specific folder, selection and search states.
- 2026-12-27T02:50Z In 12 pairs of accessibility trees, 409 messages had brackets. All 209 fields without brackets were folder and file names or search input preserved from English. This includes a Korean file name and a Chinese name.
  - The 48 pictures include empty, loading, unavailable, no matches, ordinary and selected counts and all four generic kinds. I saw no cut message. At 680 by 360 even the 12,345 selection left 246 points before Search. Only text widths and the centering of status messages changed. No app or framework fix emerged.
- 2026-12-27T02:50Z checked: Files is run in the made-up long language: every text that shows without brackets was never made translatable, and each is repaired
- 2026-12-27T02:50Z checked: Every text that is cut or pushes something away in the long language is named with a picture, and is repaired or handed to the framework as a task
- 2026-12-27T02:50Z blocked: Waiting for T1921 on main to gather the Files messages, fill both draft catalogs and exercise German and Korean. The current browser has no displayed sizes to check.
- 2026-12-27T02:56Z For the real-language comparison, include T658 and T1690. D407 already calls for translated standard folder labels. Show how the sidebar, title, table, terminal path and rename field differ before asking about any remaining choices.
- 2026-12-27T03:05Z Before the main check, I ran the candidate at aedd1397e offscreen. Each catalog had 23 drafts, with no missing, broken or stale messages. The follow-up 2268102ed only changes the declaration tool.
  - I compared 12 Files cases per language against English, including Browse Home, a failed folder, counts and search. The 209 data fields in each language stayed unchanged. At 680 by 360 the largest selection left 273 points before Search in German and 315 in Korean. No clipping found.
  - Kit has the results. Pictures and trees are in build/t1924/draft-de and draft-ko. This leaves the check on main and the Linux app launch open.
- 2026-12-27T03:10Z On a second clean Files export I followed the developer guide to add both languages, list the untranslated entries, fill the translations by matching message ID, source and location, and extract and check again. Both files matched the candidate byte for byte.
  - Once the catalog tool lands, separate the File menu from the File kind for translators. Check session language selection and installing dist/app.locales alongside the bundle in the offline recipe.
- 2026-12-27T05:42Z unblocked: Kit T1921 has landed. Checking the actual Files catalogs in German and Korean on main after build 37b.
- 2026-12-27T05:47Z The local Linux desktop has Node and headless Sway. I found no matching current Linux Kit module or Files bundle. The available arm64 module predates Files’ native file and Show request bindings. I am preparing a hosted launch recipe.
- 2026-12-27T05:47Z I exported main at 6e65f2741, matched its native module to 67e6c0310 from run 52063521299 and regenerated the catalogs. All 23 IDs and source messages per language matched. The middle cut shifted five file locations by one line. The new build wrote the two draft files beside the bundle.
  - I checked the 12 browser states offscreen in English, German and Korean at both appearances. Each translated run preserved 209 data fields across the 12 trees. At minimum width the title left at least 272 points before Search in German and 315 in Korean. The standard folders still use the names on disk here. T658 and T1690 cover their labels.
  - Kit has the results and OS has the packaging requirements in T1966. The offline recipe still lists only three files and the menu and kind share one message. Checking a Linux app launch separately.
- 2026-12-27T05:48Z The generated bundle in the private export has both catalogs. Each contains all 23 Files message IDs among 74 combined messages. Both drafts require KIT_LANG.
  - The hosted recipe checks two generated Home entries, localized labels and counts, and saves trees and pictures. Shell and Python syntax passed. A matching Linux module is still needed. No launch or hosted job was started.
- 2026-12-27T05:51Z The available local Linux host predates the Files bindings. Started an arm64 launch trial in 52065091143 using the matching modules of 52060409537. Its Kit and Files trees match the versions selected for T1966.
- 2026-12-27T05:52Z Hosted arm64 trial 52065091143 launched the Linux app from a clean bundle twice. I checked the pictures and accessibility trees in both drafts. Home, Favorites, search, kinds and the two-item count translated. Documents and Plan.txt stayed intact. I saw no clipping or missing glyphs.
  - The job passed. Its teardown logged container permission warnings after the pictures. Both starts used KIT_LANG. Session language choice and image installation remain separate. Kit received the result.
- 2026-12-27T05:52Z I built all six other image bundles at 67e6c0310. The five in Tasks, Messages, Painter, dev strip and shell each produced 52 draft messages per language. Demo had five. I sent the exact folders to OS for T1966.
- 2026-12-27T05:52Z checked: With T1921 on main: Files runs in one language written in Latin letters and in Korean or Chinese, and what does not work is reported to the framework
- 2026-12-27T05:52Z done
- 2026-12-27T18:49Z T2162 confirmed the 24 Files messages in each staged German and Korean catalog. Both desktop 41 and 42 choose English labels by default. Only the explicit preview override selects these drafts.
  - OS has a request to confirm both files on the installed image. Declaring a language for release remains separate.
- 2026-12-27T18:53Z OS will list both catalog files and sizes during the thirteenth image check. The draft reader check remains separate.
- 2026-12-27T20:33Z OS confirmed both draft catalogs on the test PC running image 1.20261227.7006. The installed Files locale folder contained only de.json (2,703 bytes) and ko.json (2,475 bytes).
  - This confirms packaging. The installed check did not switch the desktop language. The release list is unchanged.

## Result

Tested the long language and both drafts in Files. Linux arm64 showed German and Korean with unchanged names. T1969 separates two translation contexts and T1966 stages the catalogs in the image.

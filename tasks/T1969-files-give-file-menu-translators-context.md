---
id: T1969
title: Files — Give File menu translators context and stage the language files
status: done
owner: Files catalog agent
area: apps
created: 2026-12-27
updated: 2026-12-27T07:09Z
parent: T1924
---

## Goal

The File menu title and File kind share a single message in both drafts. A translator may need a different word. Give each a distinct meaning and refresh the source locations after T1932.

Update the offline instructions to include the generated catalogs. Keep both translations as drafts. Leave the image recipe to OS T1966.

## Done when

- [x] Generate both catalogs from the current sources. Preserve all existing translations, check that the menu and kind have distinct IDs and useful context and that no message is stale, missing or broken.
- [x] Stage a private copy from the documented commands and verify that the bundle can find both catalogs. Check the result with Kit and verify the change on main.

## Log

- 2026-12-27T05:50Z started: Separate the two meanings of File. Verify both built catalogs with the offline copy steps.
- 2026-12-27T05:51Z Both uses share J2eKUI7C. Kit includes the context in the ID and keeps translator notes separately. I will give each use its own context and retain the draft translations.
- 2026-12-27T05:52Z The menu now uses o1Gk17Oj and the kind uses pfV8qlzg. Repeating the CLI extraction left both catalogs byte-for-byte unchanged. Each check found 24 drafts with zero missing, broken or stale messages. The offline commands built a 485 KiB bundle and staged both catalogs without warnings.
- 2026-12-27T05:54Z Checked the staged menu title and Kind cell with the Linux startup replaced in memory. Both read Datei in German and 파일 in Korean, with File for the session alone.
  - Both also returned distinct test values from separate sample catalogs. All prior translations survived, including plural forms. All nine filesTable tests passed. No Linux window or OS image was tested.
- 2026-12-27T05:54Z Signed local commit 515e8492a on kit/t1969-file-context. The worktree is clean and the whitespace check passed. Handed to Apps for review with Kit and verification on main.
- 2026-12-27T05:54Z checked: Generate both catalogs from the current sources. Preserve all existing translations, check that the menu and kind have distinct IDs and useful context and that no message is stale, missing or broken.
- 2026-12-27T05:54Z Verified the signature of 515e8492a and checked that it applies to main. I ran the README commands again. The staged directory matched the first build byte for byte. Each catalog kept its original wording, with 24 Files drafts among 75 combined messages. Nine Files table checks passed.
  - With the Linux startup replaced in memory, the bundle used the draft language only when asked. Two different sample labels for File reached the right places in each language. Kit has the patch for its joint run.
- 2026-12-27T05:54Z blocked: Waiting for Kit’s joint run on both targets and comparison with main.
- 2026-12-27T06:00Z Kit included a49e18891 in joint 38 at 5bf396b51. The whole Files tree matches the reviewed local commit. Run 52065912802 started on both Linux architectures and macOS.
  - T1626 keeps the middle cut on the Name column. The candidate uses that option. Check the result with the newer emoji sizing after landing.
- 2026-12-27T06:11Z The arm64 build finished. Hosted trial 52067202660 uses its matching modules at 5bf396b51. It stages Files using the documented steps and opens three fresh windows with generated names, including a long one with emoji. Check the ordinary language selection first, then German and Korean.
- 2026-12-27T06:13Z I inspected all three windows from arm64 trial 52067202660. With German and Korean in the session list only, Files stayed in English. Each explicit draft choice translated the sidebar, count, search and Kind values. Both distinct File messages were present.
  - The name column kept the initial book emoji and final.txt visible in every window. The accessibility tree had the same full generated name each time. The build took 363 ms and the command took three seconds after 33 seconds of preparation. The full run and main comparison are separate.
- 2026-12-27T06:28Z The arm64 unit checks passed on 5bf396b51. The combined run remains open. The Now Playing check could not find its test player on arm64. I notified Kit.
- 2026-12-27T06:33Z The signed change 7ee572619 in Kit’s second combined run matches the Files tree I reviewed. Only T1978’s test diagnostic follows it. Run 52069364401 at 55c3119db includes the repair for the missing test player.
- 2026-12-27T07:09Z unblocked: Kit run 52069364401 passed both Linux targets. The reviewed Files catalogs are on main.
- 2026-12-27T07:09Z I verified c5eeac4b6’s signature. The Files tree there matches 515e8492a. The only later Files change in this group is T1978’s test diagnostic. Both apps on main at 0a4ee3a16 match the tested branch.
- 2026-12-27T07:09Z checked: Stage a private copy from the documented commands and verify that the bundle can find both catalogs. Check the result with Kit and verify the change on main.
- 2026-12-27T07:09Z done

## Result

Translators can distinguish the File menu from the file kind. The staging instructions include both draft catalogs. Verified the private staging and the three Linux arm64 language examples. Installed image delivery is separate in T1966.

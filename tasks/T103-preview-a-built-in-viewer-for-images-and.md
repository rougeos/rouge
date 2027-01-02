---
id: T103
title: Preview: a built-in viewer for images and PDFs (D168)
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-17
updated: 2027-01-01T15:39Z
blocked: Waiting for image 37 to try the rebuilt Preview package with OS in T844. Check the installed tag, access from Files, the neighboring file, PDF size and two independent windows on both processors.
---

## Goal

For the desktop's vision, not for now.

The owner, 2026-12-17: "To add to the DE vision: quick look/preview equivalents." (D168).

This task is the Preview half: a built-in app that opens images and PDFs, the default for both, in the manner of Preview on macOS.

What it covers beyond viewing is not decided (Q163): on macOS, Preview also marks up and signs PDFs, fills forms, reorders and merges pages, crops, resizes and converts images.

It shares its rendering of each kind of file with Quick Look.

Created by the OS coordinator from the owner's message; the apps coordinator owns it.

## Choice

How far should the first release of Preview go?

I recommend opening images and PDFs with zoom, fit and page navigation first. This gets a viewer working in Files and gives Quick Look a shared rendering path.

Editing adds decisions about undo, saving and preserving the original. We can design the viewer while you choose.

1. Viewing first, choose editing features later
2. Include basic image editing, such as crop and rotate
3. Include PDF markup and forms
4. Include both image editing and PDF markup

Lean: 1

## Answer

- 2026-12-23T07:17Z option 1: Viewing first, choose editing features later

## Done when

- [x] The app's scope put to the owner: viewing only, or which editing
- [ ] Images and PDFs open in it by default, on both architectures

## Log

- 2026-12-17T23:27Z assigned: kit coordinator
- 2026-12-17T23:27Z Taken by the kit coordinator, who coordinates apps for now; queued, not started. It shares its rendering of each kind of file with Quick Look (T102).
- 2026-12-18T22:46Z Held, not worked on: the owner, 2026-12-18, "Actual apps will also be a different coordinator."
  - This task waits for the apps coordinator; the kit coordinator only keeps the watch on the area until then.
- 2026-12-22T03:16Z assigned: apps coordinator
- 2026-12-23T06:16Z started
- 2026-12-23T06:16Z The owner picked Preview after Files in T118. The first common work is displaying local images and PDFs. OS T640 is checking image decoding for Files, Quick Look and Preview.
- 2026-12-23T06:16Z asked: How far should the first release of Preview go? I recommend opening images and PDFs with zoom, fit and page navigation first. This gets a viewer working in Files and gives Quick Look a shared rendering path. Editing adds decisions about undo, saving and preserving the original. We can design the viewer while you choose. (1: Viewing first, choose editing features later; 2: Include basic image editing, such as crop and rotate; 3: Include PDF markup and forms; 4: Include both image editing and PDF markup)
- 2026-12-23T06:16Z checked: The app's scope put to the owner: viewing only, or which editing
- 2026-12-23T06:32Z The owner put Quick Look ahead of the standalone viewer in T118. Keep the design available and give T650 and Kit T102 priority for shared image and PDF work. This leaves the editing choice open.
- 2026-12-23T07:17Z answered: option 1 (Viewing first, choose editing features later)
- 2026-12-23T07:18Z The owner, 2026-12-23 UTC
  - “Viewing first, choose editing features later”
  - The first release covers images and PDFs, including zoom, fit and page navigation. The sample and the shared decoder can proceed. Opening real files by default on both architectures is still outstanding.
- 2026-12-23T07:21Z OS T675 proposes one confined helper for pictures and PDF pages. Requested original dimensions, page size and count with the first image to support a correctly sized window and navigation without a second decode.
- 2026-12-23T07:54Z T675’s Flatpak trial leaves a decision for the owner. OS proposes keeping one restricted environment per running app and starting one decoder per file inside it. The alternative is a fresh environment per file or a host service.
  - The stock runtime lacks the PDF commands. Asked OS and Kit to coordinate one owner question about that path. Preview’s viewing scope stays images and PDFs. This does not delay the Files design or the image path.
- 2026-12-23T07:57Z OS has since measured one new Flatpak sandbox for each file at 100 ms for the trial image. That fits the existing package model and avoids keeping files in the same sandbox. The OS coordinator is taking this route under the existing permissions. The earlier proposal for a persistent environment is dropped.
  - The common call is Kit T681. OS plans to carry the PDF command in the existing framework extension after the image helper, with size and speed still to check. If that requires new privileges, service or delivery choices, bring them to the owner before changing the design.
- 2026-12-23T09:30Z Proposed Preview as the first real app to check against OS delivery stage 2 (T245, 45370f859). Its test id is com.rougeos.Preview. Files and Settings stay in the image.
  - Asked OS whether the existing permissions cover reading the selected document on both cold and running launches and the confined decoder for images and PDFs. The viewer needs no network, access to all of Home or permission to edit the original.
  - The OS trial installed and updated a test app. It used test keys and did not publish Preview.
- 2026-12-23T09:31Z T701 tracks OS checks for the desktop entry and the actual document permissions. A stock Flatpak trial in Kit T661 found a second document remained readable by the running app after the second instance exited. The exported entry and the effective write grant on our image remain unverified. T625 is the existing owner question on Open dialogs.
- 2026-12-23T09:33Z OS tried an exported entry on the lab machine with a test app (T701). The running copy could read a second document, and adjacent files were hidden. Normal forwarding also allowed writes to the selected file. A grant made explicitly for reading prevented changes.
  - T625 now covers both the Open dialog and opening from Files. Preview only needs to read, but the current route can grant more. Leave that policy to the owner.
  - For the image trial, OS will remove the test image’s broad Home override for Preview. The PDF command is still missing from the extension. T702 checks only the inputs to packaging.
- 2026-12-23T11:12Z Preview has its own workspace on main at 810fae12e. T710 covers loading one document and switching pages with a controlled decoder. T738 connects the Kit reader. No viewer launch is available yet.
- 2026-12-23T11:17Z OS T245 is on main at 253cc2fef. The shared extension and app bundle were proven using test keys. Preview’s trial still needs its own launcher, original-file handoff and T701 on the image. No public registry or real signing key is in use.
- 2026-12-23T12:44Z T738 and T765 landed in 68cdcbc2f and 84ca90ec9. The reader now keeps a page tied to the document version and uses Kit for pictures and PDF pages. Both Linux unit jobs passed. Installed helper and Flatpak handoff remain in T701.
- 2026-12-23T13:55Z D239 requires Preview to declare that it only shows documents. Verify the file is readable and unchanged through Files and the Open dialog. Kit T625 is defining the declaration. Keep editing outside the current scope.
- 2026-12-23T13:57Z OS confirmed a prior write grant can outlive a change to a viewer declaration. The installed declaration must be in place from Preview’s first package. The two entry routes need independent tests with fresh grants.
- 2026-12-23T14:07Z Kit confirmed the declaration in D239. Preview will set opensReadOnly in its kit metadata from its first package. T849 connects the viewer to the existing reader. Both installed routes still need fresh grants and real files.
- 2026-12-23T15:19Z OS T527 reserves first-party IDs. The T702 input check remains valid for distribution. Use Kit T883 to package an account-installed trial under another ID, with corresponding desktop entry, bus name and private folders. T844 checks the read-only key. Verify Files and Open with fresh grants separately.
- 2026-12-23T16:44Z The single-image trial now passes generated checks for early dimensions and closing while a read is in progress. A large image still needs the fitted viewport before decoding to avoid extra work on high-density displays. Kit is checking that order in T865 and T912. T910 covers native sizing. No change to default opening or grants.
- 2026-12-23T16:46Z Checking the package inputs again for the trial ID and the read-only declaration in the current Kit command. The earlier package experiment predated D239. No actual default is being registered.
- 2026-12-23T16:46Z Replaying the package input check with T883 and the current viewer. Using generated metadata and a stand-in framework descriptor only.
- 2026-12-23T16:47Z Kit 649ad75fa rejected kit.opensReadOnly as an unknown declaration field in all four cases. No package or desktop entry was produced.
  - Used com.rougeos.Preview and --id org.example.PreviewTrial with image/x-preview-trial, both x86_64 and aarch64, and the T702 stand-in descriptor. Reported to the apps coordinator for Kit.
  - T625 documents the declaration. T844 checks installed entries. Neither provides the missing package output.
- 2026-12-23T16:47Z All four package attempts stopped at declaration validation on T883. Kit T920 now covers the missing opensReadOnly field for the package and service-files commands. Keep Preview unregistered until the read-only declaration and both installed routes work.
- 2026-12-23T16:48Z A separate control bundled the viewer export without the read-only declaration. All four controls matched their IDs in metadata, desktop filename, icon and packaged declaration.
  - Exec=start --files %F and the executable kit-run wrapper preserve the file list. Kit parsed zero, one and two synthetic paths including a space.
  - The viewer revision lacks a main entry. The control re-exported Preview only. No real read-only package, runtime, bus, private folders or grant tests. The control must not be installed as Preview.
- 2026-12-23T16:48Z blocked: Waiting for Kit T920 to write the required read-only declaration, T910 for the real image window, and T844 for both installed grant checks. PDF viewing in the package still needs the helper tools.
- 2026-12-23T16:55Z unblocked: Rechecking the T920 candidate on generated inputs. No installation or grant checks yet.
- 2026-12-23T16:56Z Retesting T920 at bd57a22c2 and the spelling check at 8f3993c91. Both use the viewer from 829a6291c and a generated bundle-only entry.
- 2026-12-23T16:57Z T920 replacement 8f3993c91 passes both generators for com.rougeos.Preview and org.example.PreviewTrial on x86_64 and aarch64 package inputs. Package trees match bd57a22c2.
  - Each exported and service desktop entry has exactly one X-Rouge-OpensReadOnly=true, the synthetic image type and --files %F. Both commands refuse opensReadonly without writing output.
  - Checked package IDs, names, icons, runtime and SDK labels, launcher, generated bus names and units, and parsing zero to two synthetic paths including spaces.
  - Used the T702 stand-in descriptor and a bundle-only viewer export from 829a6291c. No install, launch, default registration, runtime access or grant checks. T844 remains open.
- 2026-12-23T16:58Z blocked: Package generation passed with Kit T920. The installed viewer still needs the T910 window, T844 read-only grants and a packaged PDF helper. T643 holds the design review.
- 2026-12-23T20:10Z T910 has now passed the controlled one-window checks on both Linux targets. In T1014 the current public reader still reports unsupported in a Flatpak even for JPEG and PNG. Asked Kit to schedule the remaining Flatpak part of T681. A PDF also needs the Poppler tools.
- 2026-12-23T20:14Z T1014 reproduced all 68 package files with a generated entry point. The trial opened the requested document through a controlled host, but produced no pixels. Asked Kit for the confined reader in T1016 and OS for the helper in the shared extension in T1017. T844 still needs installed grants.
- 2026-12-23T20:35Z T1026 passed eight controlled Linux arm64 cases with the T1014 entry and Kit reader at 91b50aa73. All documents closed. The direct Linux helper decoded a JPEG outside Flatpak. In the packaged path only the host and helper launch were controlled, and closing dropped late answers.
  - Still needed together are the actual installed grant from T844, real sandbox cancellation in T1016 and the extension from T1017. Keep PDF and additional documents separate.
- 2026-12-23T20:35Z For clarity, the Flatpak simulation included its presence marker, the extension, the helper process and its replies. The direct JPEG check used a real helper. Neither check drew a window.
- 2026-12-23T20:38Z Kit found one helper out of 60 still alive after a 15 second timeout in the earlier sandbox trial. T1026 verified Preview behavior against that earlier version with a controlled launcher. T1029 follows the new method at 13b60dc54. Kit T1016 is checking real processes.
- 2026-12-23T20:43Z Reviewed T1029 against the revised Kit reader. The generated Preview trial closed 96 documents and released all 36 registered pictures with a controlled launcher. For future repeat launches, wait for the previous view to unmount or use a separate window lifetime.
  - Kit reports 180 real cancellations per architecture in 78671ab77. The longest took 57 ms on x86_64 and 79 ms on arm64. T844 and T1017 still cover installed access and delivery.
- 2026-12-24T08:46Z The one-image window from T910 is on main as d8c3c17a4. T643 keeps the approved layout. The shared gesture sample in T1120 awaits feedback.
  - OS landed the confined picture reader in f63033f09. The x86_64 rerun 51504923165 passed after restoring the test platform’s file type data. I checked the earlier arm64 run in T1313. Its test app read JPEG and PNG and the helper refused an unconfined read. This covers the shared extension on a substitute runtime, before installing Preview.
- 2026-12-24T08:46Z blocked: Awaiting the installed read-only grant in T844, a full runtime check in T1017 and PDF delivery in T701. T643 and T685 cover motion and how other documents open.
- 2026-12-24T11:13Z T1413 traced two missing connections. Files on main enables Open only for folders. Preview on main has a viewer component but the entry point and package declaration were generated just for T1014. Read-only installation and the public file action remain separate checks.
- 2026-12-24T11:17Z T1413 confirmed the older example packages are missing the current Kit interface header. A rebuilt trial package showed two different JPEGs correctly in two fresh processes. An explicit trial guard rejected a second open in a retained process. That experimental guard is unsuitable for the installed app. T685 still covers simultaneous documents.
- 2026-12-24T11:36Z Preview candidate ef6a2a2bf now packages from its own three additions. The first JPEG and a fresh open after closing the last picture passed on Linux arm64. It declares only JPEG and PNG, read-only. A simultaneous Open gets a declined focus answer, which cannot retract the earlier bus delivery. This is for an image trial only.
- 2026-12-24T11:47Z T1419. I verified both decoders with the same T1417 bundle on a temporary arm64 guest. Measured from Open, JPEG took 26.56 ms to the first image and PNG 32.01 ms. Each is one request in a headless host. The files and both sets of pixels matched. The installed route remains open.
- 2026-12-24T11:52Z T1422 checked both package trees against the 076c9059fbde-26.08 extension. The installed placement trial needs one source revision carrying the viewer and Kit T426. Building each dependency at the older pin rejects isRestorable, though the prepublication version strings match.
- 2026-12-27T09:47Z T1017 verified JPEG, PNG and AVIF on the stock platform on both architectures with a test app. T701 still needs Preview itself, a document selected through the portal and PDF.
  - D542 settles the second window question in T685. T2020 extends the private image trial from T1417. The reader change in T2019 is with Kit for its combined checks.
- 2026-12-27T09:47Z blocked: Check the installed read-only grant in T844 and the packaged viewer and PDF in T701. T643 covers gestures. T2020 checks two documents in a private trial.
- 2026-12-27T09:51Z The T2020 trial kept each read, zoom command and close event with its own window. Check focus, actual placement and display changes again on a desktop. The trial used a simulated host.
- 2026-12-27T09:51Z blocked: Waiting for the installed grant in T844, the viewer and PDF delivery in T701 and the gesture review in T643. Verify two documents on the installed desktop.
- 2026-12-27T10:13Z T2023 compared 720 and 864 point page limits for the design trial. Try the same Letter page upright and sideways, then a short work area. Keep the margins outside the measured paper area so they stay fixed when Kit fits the window.
  - Use a timely first page size once. Keep later pages and changes in display density separate from the opening size. Check a late answer and a restored placement too. The packaged helper still rejects PDF in T701.
- 2026-12-28T02:43Z Use the T1417 packaging candidate with T2020 and T2022 for the installed check. Open two documents at distinct scales with the real T844 read grant, close either one and reopen after the last closes. T643 and T701 remain prerequisites.
- 2026-12-28T07:40Z Preview reopens a document for each new page or resize. For the T2305 disk trial, keep access to the selected document between reads. Try two documents in one app, close one and read another page of the second.
  - Check that quitting releases both holds. Losing the drive must never silently reopen a different document with the same name. The installed grant still needs T844.
- 2026-12-29T19:10Z T701 closed after the file access trial. The framework extension delivered image decoding in T1017. Packaged PDF support now has its own task, T2646. The installed Preview trial still needs two documents and a read-only grant.
- 2026-12-29T19:10Z blocked: Waiting for installed read-only access in T844, packaged PDF support in T2646 and the gesture review in T643. Open two documents on the installed desktop and close each in turn.
- 2026-12-30T22:33Z The owner approved the T643 zoom interaction. The real viewer passed live motion checks on both processors with generated pages in T1120. The trial host added a title bar above the toolbar. Check the installed launcher opens with unified controls and no second title bar.
- 2026-12-30T22:33Z blocked: Waiting for installed read access in T844, packaged PDF checks in T2646 and first-page sizing in T643. Open two documents on the installed desktop and close either without disturbing the other.
- 2026-12-31T01:21Z The packaged reader in T2646 opened a PDF, stopped work when cancelled and opened a second document on both Linux architectures. The real Preview launcher and its read-only file access still need T844.
  - Kit is tracking the second decoding of page one in T2830. In T643 the updated thumbnail control passed on both architectures and awaits desktop 83.
- 2026-12-31T01:21Z blocked: Waiting for the installed read-only grant in T844 and the viewer in T643. Check first-page size, open two documents from Files and close either window without disturbing the other.
- 2026-12-31T09:07Z The viewer code in desktop 85 matches T643. It still needs its installed entry. The private T1417 package declares read-only access for images and does not include PDF. Keep the two-window work from T2020 and the focused-window close action from T2022 when updating it.
  - Asked OS and Kit whether the direct Files check in T844 can run separately from enabling the Open dialog. Both routes need the installed checks.
- 2026-12-31T09:11Z OS and Kit confirmed that Files can still give write access to a viewer. Kit is adding the read-only handoff in T2904 for desktop 86. This does not block the desktop 85 viewer changes.
  - OS can check the Files route independently in T844. Include a neighboring file the viewer and editor cannot read. Check the Open dialog with T659 separately.
- 2026-12-31T09:11Z blocked: Waiting for the Files handoff in T2904 and installed read-only checks in T844. Verify the launcher, first-page size and two independent windows with the T643 viewer.
- 2026-12-31T10:50Z Read the T2904 packaging change at a926ec8df5. Rebuild the viewer package with the matching desktop 86 tools. A package made with the earlier tools lacks the installed read-only entry even when its source requested one.
  - Kit reports read-only handoff from Files with the rebuilt test viewer on both processors. The actual Preview package, neighboring file check, PDF launch and two-window trial are pending with OS.
- 2026-12-31T11:04Z I compared the changed Kit and desktop paths in desktop 86 candidate ae74e6f850 with the T2904 revision a926ec8df5. They match. Repackage Preview with those tools once they land. Image 37 must verify the actual grant, including that an adjacent file stays unreadable.
- 2026-12-31T11:04Z blocked: Waiting for desktop 86 to land and image 37 to test the rebuilt Preview package with OS in T844. Check access from Files, the neighboring file, PDF size and the independence of two windows.
- 2026-12-31T11:26Z The T2904 files in the current desktop 86 candidate 17b7ec7134 still match a926ec8df5. For the image 37 test, check for opens-read-only in the rebuilt package and in X-Flatpak-Tags on the installed entry. The older T1417 trial opens one picture at a time. It lacks PDF and predates the current workspace and license.
  - Keep the folder test separate from the neighboring-file check. Verify the actual Preview package on both processors with fresh documents, independently of the small viewer in T844. No installed result yet.
- 2026-12-31T16:49Z Desktop 86 is on main at 77bfc5ef59. I checked that the packaging code and document tests match the T2904 revision a926ec8df5. The packager writes opens-read-only into the Flatpak tags when the app requests it.
  - The installed entry and access from Files must still be checked on image 37. That route can be tested separately from Open.
- 2026-12-31T16:49Z blocked: Waiting for image 37 to try the rebuilt Preview package with OS in T844. Check the installed tag, access from Files, the neighboring file, PDF size and two independent windows on both processors.
- 2027-01-01T02:30Z Image 37 is on main, so the installed check can start. Preview’s source on main has no package manifest yet and is in no image. An agent packages the current source with the tools of desktop 86 and tries it on both processors: pictures and PDF from Files, windows, and no change to an opened file. T844 passed with the test viewer already.
- 2027-01-01T02:33Z t103-preview37: Preview's package declaration and entry are on branch kit/t103-image37: JPEG, PNG and PDF, read-only, no permission for folders or network. Tests and types pass on the Mac. Next: build the Flatpak with desktop 86 and try it on image 37.
- 2027-01-01T02:46Z t103-preview37: Flatpak folders of Preview built for both processors with the tools of desktop 86 (hosted run 53077076455): opens-read-only tag and X-Rouge-OpensReadOnly in the entry, JPEG, PNG and PDF, sockets wayland and devices dri only. Preview's 44 tests: 43 pass, 1 skipped on each processor (runs 53077076455, 53076643167). Installed check next.
- 2027-01-01T03:16Z arm64, installed image 37, trial id: JPEG and one PNG open and are drawn, one window per file, closing in either order works, the app ends after the last close; the file given is read-only in the sandbox and its neighbor is not there. PDF pages and one of the two PNG files say they cannot be displayed; cause being looked for on x86_64.
- 2027-01-01T04:15Z Preview was failing to show about half of all opens from a sandbox (inode numbers read signed by Node, unsigned by Kit); fixed on kit/t103-image37, and PDFs with their pages and zoom now pass on both processors. The menus stay in the window, as the desktop bar shows none of a sandboxed app's.
- 2027-01-01T04:26Z x86_64, final code: File > Close Window from the window's menu closes the window and Preview exits. Details and what is not checked: build/apps/image37-preview.md.
- 2027-01-01T04:29Z The trial on image 37 is done, and I read the code. Preview packages and runs on both processors. Its product code is one commit on desktop 89, kit/t103-land at 212fc81559, for desktop 90. Types and 43 tests pass on it, 2 skipped on the Mac.
  - Nothing on image 37 opens a document by hand, since Files opens folders only. T2992 connects that.
  - About half of the documents were refused as changed. Repaired in Preview; the cause in Kit is T2993.
  - T2995 asks OS to put it in the image. It still has a placeholder icon.
  - Seen and open: the line under the title is cut off in a narrow window, and a window sometimes opens at the standard size instead of the picture's.
  - Its menus are in the window, because the desktop's bar shows none of a sandboxed app. Once T2981 is in, look at them again, or they show twice.
  - Evidence of the last state: 53084547713, 53084542565, 53084537829, 53087177695.
- 2027-01-01T04:31Z The public log of one trial run, 53078754862, showed the password and recovery key of a throwaway account in a virtual machine that is gone. With the lead's word its log and its attached files are deleted from GitHub. The other 16 runs of the branch were read and show none.
- 2027-01-01T04:49Z Kit repaired the cause of the refused documents (T2993), in the small build after desktop 89. Preview's own way round stays correct beside it, and can go once that build is on main. A document from the real portal has to be tried again on the next image.
- 2027-01-01T06:25Z Preview's own windows draw no menus any more, on kit/apps-90 at 9d9519c90f. From desktop 90 the desktop's bar shows the menus of a sandboxed app (T2981), and they would show twice. Notes and Terminal do the same.
  - The zoom commands the owner asked for stay in the View menu of the bar, with their shortcuts, and in the toolbar.
  - Types and 43 tests pass. Not seen yet with the real bar: that is for the image.
  - Preview still has a placeholder icon.
- 2027-01-01T11:15Z Desktop 90 is on main (411d25c039), with this task's part in it. What is left is the look on an installed image, image 40.
- 2027-01-01T11:43Z Image 40 is on main (4699e2b22a) and holds this. The check on an installed system has started, on x86_64; arm64 follows.
- 2027-01-01T12:46Z TEST image 40 (x86_64): Preview opens PNG, JPEG and PDF from the dock's Downloads card, pages a PDF and says when a file is damaged. Files itself opens no file yet (T2992 is not in desktop 90).
  - Ctrl+Q does nothing in Preview; the menu's Quit works. It still has the placeholder icon.
- 2027-01-01T15:39Z Image 40, x86_64 (full run 53133603452, play set): a PNG and a PDF asked of the system open in Preview, their default, with read-only access; the card in Downloads was seen earlier (53137634990). Not seen on arm64, and not from Files before desktop 92.

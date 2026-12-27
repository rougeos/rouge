---
id: T2065
title: Menu bar: an app's second window shows the app's name, not its program's
status: done
owner: t378-toolkit-look
area: kit
created: 2026-12-27
updated: 2026-12-27T18:41Z
---

## Goal

Two of LibreOffice's windows, its welcome and its question at saving, say "soffice" as their app. The menu bar then shows "soffice" as the app's name, and so does the line "Asking for attention: … soffice".

Seen on the test PC with the published image on 2026-12-27.

The desktop knows from the sandbox whose window it is. So the name can come from there whenever a window belongs to a sandboxed app, whatever the window says of itself.

## Done when

- [x] LibreOffice's welcome window and its question at saving show "LibreOffice" in the menu bar and in the notice that an app asks for attention
- [x] An app that is not in a sandbox shows the name it shows today
- [x] A program in one sandbox cannot show the name of another app

## Log

- 2026-12-27T15:31Z assigned: t378-toolkit-look
- 2026-12-27T15:33Z started
- 2026-12-27T15:33Z Read, before anything is built: where the name comes from today.
  - The compositor sends the menu bar what a window says of itself as its app, and the menu bar looks that id up among the installed apps. LibreOffice's welcome says soffice, which no entry names, so soffice is shown.
  - The compositor already knows the app of every sandboxed window from its sandbox. It does not use that for this line.
  - The development strip shows the ids as they come and looks no name up.
  - Proposed to the coordinator; nothing is built before the answer.
- 2026-12-27T15:38Z The coordinator's word (15:33Z): build it as proposed. One app has one name, so LibreOffice's Writer says LibreOffice too.
  - Written, on kit/t2065-app-name at 0cc94e8e4. For a window of a sandboxed app the compositor tells the menu bar and the strip the app's id as its sandbox gave it, and nothing if it gave none. A program in no sandbox is told as before, by its own word. The strip looks names up as the menu bar does.
  - Looked for a third place that names an app by its window's word, and found none. There is no dock and no window switcher yet, only the dock's prototype. The list of apps that the dock is to read goes by the sandbox already, so Writer's window counts for LibreOffice there. A stuck window is marked in its own frame, without an app's name.
  - Running: the desktop workflow (52131359907), the kit workflow (52131363421), and a hosted job that shows LibreOffice's windows under the real menu bar and strip, before and after.
- 2026-12-27T15:55Z With LibreOffice itself, from Flatpak, under the real menu bar and strip (hosted run, arm64)
  - Writer's window: "LibreOffice Writer" before, "LibreOffice" with the change. The welcome: "soffice" before, "LibreOffice" with it.
  - A program in no sandbox is named as before.
  - The new check failed with the change too, by its own fault: nobody had pressed a key yet, and before that no window asks for attention (T1523). It now has a key first.
  - LibreOffice's question at saving did not come: its welcome stood in front. The trial now closes that first. Both run again.
- 2026-12-27T16:09Z checked: LibreOffice's welcome window and its question at saving show "LibreOffice" in the menu bar and in the notice that an app asks for attention
- 2026-12-27T16:09Z checked: An app that is not in a sandbox shows the name it shows today
- 2026-12-27T16:09Z checked: A program in one sandbox cannot show the name of another app
- 2026-12-27T16:09Z Seen with LibreOffice itself, under the real menu bar and strip (second hosted run, arm64, pictures looked at)
  - The question at saving: the menu bar said "soffice", now "LibreOffice". The same for the welcome.
  - Asking for attention, Writer with its welcome, and Writer with its question: "LibreOffice Writer, soffice" before, "LibreOffice" now.
  - A program in no sandbox is named as before.
  - The compositor's checks: without the change two fail, with it all 505 pass on both renderers. One of them has a window that claims another app's id from its sandbox, and it is not believed.
  - The desktop workflow on the branch failed in those two checks only, for the check's own fault that is fixed since. It runs again once the kit workflow has ended.
- 2026-12-27T16:34Z The kit workflow is green on both architectures. The check's fix is pushed (8a582391a) and the desktop workflow runs on it.
- 2026-12-27T17:00Z Handed in: kit/t2065-app-name, 8a582391a
  - The desktop workflow is green in all four parts (52138400417, arm64), the two checks that were red among them. The kit workflow is green on both architectures (52131363421), on the commit before, which differs only in the compositor's check.
  - Not checked: the desktop workflow on x86_64, a real screen, the image.
  - The branch kit/t2065-trial is a trial and never lands.
- 2026-12-27T17:00Z blocked: the coordinator's landing
- 2026-12-27T18:41Z done

## Result

On main with 993d12960. The menu bar and the notices name an app by its installed entry, also for a window whose program has another name. The whole run 52149312574 was read job by job on both processor types and macOS.

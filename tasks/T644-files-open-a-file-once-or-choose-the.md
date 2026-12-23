---
id: T644
title: Files — Open a file once or choose the default app for its type
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T07:57Z
parent: T572
---

## Goal

Connect Files to the shared Kit entry point in T625. Let a person open one file in an app without changing the default, or explicitly choose the app to use for that type in future.

Keep the current selection and folder on cancellation, failure or a missing app. Consult the declared handlers through Kit.

## Done when

- [ ] Review the interaction with the owner. Verify one-time opening leaves preferences unchanged.
- [ ] Verify explicit changes appear in Settings. When a saved app is gone, let the person choose again.
- [ ] Open an actual file on the installed system with a declared handler.

## Log

- 2026-12-23T06:17Z Depends on the Kit T625 interface. The first example for Preview is opening a local image while keeping the default unchanged unless requested.
- 2026-12-23T06:30Z Asked Kit how to pass exact Linux names through the chooser and distinguish cancellation, delivery, a missing handler and denied access. Two different byte names can look identical in Files (T526).
- 2026-12-23T06:37Z Kit confirmed that T625 will accept exact filename bytes and distinguish delivery, cancellation, no app and refusal. The caller interface is still being written.
- 2026-12-23T06:45Z For T576 the Apps coordinator requested Files as the image default for folders wherever it ships. Another installed handler alone should leave that default intact. The person’s explicit choice takes precedence.
  - OS will check the system list. The entry must be absent in images without Files. The scope of folders Files accepts is unchanged.
- 2026-12-23T06:56Z Reviewed the three proposed Kit calls. They cover plain Open, Open With and listing available apps. Check a missing saved app with no alternative and with just one. Keep access refusal distinct from a missing answer and avoid retrying an uncertain delivery.
- 2026-12-23T07:11Z OS T576 tried the directory default with a stand-in desktop entry in a development image container. Files remained the default beside another handler and an explicit user choice took precedence. Our package declares inode/directory. The corresponding check in a real session remains outstanding.
- 2026-12-23T07:41Z assigned: Files actions agent
- 2026-12-23T07:41Z started
- 2026-12-23T07:41Z Kit has written the caller interface on kit/t625-default-apps. Prepare the Files controller on generated inputs while Kit runs the corrected package. Keep the regular Files design and the other previews available.
  - Start with one Open on an image. Preserve the exact file name and selection. A second press during delivery must not submit again. A missing answer is distinct from cancellation because another app might have received the file.
- 2026-12-23T07:43Z The T625 candidate at 42b49418a provides default Open, one-time Open With and listing handlers. It offers no call to save a future default yet. Keeping that step separate.
  - Preparing a controller on generated inputs. The selection stays with Files while a request is pending, cancelled or declined.
- 2026-12-23T07:46Z Staged the controller against T625 at 42b49418a with the candidate packages isolated under build. Files typecheck passed. The hook accepts only file entries and hands Kit the selected key and every parent as exact bytes.
  - Os-level choices are simulated in the upcoming checks. No app has been launched, no preferences changed, and there is no visual registration.
- 2026-12-23T07:52Z Five focused nonvisual checks and the Files typecheck passed against T625’s candidate. They exercise byte names and lookalike text, explicit replacement after a saved handler disappears, one-time launch selection, same-turn duplicate requests, cancellation, an uncertain delivery, stale results and distinct refusal reasons.
  - The controller cannot write preferences. The tests supply declared apps and responses, so actual preferences and delivery on the installed system remain unchecked.
- 2026-12-23T07:53Z Reviewed the controller and five generated cases. Stage the one-time Open With interaction and a separate explicit change of default. Include the missing saved app case. Keep both actions simulated until Kit supplies the chooser and writer.
- 2026-12-23T07:56Z Staged the isolated design with JPEG samples. Open With offers the declared apps and marks the current default. Remembering an app requires a separate choice. A missing saved app leads to an explicit selection, even with a single remaining app.
  - The controller is still on generated responses. The sample retains its default only while the example is open. No matching module at c08219bbb, so the offscreen copy uses 1d35177c5, where the Files sources and dialog controls match.
- 2026-12-23T07:56Z Files typecheck passed. Drew the starting selection, the one-time choice, the explicit change of default and the missing saved app in both appearances using the existing matching module. In the last example, Open Once stays disabled until the remaining app is chosen.
  - The coordinator has the drawings for review. No preview was registered and no native build was added.
- 2026-12-23T07:57Z Reviewed the initial toolbar, ordinary chooser, explicit change of default and missing saved app. Open Once is distinct from Set Default and Open. Even with only one replacement left, the user must pick it before opening. Cleared the two generated design entries for review.

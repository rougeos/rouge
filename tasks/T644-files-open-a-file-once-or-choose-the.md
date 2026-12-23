---
id: T644
title: Files — Open a file once or choose the default app for its type
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T07:46Z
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

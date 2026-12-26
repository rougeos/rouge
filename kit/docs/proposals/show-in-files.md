# Show in Files: an answer that says whether the item was selected

**State: the framework's part is built** (T1041, 2026-12-24); Files' and Settings' are not. How to call it:
[@rouge-kit/apps](../../packages/apps/README.md#show-in-files). Checked over a stand-in for Files
(`packages/components/test/show_in_files.py`), not on the image and not under our compositor.

Written on 2026-12-23. It is the framework's part of what T1040 found.

**The problem.** Storage in Settings lists large files and wants a Show in Files button. Opening the
folder (`openFile`) cannot serve it. `delivered` is said when the launch is queued: the window is
already in front, Files' code has not run, and nothing was selected. A path rebuilt from the names on
screen led T1040 to another folder. A measured file may also be gone, or be another file under the same name.

**The proposal.** A request of its own, which Files answers. Opening a file or a folder does not change.

## The request

```ts
const result = await showInFiles({ folder, name, was: { folder: folderIdentity, item: itemIdentity } });
```

- `folder` is the path from Home and `name` the entry's name, both as exact bytes, never made from a label.
  For an item directly in Home, `folder` is zero bytes. Any other `folder` with an empty part, `.` or `..`, and a
  `name` that is not one entry's name (empty, `.`, `..`, with a `/` or a zero byte), is a mistake in the code, and
  rejects.
- `was` is what [`identifyEntries`](../../packages/fs/README.md#identifyentriesdirectory-names) said of the folder
  and of the item when they were measured. Both are needed: a hard link to the same file in a folder
  that was replaced passes a check of the item alone (T1040). An item measured without them cannot be
  asked for. **Who measures takes both identities before and after it reads the size**, and keeps the item only
  if each stayed the same (T1398: a replacement of the same size passed a check that took identities after).
  With either identity missing, the action is not offered.
- Only for a press by the person. Only apps outside a sandbox may ask, as with `openFile`.
- One request at a time. Another one meanwhile is refused (`busy`) and changes nothing.

Files answers it in one place, as it does for dialogs (`serveFileRequests`):

```ts
serveShowRequests(async (request, turn) => {
  // Compare folder and item with request.was. Nothing of the window has changed yet.
  // Then one visit, turn.comeForward(id?), and wait for the frame that shows the row.
  return { kind: "shown" };
});
```

**The order is the point.** The window comes forward when Files calls `turn.comeForward()`, not when the
request arrives: `comeForward(id)` brings the window of that `id`, at once or as it opens, and `comeForward()`
the one used last, or else the next that opens. **A window comes forward for a request only with that request's own
token, while it lives**: with no press, or once the request has ended, `comeForward()` raises none, and it returns
`false` when nobody waits for the answer any more. (A window that Files newly maps follows the compositor's own
rule.) If Files is not running, it starts with no window, as it does for a dialog. A refusal
therefore leaves an open window as it was, and opens none
([D504](../../../decisions/D504-files-refused-folder-requests.md)).

## The four answers

| `kind` | When | What Files did | What Settings shows |
| --- | --- | --- | --- |
| `shown` | A frame with the item selected and in view was presented | The visit | Nothing |
| `refused` | It carries a `reason`, below | Nothing | "Files can’t show this item here.", but for `busy` |
| `changed` | The folder or the item is gone, or is another one now | Nothing | "This file is no longer at that location. Refresh Storage to see the latest files." |
| `unconfirmed`, `noProof` | The file system cannot prove an item, or the folder or Home could not be read | Nothing | "Files didn’t confirm whether it showed this item." |
| `unconfirmed`, `noAnswer` | Files did not start or answer in time, quit, or no frame of that visit was presented (another visit came first) | Not known: it may still show it | The same. Settings never asks again by itself |

- **The `reason` of a refusal:** `notInHome` (the folder leads out of Home), `notAllowed` (the caller is in a
  sandbox), `busy` (another request is under way) or `notSupported` (this Files does not know the request).
- **Nobody should meet `busy`:** Settings disables the button while a request is under way, and a caller whose
  request ended with no answer from Files hears it for 5 s, unless another had the place since. If it comes all the
  same, the sentence about the item would be wrong: Settings says nothing, and the first request goes on.
- The words are proposed by the apps coordinator.
- No answer, error or log line holds a path, a name or an identity.
- `shown` does not promise that the person saw it. From an ordinary window Files may still open behind the
  caller, as with `openFile` today.
- **Time:** 10 s for Files' code to have the request and 5 s for its answer, counted by Files' own process. Then
  `turn.signal` is aborted, and a late `comeForward()` does nothing. The caller waits 20 s at most: it sends the request
  only while 15 s are left, so a Files that takes over 5 s to have its name is not asked (`noAnswer`). Its deadline
  goes with the request, and Files' times end at it too, never later.
- **A caller that leaves** ends its request. A person who closes or quits Files while one waits ends it too
  (`noAnswer`), and Files is not started again for it.
- **At most two calls of Files' handler** are unsettled at once; past that a request is answered `noAnswer`.
- **The press counts for 10 s** (the compositor's rule), and start and answer may take 15. Past 10 s Files opens
  behind the caller; `shown` is still true then.
- **A Files that is stopped** and runs again after the caller gave up does nothing: the caller has left the bus,
  and a caller that cannot be read is not heard.
- **Bounds:** `folder` 4095 bytes, `name` 255, each identity 256; a call of over 64 KiB is refused unread. A caller
  is held to 10 calls a second, past which it hears `busy`.
- An answer whose words the caller's side does not know is `unconfirmed`, `noAnswer`.
- **On the bus:** `com.rougeos.ShowItem1.Show` on `com.rougeos.Files`, in `ayayayaya{sv}` (folder, name, the two
  identities, platform data with the press's token), out `ss` (kind, reason). A caller in a sandbox is answered
  `AccessDenied` and one past its rate `...Error.Busy`, each with nothing of its call read; `showInFiles` says
  them as `refused`.

## Who proves what

| Who | Proves |
| --- | --- |
| The measurement (T803) | Which folder and item were measured: exact bytes and both identities, taken together |
| Settings | Nothing. It passes on what it was given |
| Kit | The caller is not in a sandbox. The folder is in Home, its links followed (`opensWithin`'s rule), before any code of Files is called |
| Files | Folder and item are the measured ones, compared just before the visit. The selection is on screen |

The match holds for that moment only: the file can be replaced just after. Nothing is opened or changed
on the strength of it. A new size is no `changed`: a file edited in place stays the same item.

**Files looks once** (T1042). It saves the identity it matched in the same write as the selection. A second look
after the visit could take a replacement of the same size for the item (seen with that look held back on purpose, not
in an ordinary run). Before it says `shown`, it checks that
the visit and the listing in that frame are still the ones it matched. If the person or another launch has gone
elsewhere meanwhile, the visit is over: it does not come forward any more, and the answer is `noAnswer`.

**To build:** in Files, the visit (tried in T1042), and in Settings, the button. The word that a frame is on screen
is `notifyOnNextCommit` (`@rouge-kit/react`), asked for before the change that shows the row.

## Asked of T803

1. Can a reading give, for each large file, the folder from Home and the name as exact bytes?
2. Can it give both identities, made by the same code as `identifyEntries`? They hold the volume's UUID and
   the file system's handle, not the mount or the reader. So another process should get the same bytes from the
   same subvolume. That is read, not tried from a system service. **A reading made from a snapshot gives other
   identities**, and every item would then answer `changed`.
3. If it can give only a reference: who resolves it, and for how long does it hold? `was` would then be that
   reference, and the four answers stay.

## The tests

Each on generated files, with Files not running and with a window open that has a filter, a selection and a history:

1. The item is selected and in view, also when a filter hid it, when its folder is open already and when it is
   directly in Home.
2. Two items with the same label, one of them not text: the right one each time.
3. The item is missing; replaced under the same name and size; a hard link to it in a replaced folder:
   `changed`. Edited in place: `shown`.
   Replaced between the match and the frame: never `shown` for the replacement, and its identity is not saved.
4. For each refusal and each `changed`: the window's row in the database, selection, filter, history and place among the
   windows are as before. With Files not running, no window opened.
5. A folder that is a link out of Home, a caller in a sandbox, and a second request meanwhile: `refused`, each with its
   reason, and the first request still gets its own answer.
6. A file system without identities: `noProof`. Files stopped before its answer, and a handler that never answers:
   `noAnswer` in time, and a late `comeForward()` moves nothing. Another choice after the visit and before its
   frame: `noAnswer`, and the window does not come forward for the old visit.
7. No path, name or identity in any answer, error or log line, for every case above.
8. `openFile` on a folder: its own tests pass unchanged.

**Not in this page:** a sandboxed caller (the owner's to decide), a request without `was`, several items at
once.

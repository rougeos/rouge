# A password field whose text the app never has

**State: settled with the base and the apps, D248. The field, its handle and the sending are built (section 8, 1
and 2), with the calls to change one's own password and to remove one's own account** (T1825, 2026-12-26).

- **An app places a field and names a call.** It learns whether something was typed, whether two fields hold the same,
  and what the service answered. Never the text, nor its length.
- **The text stays in the framework's native part,** which writes it into the call, sends it, and wipes it.
- **It guards against our own mistakes,** such as a password in a log, not against a program that means harm (section 5).

## 1. What an app writes

```tsx
const current = usePassword();
const next = usePassword();
const again = usePassword({ repeats: next });
const canChange = !isPending && !current.isEmpty && !next.isEmpty && again.isSame;
const change = async () => {
  if (!canChange) return; // Return in a field comes here too.
  setIsPending(true);
  setEnd(await accountsService.setPassword({ revision, password: current, newPassword: next }));
  setIsPending(false);
};

<PasswordInput label={t`Current Password`} password={current} isDisabled={isPending} />
<PasswordInput label={t`New Password`} password={next} isDisabled={isPending} />
<PasswordInput label={t`Repeat New Password`} password={again} isDisabled={isPending} onSubmit={change} />
<Button isDisabled={!canChange} onPress={change}><Tr>Change Password</Tr></Button>
```

- **Call in the turn of the press, and keep the fields off while the call runs.** What goes out is what the fields
  hold as the call is made. An app that first waits for something sends what they hold by then.
- **Not built yet:** adding a person (one's own password and the first one), and an administrator's yes to a change.

| The app learns | It never learns |
| --- | --- |
| `isEmpty`; `isSame`, of a field that repeats another | The text, its length, where the caret is |
| That Return or Escape was pressed in the field | Any other key pressed there: a field that asks for them is not given them |
| The call's end: `done`, `refused` and why, `notKnown` | What was sent |

- **When the text goes:** the call is done (from the fields it took, not from a page opened since); `clear()`; the
  field leaves; five minutes without a key in it. Then the button is off, with no message. After a refusal it stays.
- **Fields that belong together are emptied together:** when one has run out (`onExpire`), on Cancel, for another
  account (a text kept after a refusal never says yes for it), when the rights are lost.
- **After a refusal the keyboard goes to the field it names** (`current.focus()`). Return obeys the button's checks.
- **A handle holds nothing.** Logged, saved or sent elsewhere it is two booleans.
- **One field for one handle, and for good.** Another password, or an ordinary field in its place, has its own `key`.
  Of two fields with one handle the older is emptied, and no call goes out. One that repeats is itself not repeated.
  A call in the very turn that takes a repetition off the page may end as `noPassword`. The next one goes.
- **`TextInput` with `isSecure` stays,** for an app that needs the text itself: a mail server's password.

## 2. Where the text is, from the key to the service

| Where | Copies | Avoided or wiped (read in the code at our pins; "measured": the trial below) |
| --- | --- | --- |
| The kernel, our compositor | Each key as a number | Neither. Only root reads them ([the lock's page](../../../desktop/compositor/docs/proposals/lock-and-sign-in.md), 5) |
| The app's connection to the display, the keyboard library | The same, and one letter at a time on the stack | Not wiped, and never the word in one piece |
| The input method | None: it is off in a secure field | Avoided (measured). **So a password cannot be typed with one.** Accents, dead keys and Compose go on working on Linux: the keyboard library puts them together before (read, not tried) |
| The renderer's key events | One letter each | Wiped as each is dropped |
| The renderer's field | The text, and one more for each frame drawn | Wiped at each edit, each frame and the end (measured); no step to undo |
| Layout, drawing, the screen reader | None: a dot for each letter, and the field's name | Avoided, but the dots tell the length |
| `inspect`, and a debug picture | None. The tree has the field's name, and `empty` or `filled`. The picture has the dots | Avoided. The picture tells the length, as the screen does |
| **Our own part: the core's state, the event at each key, JavaScript** | **Today: the whole text again at every key** | **Avoided: the field tells "something" or "nothing"** (measured) |
| The message | The text in base64, in one block on the stack of the thread that draws | Wiped, whether it went out or not (a test in `password_calls.rs`, on Linux) |
| The socket | The message, until the service reads it | Freed by the kernel, not wiped. Only root reads it |
| A paste | The clipboard's text, on its way in; no other form of it is read | Our copy is wiped (measured on Wayland; not on X11 or macOS). **The clipboard keeps its own** |

**Measured** in a hosted job (gh-52026969656, Linux on arm64): a rough patch, a word of 12 letters, four runs each.
Counted: the word, or its first six letters or more, also in base64, in the app's writable memory (680 MB, all but 1.4).

- **Today's secure field:** 19 copies while open, 16 once closed, 6 after 20 seconds and 136 other letters, two whole.
- **Kept in the native part:** 2 while open, 2 after the call was sent, **0 once closed**, 0 later. The call was exact.

**What we cannot say:** that nothing is left. Single letters stay on stacks and in libraries. The renderer's field is
ordinary memory: it is wiped, but not locked, so once swap on the disk is on (D165) it may be written there before that.

## 3. How the text gets into the call

1. The app calls a method of `accountsService` with the handles and its other parameters.
2. The native part looks the method up in **a fixed list
   ([`password_calls.rs`](../../crates/core/src/password_calls.rs)): the socket, the method, which parameters are
   passwords, and which are new.** No app adds to it. Not on it, a password missing or given as a text: it rejects.
3. **It asks its own fields what there is to send,** never the handle. An empty field, or one that has left, is
   `noPassword`, as is any field there beside those that the handles have. All that repeat it have to hold the same
   then, and a new password needs one that does: else `notSame`, whether or not the app looked. On Linux a letter typed
   after Return waits until the call is out ([threads.md](../threads.md)). On macOS it may be in it, or end it as `notSame`.
4. On the thread that draws, in one go: it writes the message into the block, connects to the list's socket, sends
   it in one piece and wipes the block. **It goes out once or not at all:** a service with a full queue is `busy`.
5. In JavaScript [`serviceCall.ts`](../../packages/system/src/serviceCall.ts) reads the answer. Without an error it is
   `done`, even with `null` parameters; with one whose name says that nothing was done, `refused`; else `notKnown`.

- **A call takes as long as the service needs,** minutes for a removal, with no limit of ours. If the page or its window
  goes meanwhile, the text is wiped with its field, the call goes on, and its end is still told.
- **The app stops waiting (`signal`), or ends:** the connection closes. The accounts' file says what became of it.

| | An app of ours | An app of another maker |
| --- | --- | --- |
| Another socket or service, or the text in another parameter, such as the display name | Refused | The same |
| What it gets from the list | Its calls | **Nothing: the sockets are the system's, and a sandbox does not have them** |
| Reading what is typed all the same | It would have to mean to | **It can.** It draws a field of its own, and nobody sees the difference. So somebody else's password is typed only into the desktop's own question |

### The shapes weighed

| | Kept in JavaScript by the framework | **Kept in the native part (recommended)** | A process of its own, as for the desktop's question for an administrator (T933) |
| --- | --- | --- | --- |
| Left in memory afterwards | The text of every key, until that memory is used again | Nothing of six letters or more, in the trial | Nothing in the app |
| A dump of the app while typing | Has it | Has it, unless dumps are off then (section 7) | Has nothing |
| Cost | One file of TypeScript | More Rust, and a test that searches the memory | Another program's surface in a window. Not on macOS |

## 4. The new recovery key

**The native part reads the answer and keeps the key; the app has a `RecoveryKey` with a number in it** (T1984,
2026-12-28). `<RecoveryKeyText of={key}>` draws it, from the native part's own store.

This section first recommended the other way, the key through JavaScript closed in an object: it comes once, not
at every key, and it has to be drawn and read aloud. That was changed because the accounts service's own design
has the key drawn by the system's part of the window and never in an app's state, and a text in JavaScript can
neither be wiped nor counted: it stays in the program's memory until that memory is used again.

- **Of the calls that make a key** (`NewRecoveryKey`, `Add`, `Protect`) the native part reads the answer to its
  end, puts a number in the key's place and gives the app that. An answer that it cannot read so is not handed on.
  The app gets the connection only with such a number: else the native part closes it, with what may lie in it.
- **`Confirm` only once a frame with the key was drawn,** with all of it inside what clips it. **No Copy button,** as in the setup (T1817). **The
  connection stays open until `Confirm`,** or until the page is left.
- **The offer is its key:** a key that is wiped closes the connection.
- **Wiped** by the offer's end (`Confirm`, leaving, a lapse, the signal), by the part that draws it leaving the
  tree and by the app's code being loaded anew.
- **What it cannot do:** a screen reader is told the key, letter by letter, over the accessibility bus, where
  another program of the session can listen; a picture of the screen has it; the renderer's layout may leave
  copies in memory that nothing wipes.
- **macOS and tests:** the stand-in for the service sends the key to the app, as there is no service.

## 5. What the field does not protect from

- **The person's other programs outside a sandbox.** They can do what the person can: show the same window, or start
  Settings in their own way. Our rule that nothing runs there but the system's programs (D413) is not enforced yet.
- **Eyes, a camera, a keyboard that records,** and the clipboard after a paste. A recording shows the length.
- **A window that looks the same, root, and our own code in the framework.** The promise is about apps.
- **Keys typed when the field does not have the keyboard,** or still held down as a click takes it away.
- **A paste asked for just before `clear()`,** which can arrive after it: its dots show, and nothing is sent.

## 6. macOS, and other Linux desktops

- **The field, the handle and the wiping are the same.** There is no service of ours: `noService`, as for a full queue on macOS.
- **macOS:** while the field has the keyboard, the system keeps the keys from other programs (read in the renderer).
  An accent by a key of its own works there. One by a dead key does not, as in the system's own password fields, and
  leaves a letter too many. A program started in the moment a connection is made has it too: marking it takes a second step.
- **Another Linux desktop:** swap may be on the disk, programs may read each other's memory; on X11 all see every key.

## 7. Settled with the base and the apps

1. **The message** is plain UTF-8, never escaped: at most 4,096 bytes, on purpose fewer than the service's 8,192.
2. **The field stops at 1,024 typed bytes.** The service says what is too long: today a new password has 1 to 256.
   Each field runs out after **five minutes,** and **no button shows the password** at first; a
   "Show Password" switch came with the Wi-Fi question (`isRevealed`, T1897): the letters are drawn and all else
   holds. A shared or captured screen shows them, and the text shaping library's working memory is not promised to
   be wiped (in the check's run no copy of the letters was left once the field had closed).
3. **A crash while something is typed:** the soft core limit is zero while a field holds a text. On our image
   systemd-coredump then gets the dump and stores nothing ([sealing](../../../os/docs/sealing.md), 5.5). Not tried in an
   app, and not certain elsewhere.
4. **A Wi-Fi network's password** is two more lines of the list (T1897). **The setup keeps its way** (T1817).

## 8. The order, each piece landing alone (both outside readers for 1 and 2)

1. The field, the handle, the wiping and the guard of the keys, with the memory search as a check.
2. The list and the sending, held to the service's own interface file and its examples. Only the checks have a stand-in.
3. As T1813's stages come: Settings' password page, adding a person, the administrator's switch, the recovery key.

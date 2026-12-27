# A password field whose text the app never has

**State: settled with the base and the apps, D248. The field, its handle and the sending are built (section 8, 1
and 2), with the calls to change one's own password and to remove one's own account** (T1825, 2026-12-27).

- **An app places a field and names a call.** It learns whether something was typed, whether two fields hold the same,
  and what the service answered. Never the text, nor its length.
- **The text stays in the framework's native part,** which writes it into the call, sends it, and wipes it.
- **It guards against our own mistakes:** a password in a log, a draft or an error report. It is no wall against a
  program that means harm (section 5).

## 1. What an app writes

```tsx
const current = usePassword();
const next = usePassword();
const again = usePassword({ repeats: next });
const canChange = !isPending && !current.isEmpty && !next.isEmpty && again.isSame;
const change = async () => {
  if (!canChange) return; // Return in a field comes here too.
  setEnd(await accountsService.setPassword({ revision, password: current, newPassword: next }));
};

<PasswordInput label={t`Current Password`} password={current} />
<PasswordInput label={t`New Password`} password={next} />
<PasswordInput label={t`Repeat New Password`} password={again} onSubmit={change} />
<Button isDisabled={!canChange} onPress={change}><Tr>Change Password</Tr></Button>

// Add a person: the administrator's own password, and the new account's first one, which has its repeating field too.
await accountsService.add({ password: own, name, displayName, firstPassword: first, isAdministrator });
// An administrator's yes to a change: one field.
await accountsService.setAdministrator({ password: own, account, revision, isAdministrator: true });
```

| The app learns | It never learns |
| --- | --- |
| `isEmpty`; `isSame`, of a field that repeats another | The text, its length, where the caret is |
| That Return or Escape was pressed in the field | Any other key pressed there: a field that asks for them is not given them |
| The call's end: `done`, `refused` and why, `notKnown` | What was sent |

- **When the text goes:** the call is done; `clear()`; the field leaves the window; five minutes without a key in it.
  Then the person sees an empty field and the button off, and no message. After a refusal the text stays.
- **Fields that belong together are emptied together:** when one of them has run out (`onExpire`), on Cancel, for
  another account, when the rights are lost. So a text kept after a refusal never says yes for another account.
- **After a refusal the keyboard goes to the field it names** (`current.focus()`). Return obeys the button's checks.
- **A handle holds nothing.** Logged, saved or sent elsewhere it is two booleans.
- **One field for one handle, and for good.** A field keeps the first one it is given: another password, or an
  ordinary field in its place, is another element, with a `key` of its own.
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
| The message | The text in base64, in one block on the stack of the thread that draws | Wiped once sent (measured), and whenever nothing was sent (read) |
| The socket | The message, until the service reads it | Freed by the kernel, not wiped. Only root reads it |
| A paste | The clipboard's text, on its way in; no other form of it is read | Our copy is wiped (measured on Wayland; not on X11 or macOS). **The clipboard keeps its own** |

**Measured** in a hosted job (gh-52026969656, Linux on arm64): a rough patch, a word of 12 letters, four runs each.
Counted: the word, or its first six letters or more, also in base64, in the app's writable memory (680 MB, all but 1.4).

- **Today's secure field:** 19 copies while open, 16 once closed, 6 after 20 seconds and 136 other letters, two whole.
- **Kept in the native part:** 2 while open, 2 after the call was sent, **0 once closed**, 0 later. The call was exact.
- **A field that asked for every key got all 12 letters:** the patch had no guard against it, and the build needs one.

**What we cannot say:** that nothing is left. Single letters stay on stacks and in libraries. The renderer's field is
ordinary memory: it is wiped, but not locked, so once swap on the disk is on (D165) it may be written there before that.

## 3. How the text gets into the call

1. The app calls a method of `accountsService` with the handles and its other parameters.
2. The native part looks the method up in **a fixed list
   ([`password_calls.rs`](../../crates/core/src/password_calls.rs)): the socket, the method, and which parameters are
   passwords.** Not on the list, a password missing, or given as a text: nothing is sent, and the call rejects.
3. **It asks its own fields what there is to send,** never the handle. An empty field, or one that has left:
   `noPassword`. One that does not hold the same as the field that repeats it: `notSame`, also when the app did not look, or
   looked and then waited for something else. (A letter typed after Return, with a call that Return makes at once, is
   not in it: keys wait for the app's answer, [threads.md](../threads.md).)
4. On the thread that draws, in one go: it writes the message into the block, connects to the list's socket, sends
   it in one piece and wipes the block. It waits for nothing; a full queue is tried again for a second.
5. The connection goes to JavaScript, where [`serviceCall.ts`](../../packages/system/src/serviceCall.ts) reads the
   answer as it does of any call. So there is no second client.

**The block is not locked in memory,** as was planned: it lives for one function, and the field beside it is
ordinary memory too (section 2).

**A call takes as long as the service needs,** minutes for a removal, with no limit of ours. Meanwhile:

| | The text | The connection |
| --- | --- | --- |
| The page or its window goes, the app stays | Wiped with its field | Stays: the call belongs to whoever made it, and its end is still told |
| The app aborts `signal` | Stays in the field | Closed; the end is `notKnown`, for the service may go on |
| The app ends | Wiped with its window | Closed by the system. What became of the change is in the accounts' file |

**The list is in this repository's Rust, and nothing else adds to it:** no app, no `package.json`, no variable.

| | An app of ours | An app of another maker |
| --- | --- | --- |
| Another socket, or a service of its own | Refused. It matters: a wrong address is a mistake like any other | The same |
| The text in another parameter, such as the display name | Refused | The same |
| What it gets from the list | Its calls | **Nothing: the sockets are the system's, and a sandbox does not have them** |
| Reading what is typed all the same | It would have to mean to | **It can.** It draws a field of its own, and nobody sees the difference. So somebody else's password is typed only into the desktop's own question |

### The shapes weighed

| | Kept in JavaScript by the framework | **Kept in the native part (recommended)** | A process of its own, as for the desktop's question for an administrator (T933) |
| --- | --- | --- | --- |
| The app's code never has it | Yes | Yes | Yes |
| Left in memory afterwards | The text of every key, until that memory is used again | Nothing of six letters or more, in the trial | Nothing in the app |
| A dump of the app while typing | Has it | Has it, unless dumps are off then (section 7) | Has nothing |
| Cost | One file of TypeScript | More Rust, and a test that searches the memory | Another program's surface in a window: focus, screen reader, look. Not on macOS |

## 4. The new recovery key

**Recommended: it goes through JavaScript, closed in an object.** `newRecoveryKey` answers with a `RecoveryKey` that
prints and saves as nothing, and only `<RecoveryKeyText of={key}>` opens it.

- **Why not as strictly as a password:** it comes once, not at every key, and it has to be drawn and read aloud. It
  stands on the screen for minutes, then on paper. The object stops the same mistakes.
- **What it costs:** the key stays in Settings' memory after its page has closed, until that memory is used again.
  Keeping it native takes a second reader of answers, in Rust. That can come later, and no app would change.
- **No Copy button,** as in the setup (T1817): the clipboard keeps what it is given.
- **The connection stays open until `Confirm`,** which belongs to that one attempt. Leaving the page lets it go.

## 5. What the field does not protect from

- **The person's other programs outside a sandbox.** They can do what the person can: show the same window, or start
  Settings in their own way. Our rule that nothing runs there but the system's programs (D413) is not enforced yet.
- **Eyes, a camera, a keyboard that records,** and the clipboard when the password was pasted. A recording of the
  screen shows how many letters there are.
- **A window that looks the same, root, and our own code in the framework.** The promise is about apps.
- **Keys typed when the field does not have the keyboard,** for example after Return. They go to the window, as always.
  So does a letter still held down while a click gives the keyboard to something else: it goes on repeating there.
- **A paste asked for just before `clear()`,** which can arrive after it. The person sees its dots, and still has to
  press the button.

## 6. macOS, and other Linux desktops

- **The same:** the field, the handle, the wiping. Step 4 of section 3 was tried on macOS, in plain Node.
- **There is no service of ours,** so a call ends as `refused`, `noService`.
- **macOS:** while the field has the keyboard, the system keeps the keys from other programs (read in the renderer).
  Accents are not tried there, and in doubt: the system's text input is off in a secure field.
- **Another Linux desktop:** swap may be on the disk, programs may read each other's memory, and on X11 every program
  sees every key.

## 7. Settled with the base and the apps

1. **The message** is plain UTF-8, never escaped: at most 3,928 bytes of our 4,096. The service reads 8,192.
2. **The field stops at 1,024 typed bytes.** The service says what is too long: today a new password has 1 to 256.
3. **A crash while something is typed:** the framework sets the program's soft core limit to zero while a field holds a
   text, and back after. On our image the kernel hands the dump over all the same, and systemd-coredump stores nothing
   when the limit is below a page ([sealing](../../../os/docs/sealing.md), 5.5). Not tried in an app, and not certain
   elsewhere.
4. **`field` in a refusal** is the parameter's name in our call, such as `newPassword`.
5. **A Wi-Fi network's password** is one more line of the list, later: a Varlink call too (T898).
6. **Five minutes,** for each field. **No button shows the password** at first. **The setup keeps its way** (T1817).

## 8. The order, each piece landing alone

1. The field, the handle, the wiping and the guard of the keys, with the memory search as a check. `inspect` says empty
   or not. Both outside readers.
2. The list and the sending, with a stand-in service that only a build for checks can name. Its tests read the
   service's interface file, so that a new parameter with a password is not missed, and its examples. Both outside
   readers.
3. Settings' password page, then adding a person and the administrator's switch, as T1813's stages come.
4. The recovery key's object, with T1813's fourth stage.

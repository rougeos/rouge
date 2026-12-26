# A password field whose text the app never has

**State: a proposal, nothing built** (T1825, 2026-12-26). The base (T1813) and the apps read it before any code.

- **An app places a field and names a call.** It learns whether something was typed, whether two fields hold the same,
  and what the service answered. Never the text, nor its length.
- **The text stays in the framework's native part,** which writes it into the call, sends it, and wipes it.
- **It guards against our own mistakes:** a password in a log, a draft or an error report. It is no wall against a
  program that means harm (section 5).

## 1. What an app writes

```tsx
// In the page's controller.
const current = usePassword();
const next = usePassword();
const again = usePassword({ repeats: next });
const canChange = !current.isEmpty && !next.isEmpty && again.isSame;
const change = async () => {
  setState(await accountsService.setPassword({ revision, password: current, newPassword: next }));
};

// In the page.
<PasswordInput label={t`Current Password`} password={current} />
<PasswordInput label={t`New Password`} password={next} />
<PasswordInput label={t`Repeat New Password`} password={again} onSubmit={change} />
<Button isDisabled={!canChange} onPress={change}><Tr>Change Password</Tr></Button>

// Add a person: the administrator's own password, and the first one of the new account.
await accountsService.add({ password: own, name, displayName, firstPassword: first, isAdministrator });
// An administrator's yes to a change: one field.
await accountsService.setAdministrator({ password: own, account, revision, isAdministrator: true });
```

| The app learns | It never learns |
| --- | --- |
| `isEmpty`; `isSame`, of a field that repeats another | The text, its length, where the caret is |
| That Return or Escape was pressed in the field | Any other key pressed there: a field that asks for them is not given them |
| The call's end, as of any call: done, refused and why, not sent, not known | What was sent |

- **When the text goes:** the call is done; `clear()`; the field leaves the window; five minutes without a key in it.
  After a refusal it stays, so that the person corrects one field and not three.
- **"Too short" is the service's to say:** 1 to 256 bytes today ([spec 26](../../../specs/26-account-service.md), 6).
- **A handle holds nothing.** Logged, saved or sent elsewhere it is two booleans.
- **`TextInput` with `isSecure` stays,** for an app that needs the text itself: a mail server's password.

## 2. Where the text is, from the key to the service

| Where | Copies | Avoided or wiped (read in the code at our pins; "measured": the trial below) |
| --- | --- | --- |
| The kernel, our compositor | Each key as a number | Neither. Only root reads them ([the lock's page](../../../desktop/compositor/docs/proposals/lock-and-sign-in.md), 5) |
| The app's connection to the display, the keyboard library | The same, and one letter at a time on the stack | Not wiped, and never the word in one piece |
| The input method | None: it is off in a secure field | Avoided (measured). **So a password cannot be typed with one** |
| The renderer's key events | One letter each | Wiped as each is dropped |
| The renderer's field | The text, and one more for each frame drawn | Wiped at each edit, each frame and the end (measured); no step to undo |
| Layout, drawing, the screen reader | None: dots, and the field's name | Avoided |
| **Our own part: the core's state, the event at each key, JavaScript** | **Today: the whole text again at every key** | **Avoided: the field tells "something" or "nothing"** (measured) |
| The message | The text in base64, in one block locked in memory | Wiped once sent (measured), and when sending fails (not tried) |
| The socket | The message, until the service reads it | Freed by the kernel, not wiped. Only root reads it |
| A paste | The clipboard's text, on its way in | Our copy is wiped. **The clipboard keeps its own** |

**Measured** in a hosted job (gh-52026969656, Linux on arm64): a rough patch, a word of 12 letters, four runs each.
Counted: the word, or its first six letters or more, also in base64, in the app's writable memory (680 MB, all but 1.4).

- **Today's secure field:** 19 copies while open, 16 once closed, 6 after 20 seconds and 136 other letters, two whole.
- **Kept in the native part:** 2 while open, 2 after the call was sent, **0 once closed**, 0 later. The call was exact.
- **A field that asked for every key got all 12 letters:** the patch had no guard against it, and the build needs one.

**What we cannot say:** that nothing is left. Single letters stay on stacks and in libraries. The renderer's field is
ordinary memory: it is wiped, but not locked, so once swap on the disk is on (D165) it may be written there before that.

## 3. How the text gets into the call

1. The app calls a method of `accountsService` with the handles and its other parameters.
2. The native part looks the method up in **a fixed list: the socket, the method, and which parameters are passwords.**
   Not on the list, a password missing, or given as a text: nothing is sent.
3. It connects to the list's socket, writes the whole message into the block, sends it in one piece and wipes the block.
4. The connection goes to JavaScript, where [`serviceCall.ts`](../../packages/system/src/serviceCall.ts) reads the
   answer as it does today. So the four ends of a call (D237) stay as they are, and there is no second client.

**The list is in this repository's Rust, and nothing else adds to it:** no app, no `package.json`, no variable. A test
compares it with the service's interface file.

| | An app of ours | An app of another maker |
| --- | --- | --- |
| Another socket, or a service of its own | Refused. It matters: a wrong address is a mistake like any other | The same |
| The text in another parameter, such as the display name | Refused | The same |
| What it gets from the list | Its calls | **Nothing: the sockets are the system's, and a sandbox does not have them** |
| Reading what is typed all the same | It would have to mean to | **It can.** It draws a field of its own, and nobody sees the difference. So somebody else's password is typed only into the desktop's own question |

### The shapes weighed

| | Kept in JavaScript by the framework | **Kept in the native part (recommended)** | A process of its own that owns the field |
| --- | --- | --- | --- |
| The app's code never has it | Yes | Yes | Yes |
| Left in memory afterwards | The text of every key, until that memory is used again | Nothing of six letters or more, in the trial | Nothing in the app |
| A dump of the app while typing | Has it | Has it, unless dumps are off then (question 2) | Has nothing |
| Cost | One file of TypeScript | More Rust, and a test that searches the memory | Another program's surface in a window: focus, screen reader, look. Not on macOS |

The third is right for the desktop's question for an administrator (T933), typed into the compositor's own block.

## 4. The new recovery key

**Recommended: it goes through JavaScript, closed in an object.** `newRecoveryKey` answers with a `RecoveryKey` that
prints and saves as nothing, and only `<RecoveryKeyText of={key}>` opens it.

- **Why not as strictly as a password:** it comes once, not at every key, and it has to be drawn and read aloud. It
  stands on the screen for minutes, then on paper. The object stops the same mistakes.
- **What it costs:** the key stays in Settings' memory after its page has closed, until that memory is used again.
  Keeping it native takes a second reader of answers, in Rust. That can come later, and no app would change.
- **No Copy button,** as in the setup (T1817): the clipboard keeps what it is given.
- The connection stays open until `Confirm`, so this call needs more than `callService`: a piece of its own.

## 5. What the field does not protect from

- **The person's other programs outside a sandbox.** They can do what the person can: show the same window, or start
  Settings in their own way. Our rule that nothing runs there but the system's programs (D413) is not enforced yet.
- **A window that looks the same.** Nothing on the screen proves that a field is ours.
- **Eyes, a camera, a keyboard that records,** and the clipboard when the password was pasted. A recording of the
  screen shows how many letters there are.
- **Root, and our own code in the framework.** The promise is about apps.
- **Keys typed when the field does not have the keyboard,** for example after Return. They go to the window, as always.

## 6. macOS, and other Linux desktops

- **The same:** the field, the handle, what the app learns, the wiping. The handing over of the connection
  (section 3, step 4) was tried on macOS too, in plain Node.
- **There is no service of ours,** so a call ends as `notSent`, `noService`.
- **macOS:** while the field has the keyboard, the system keeps the keys from other programs (read in the renderer).
- **Another Linux desktop:** swap may be on the disk, programs may read each other's memory, and on X11 every program
  sees every key.

## 7. Questions: 1 to 4 for the base, 5 to 7 for the apps

1. The longest message on `accounts-ask`? Proposed: 4,096 bytes, the framework's limit today. Two passwords of 1,024
   bytes take 2,736 of it in base64.
2. A crash while something is typed? Proposed: the framework turns the program's core dumps off (its soft limit, to
   zero) while a password field holds a text, and on again after. Settings' other crashes can still be reported.
3. `Refused` with `value`: does `field` carry the call's own names, such as `new_password`? Proposed: yes.
4. A Wi-Fi network's password: is there to be a Varlink call for it (T898)? Then it is one more line of the list.
5. Five minutes without a key, then the field is empty? Proposed: yes; the lock takes one.
6. A button that shows the password? Proposed: none at first. It would draw letters, one more place to wipe.
7. Does the setup keep its own way (T1817)? Proposed: yes. Its lines are not Varlink, and it ends right after.

## 8. The order, each piece landing alone

1. The field, the handle and the wiping, with the memory search as a check. Both outside readers.
2. The list and the sending, with a stand-in service that only a build for checks can name. Both outside readers.
3. Settings' password page, then adding a person and the administrator's switch, as T1813's stages come.
4. The recovery key's object, with T1813's fourth stage.

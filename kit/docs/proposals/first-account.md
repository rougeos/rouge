# The first account of a new computer, in one operation

**State: agreed and built, not tried on the image yet** (T1817, 2026-12-27). What OS and Apps answered is at the end.
The code is `packages/system/src/firstAccountOperation.ts`.

For the setup program of a new computer ([D528](../../../decisions/D528-first-setup-handoff.md), T497, T1757). The
account service's side is in [spec 26](../../../specs/26-account-service.md), section 6.9, and what the program is
given in [os/docs/setup.md](../../../os/docs/setup.md).

## In short

- **One operation, one connection:** make the account, show its recovery key, take the person's word, sign them in.
  `callService` does not fit: it asks once and closes.
- **The state says what can be done.** Each state holds its own moves, so a page cannot call one that is not possible.
- **There is no account before `confirm`,** and nothing is cut after it.
- **One press ends it.** On `done` the sign-in follows at once, with no page in between.
- **JavaScript holds the two secrets** until the operation is over, in a program that the system then ends. No
  string is wiped before that, and this page does not say otherwise.

## The interface

```ts
// @rouge-kit/system/first-account
export interface FirstAccountAnswers {
  readonly user: string;
  readonly name: string;
  /** As `LANG` has it: `fr_CH.UTF-8`. */
  readonly language: string;
  /** As the system names them: `ch` and `fr`. `variant` may be empty. */
  readonly layout: string;
  readonly variant: string;
}

export type FirstAccount =
  /** The computer is asked whether it is new. */
  | { readonly kind: "asking" }
  /** It is. `before`: how the last try ended, if there was one. */
  | {
      readonly kind: "ready";
      readonly before?: NotMade;
      readonly create: (answers: FirstAccountAnswers, password: string) => void;
    }
  /** The folder is being made: some seconds. */
  | { readonly kind: "making"; readonly leave: () => void }
  /** The key is there to be shown, for 30 minutes at most. There is no account yet. */
  | { readonly kind: "key"; readonly recoveryKey: string; readonly confirm: () => void; readonly leave: () => void }
  /** The person's word is given, and the account is being made. `isSlow`: it has taken a minute. */
  | { readonly kind: "confirming"; readonly isSlow: boolean }
  | { readonly kind: "signingIn"; readonly step: "checking" | "starting" | "showing"; readonly isSlow: boolean }
  /** The rest is the system's, which ends this program. Keep what is on the screen. */
  | { readonly kind: "over" }
  /** The computer did not say whether it is new. `isKeyConfirmed`: an account may be there, with the key just shown. */
  | { readonly kind: "notKnown"; readonly isKeyConfirmed: boolean; readonly askAgain: () => void };

export type NotMade =
  /** Nothing was made, and no key was shown. */
  | { readonly kind: "refused"; readonly reason: FirstAccountRefusal }
  /** A key was shown, also before a start again, and it opens nothing. */
  | { readonly kind: "undone" };

export type FirstAccountRefusal =
  | "user" | "name" | "password" | "space" | "memory" | "busy" | "request" | "error" | "noAnswer";

/** The one operation of this program. */
export function useFirstAccount(): FirstAccount;
```

| State | Its moves | What comes next |
| --- | --- | --- |
| `asking` | none | `ready`, `over`, `notKnown` |
| `ready` | `create` | `making` |
| `making` | `leave` | `key`; `ready`, after a refusal with `refused`; `over` |
| `key` | `confirm`, `leave` | `confirming`; `ready` with `undone` |
| `confirming` | none | `signingIn`; `ready` with `undone`; `over`; `notKnown` |
| `signingIn` | none | `over` |
| `notKnown` | `askAgain` | `asking`, or `confirming` after a confirmed key |
| `over` | none | the program ends. `ready`, only if the computer then says that it is new |

- **The operation belongs to the program, not to a page.** A page that goes away ends nothing. Only `leave` does.
- **Going back.** A creation is held open only while its key is on the screen. Back from that page is `leave`: the
  connection closes, the service undoes the creation, and the key is void. So Back there asks first, and Cancel stays
  on the key. The question belongs to the key's page: when the 30 minutes end, both go together. The answers of a
  creation are fixed at `create`; to change one, the person leaves and gets another key.
- **After `confirm` there is no way back and no time limit.** To cut the connection then would itself be what makes
  the end uncertain. After 60 s in `confirming`, or in `signingIn`, `isSlow` is true, so that the page can say that it
  takes longer than usual. Nothing is cut, sent again or concluded for that.
- **A move counts once.** The state changes before `create`, `confirm` or `leave` returns, and the moves of a state
  that has passed do nothing. A second press sends nothing.
- **A late answer changes nothing.** Each `create` has a connection of its own. Once it is left, nothing that comes on
  it is read.
- **Nothing that changes something is sent twice.** Only `state` is asked again by itself, since it is a read: a
  second after each try with no answer, for 30 s. After that the person asks. In `over`, where no person can, it goes
  on until there is an answer. A try waits 10 s for its answer; the service itself gives up after 5 s.
- **What came before a request is no answer to it.** If anything unread is there when the next request is due, that
  request is not sent. Before `confirm` the creation ends, and before `signin` the program asks `state`.

### A page of the setup

In one block for reading; in the app each component has its file.

```tsx
export const useAccountSetup = controller(function useAccountSetup(): FirstAccount {
  return useFirstAccount();
});

export const AccountStep: FC<AccountStepProps> = props => {
  const { answers, onBack } = props;
  const account = useAccountSetup();

  // An undone creation gets a new password page, with empty fields, also when its key was never drawn.
  const [undone, setUndone] = useState<NotMade>();
  const [page, setPage] = useState(0);
  const before = account.kind === "ready" ? account.before : undefined;
  if (before?.kind === "undone" && before !== undone) {
    setUndone(before);
    setPage(page + 1);
  }

  switch (account.kind) {
    case "asking":
      return <Waiting />;
    // One page for both, so that its fields keep what was typed when the name is refused. They are closed
    // while the folder is made: what they show is what was sent.
    case "ready":
    case "making":
      return <PasswordPage key={page} account={account} answers={answers} onBack={onBack} />;
    case "key":
      return <KeyPage recoveryKey={account.recoveryKey} onConfirm={account.confirm} onBack={account.leave} />;
    case "confirming":
    case "signingIn":
      return <SigningIn isSlow={account.isSlow} />;
    case "over":
      return <SigningIn isSlow={false} />;
    case "notKnown":
      return <NotKnown isKeyConfirmed={account.isKeyConfirmed} onAskAgain={account.askAgain} />;
  }
};

export const PasswordPage: FC<PasswordPageProps> = props => {
  const { account, answers, onBack } = props;
  // In refs and not in state: what was typed is in no prop, no state and no draft, and goes with this page.
  const password = useRef("");
  const repeated = useRef("");
  const [isRepeated, setIsRepeated] = useState(false);
  const isMaking = account.kind === "making";
  const type = (field: RefObject<string>, text: string) => {
    field.current = text;
    setIsRepeated(password.current !== "" && password.current === repeated.current);
  };

  return (
    <Layout>
      {account.kind === "ready" && account.before ? <Before before={account.before} /> : undefined}
      <TextInput label={t`Password`} isSecure isDisabled={isMaking} onChange={text => type(password, text)} />
      <TextInput label={t`Repeat Password`} isSecure isDisabled={isMaking} onChange={text => type(repeated, text)} />
      <Button onPress={account.kind === "making" ? account.leave : onBack}>
        <Tr>Back</Tr>
      </Button>
      <Button isDisabled={isMaking || !isRepeated}
        onPress={() => account.kind === "ready" && account.create(answers, password.current)}>
        <Tr>Continue</Tr>
      </Button>
    </Layout>
  );
};
```

`KeyPage` shows the key and the box "I've saved this key", and its button calls `onConfirm`. That press makes the
account and signs the person in. `SigningIn` is one picture for all three states, with a line more when it is slow: a
failure of the sign-in is not told here, since the system shows the sign-in screen for it. Back in `making` ends that
creation and stays on this page, with what was typed.

## Every way it can end

"Asks" is the question `state`, on a new connection.

| When | What came | What is certain | Then |
| --- | --- | --- | --- |
| **At the start** | `new` | There is no account | `ready` |
| | `not-new` | There is one. Not whose | `over` |
| | `unavailable`, or nothing for 30 s | Nothing | `notKnown`; the person may ask again |
| **`create`** | `unavailable`: `user`, `name`, `password` | Nothing was made | `refused`. The field is marked; the others keep what they hold |
| | `unavailable`: `space` | The same: the disk has no room | `refused`. Trying again helps only once there is room |
| | `unavailable`: `memory`, `error` | The same | `refused`. The person may try again |
| | `unavailable`: `request` | The same. The fault is ours, or an answer has a form the service does not take | `refused`, shown as `error` |
| | `busy` | The same: an earlier creation is still being undone | `refused`. The person may try again |
| | `not-new` | There is an account, not from this visit | `over`, and asks: only `state` ends the setup. Should it say `new`: `refused`, `error` |
| | The connection closed | No account: only `confirm` makes one, and none was sent | `refused`, `noAnswer`. The person may try again |
| | The person leaves | The same | `ready` |
| **The key is shown** | The person leaves | No account, and the key opens nothing | `ready`, `undone` |
| | The connection closed: 30 minutes, or the service ended | The same | The key leaves the screen at once. `ready`, `undone` |
| **`confirm`** | `done` | The account is there, for good | `signin` is sent at once |
| | `again` | It is not, and nothing is left of it | `ready`, `undone` |
| | `unavailable`, a closed connection, or a line we cannot read | Nothing yet | Asks, still in `confirming` |
| | … and `not-new` | There is an account. The answer does not say whose, nor that anybody is signed in, and neither do the pages | `over` |
| | … and `new` | It was not | `ready`, `undone` |
| | … and no answer for 30 s | Nothing | `notKnown`, `isKeyConfirmed`. The pages say: keep the key. The person may ask again or restart the computer |
| | Nothing, for 60 s | Nothing | Still `confirming`, with `isSlow` |
| **`signin`** | `done` | The person's session is in front | `over` |
| | `wrong`, `early`, `busy`, `failed` with its `at`, `unavailable` with its reason | The account is there. Nobody is signed in | `over`. The sign-in screen comes |
| | The connection closed, also because 5 minutes passed | The account is there. Not whether the person is signed in | `over`. The program asks until it is answered, and `not-new` lets the system end it |
| | An answer that is none of these | The same | The same, and the connection is left open |
| | … and `state` says `new` | The computer has no account | `ready`, `undone` |
| | Nothing, for 60 s, or a line we cannot read | The same | Still `signingIn`; after 60 s with `isSlow` |
| **The program or the computer is started again** | It asks, as at the start | A creation that was held is undone, as spec 26 says | `ready`, where the password is typed again: with `undone` if a key had been shown. Or `over` |

- **The one false `not-new`** is the one that spec 26 names: a disk that failed in the middle of the publishing and
  again in the undoing. The program cannot tell it. The next start of the computer puts it right.
- **A key shown before a start again** is told by an empty file, `key-shown`, in the setup's folder, written before the
  key is drawn. The system empties that folder once there is an account.
- **The 5 minutes** can only pass if the program stood still between two lines, since no person is waited for there.
  Neither they nor the 30 run while the computer sleeps.
- **A password over 1,024 bytes** is refused here as the service would refuse it, since it does not read that many.
- **`wrong` and `early` cannot be the person's doing:** the bytes are those the account was made with. The program's
  log says the word, and the page does not.

## Where the secrets are

| | From | Until | In between |
| --- | --- | --- | --- |
| **The password, in the operation** | `create` is pressed | `signin` is sent, the person leaves, or the creation ends otherwise | The creation, and its connection until the service is ready; the bytes written to the socket, which are overwritten once they are written |
| **The password, on its page** | the first key typed | the key is shown, the creation is undone, or the setup leaves the page. **Not** at a refusal, nor at Back while the folder is made: the page then keeps what was typed | The renderer's two fields; the event that carries the text to JavaScript at every key; the page's two refs |
| **The recovery key** | the service's line | `confirm` is pressed, the person leaves, or the connection closes | The operation; React's props and tree; the renderer's text and its picture |

At those ends our references are dropped. **That wipes nothing but the bytes we wrote.** A JavaScript string cannot be
wiped, and one is made at every key typed. Copies stay in the program's memory until it is used again or the program
ends, which is right after. The longest is about half an hour: the time a person may take over the key.

### Two ways

**(a)** JavaScript holds them, as above. **(b)** They never reach JavaScript: the field and the shown key are elements
that hold a reference, and our Rust side speaks on the socket.

| | (a) | (b) |
| --- | --- | --- |
| A mistake in the pages puts a secret in a log, a file or a draft | Possible. Kept out by the rules below and a check | Not possible |
| Copies in memory | The renderer's and JavaScript's | The renderer's: its field and its text layout hold plain strings that nobody wipes either |
| A dump of the program's memory | Has them | Has them |
| Another program of the setup's user reads its memory | Has them. There is only our compositor and our helper | The same |
| What it costs | One TypeScript file | A store of secrets in the core, two properties and an event of the protocol, a socket client in Rust, and a stand-in on that side. To wipe anything, also a field of our own over locked memory, as the compositor has for the lock |

**Proposed: (a).** At that moment the setup is the only program. There is no other app, no web page and no person's
file, its code is all ours, and the system ends it right after. What is left to fear is what outlives the program:
a file on the disk. Both ways need the same care there. What (b) adds is a guard against our own mistakes in a handful
of pages, and a check finds those for less.

The lock screen chose otherwise ([its design](../../../desktop/compositor/docs/proposals/lock-and-sign-in.md), section 5),
for reasons that do not hold here. Its drawing program stays for the whole session beside the person's other
programs, and the password must work when that program is dead.

**Not proposed: a shorter hold.** Signing in with the recovery key in the password's place, which the service would
take (read in its code, not tried), spares holding the password while the key is read. But the password's copies may
still be in memory, so it proves little, and a person's keyring is to open with the password
([spec 04](../../../specs/04-state-model.md)). Asking for the password again is one more page for the same little.

### What else could see them

| Place | The password | The key |
| --- | --- | --- |
| React's state and props | Neither: a ref, and an argument of `create` | In both: it has to be drawn |
| `inspect` | Never in its tree (T984) | In its tree, as any text is. The socket is there only with `KIT_INSPECT`, which the setup's unit does not set |
| Our traces | `KIT_SHELL_TRACE` prints every key. The unit sets no `KIT_` trace | No |
| The log | The operation logs a state's name or a reason, never a value. No error has a value in its text | The same |
| Saved answers, the setup's folder | The operation writes nothing of it. Apps saves neither with the answers | An empty file says that a key was shown, and nothing of the key |
| A crash's dump | In the memory that would be dumped: the unit has `LimitCORE=0`, with which nothing of it is kept ([sealing.md](../../../os/docs/sealing.md), 5.5) | The same |
| The clipboard | A secure field gives no Copy, no Cut and no step to undo | No Copy button, and its text is not made selectable: there is nothing here to paste it into. Our desktop has no primary selection (T609) |
| Pictures of the screen | Dots | The compositor lets no program take one. The test image's control socket can |
| Swap | Compressed memory only, today. Swap on the disk is planned (D165): the unit's memory must stay out of it then | The same |
| A screen reader | The field's name only | Read out, as it must be |

## Where it lives

- **An entry of its own:** `@rouge-kit/system/first-account`, and `@rouge-kit/system/first-account/testing`. Neither
  is in the package's main entry, so that nobody finds `create` beside the battery.
- **That is order, not protection.** What refuses is the socket: it answers the user `rouge-setup` and closes any
  other connection without a word, which reads here as `notKnown`.
- `serviceCall.ts` stays as it is. The lines are other lines (JSON and a line's end, not Varlink), and one more way to
  call in it would serve nobody else.

## The stand-in

```ts
// @rouge-kit/system/first-account/testing
const setup = fakeFirstAccount({
  state: ["new", "not-new"], create: ["busy", "key"], confirm: ["closed"], delayMs: 800,
});
<Fakes fakes={[fake(useAccountSetup, setup.useFirstAccount)]}><Setup /></Fakes>
```

- **It is the real operation over a connection in memory.** The states, the moves and the ends are those of the code
  that ships, not a copy of them.
- **The script** gives, for each request, the answers in order; the last one stands for all that follow. An answer is
  a word of the service's, `closed` (the connection ends with no answer) or `never` (that stage stays, to look at it).
  `held: "closed"` ends the connection while the key is shown, as the 30 minutes do. `isKeyShownBefore` begins as after
  a start again.
- **A `create` of a wrong form is refused, whatever the script says,** with the service's reason: a field that is
  missing, a name of another form, an empty password. For the language it is stricter than the service, which would
  keep `fr-CH` as it is. What else can be wrong, the service alone judges.
- **`delayMs`** is the time before each answer, 0 without it. `slowMs` is when a stage is slow, a minute without it.
  `setup.sent` lists what was sent, by name: a test reads there that `confirm` went out once.
- **Its keys cannot be taken for real ones:** `example1-example2-…-example8`, then `another1-…` for a second creation.
  They have a real key's length and groups. A real one has only the letters `bcdefghijklnrtuv`, and these have others,
  and digits. The numbers show a page that puts the groups in a wrong order.
- **On the canvas** the app's own controller is faked, as anywhere (D209). A single page takes `sampleRecoveryKey`.

## The checks

In `packages/system/test/firstAccount.test.mjs`, in Node. The rows run over a real socket and over the stand-in. What
hangs on the order of things runs over connections that the test holds by hand. Each was seen to fail with its fault.

| Name | What it holds | The fault put back |
| --- | --- | --- |
| `every_row_of_the_table` | Each answer leads to the state that this page says | One row's state changed |
| `a_move_counts_once` | Two presses, or a move of a passed state, send one line | The moves not bound to their state |
| `nothing_is_cut_after_confirm` | An old `leave` and a long silence leave the connection open | A time limit on `confirm` |
| `a_lost_confirm_only_asks` | After it, only `state` is sent | `confirm` sent again |
| `a_late_answer_changes_nothing` | `key` and `done` of a creation that was left, after the next one began | The left connection still read |
| `the_sign_in_follows_on_the_same_connection` | Its line and the password's bytes, counted as bytes, in one piece | Its length counted in characters |
| `a_refusal_before_a_reset_is_read` | The service answers and closes with bytes unread, as it does for a refused name | The password in a write of its own, with the program busy in between |
| `lines_cut_anywhere` | An answer in pieces, two in one, one too long, a word not known | Each piece read as a line |
| `no_secret_is_told` | At each stage, whatever line comes there, neither secret is in what is logged | The answer's line logged |

Added since, each seen to fail with its fault as well:

| Name | What it holds |
| --- | --- |
| `a_minute_of_silence_is_told` | `isSlow` after 60 s in `confirming` and in `signingIn`, with nothing cut or sent |
| `a_state_that_is_not_answered_is_asked_again` | A try that stays open with no answer ends after 10 s, also in `over` |
| `what_came_before_a_request_is_no_answer` | Lines that come together, also with a watcher that confirms while it is told of the key |
| `a_line_too_long_is_one_line` | Its rest is passed over, wherever it is cut |
| `only_a_known_end_ends_the_sign_in` | Another answer asks `state` |
| `a_watcher_that_throws_leaves_nothing_undone` | `confirm`, `signin` and `state` are sent before anybody is told |
| `a_key_shown_before_is_named` | After a start again, `undone` if a key was shown, and only then. The mark is empty, and on the disk before the key is told |
| `no_secret_is_kept` | In a picture of the program's memory, no string of a password whose creation has ended |
| `the_bytes_are_overwritten` | What was written to the socket is zero afterwards, and shares its memory with nothing |
| the page's example | The code above: Back while the folder is made, and empty fields although the key was never drawn |

Beside them: a socket that appears after the program has asked, every answer to `signin` that the service knows, a
password that is too long, and the stand-in's lines and refusals held to the service's own.

**On the image**, against the real service. `packages/system/trial/` has a program without a window, which runs this
operation, and root's side of 1 to 4 (`guest.py`, whose head says how both come onto the image):

1. From the first start to the signed-in person. The key that was shown opens the folder at a later sign-in.
2. The program is killed while the key is shown, and after the start the computer is `new`, and the first page says
   that the key shown before opens nothing. The computer is switched off there: the same.
3. The service is killed during `confirm`, before and after the account's record is written, and during `signin`. Each
   ends at the sign-in screen or the first page, never at a picture that stays. With an account there, the service ends
   the setup itself as soon as it is back, about a second later: mostly before the program has asked `state` again.
4. After each of these the journal, the kept dumps and the setup's folder are searched for the password and the keys.
5. The running program has no core limit above zero, no `KIT_` trace and no `KIT_INSPECT` (OS's test, with a stand-in).

The full 30 minutes are run nowhere: the service's own test has them shortened, and ours closes the connection.

## Agreed

**With OS**, its coordinator, 2026-12-26. Way (a) too.

1. The answer `not-new` ends the setup, whoever hears it, when no sign-in is under way. One that is under way ends the
   setup itself. So when `signin` loses its connection the program asks `state` until it is answered, and needs no way
   of its own to end. Said to `create`, `not-new` does not end the setup, so the program asks `state` after that too.
2. The setup's unit has `LimitCORE=0`, no `KIT_` trace and no `KIT_INSPECT`. The image's test reads all three from the
   running process.
3. `signin` speaks as the sign-in screen's request does: `{"step":"checking"}`, and last `{"answer":…}`. One file,
   `os/accounts/first-account.jsonl`, has every line that this socket says. The service's unit tests and ours both
   read it, so that the stand-in cannot drift from the service.

**With Apps**, its coordinator, 2026-12-26.

4. The press on the key's page is the last one: that the key was saved. After it only progress is shown, until the
   system takes over. The next sample drops its page for the sign-in. Personal setup begins in a real session only.
5. Back on the key's page asks first. Once the key is void, by leaving or by the time, the page after it says so.
6. After an undone creation the name stays, and both password fields are empty.
7. No Copy button beside the key, and its text cannot be selected.

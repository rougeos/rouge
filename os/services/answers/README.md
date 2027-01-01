# rouge-answers: what each person said an app may do

The service keeps a person's answers to an app's permissions and gives them back to that person's programs (task T1733). It asks nobody: `rouge-permissions` ([os/services/permissions](../permissions/README.md)) puts the questions, and the desktop draws them. The words are `notifications`, `files`, `microphone`, `reauthentication` and `reached`, and one for each folder that an app names (the head of [com.rougeos.Answers.varlink](com.rougeos.Answers.varlink)).

It also keeps the app that a person chose for a kind of link ([below](#the-app-for-a-kind-of-link)).

Varlink on `/run/rouge-answers/answers`, one call a connection: `Read`, `Save`, `Forget`, `ReadLink`, `SaveLink`, `ForgetLink` and `ListLinks`, and `Said` for root. The names, the types and the errors are in [com.rougeos.Answers.varlink](com.rougeos.Answers.varlink), and the tests hold the code to that file.

## Using it

**Whoever shows notices** reads the answer at each one, so that a change counts at once:

| Answer | The notice |
| --- | --- |
| `yes` | is shown |
| not `yes`, and `may_ask` is true | waits while the question is shown, once for the app |
| not `yes`, and `may_ask` is false | is dropped |
| an error, or nothing within 5 seconds | is dropped, and nobody is asked |

It makes one call at a time, and a notice waits its turn. A connection that closes without an answer is no answer: try again within the 5 seconds.

**The question alone** is saved with `origin: "alone"`. There is one for each permission of an app, ever. A press that closes it without an answer is saved as a no. A question that vanishes by itself (sign-out, the desktop's program ends, the computer sleeps) is not saved, and comes again with the next notice.

**The dialog at a start** is saved by `rouge-permissions` with `origin: "first"` and `asked`: the install of the app and the build that the dialog was about. A start with nothing to ask is saved too, without a word. Another install than the one kept is another app, and so is the first one: what was said before is dropped in the same save.

**Flatpak** reads the answers at each start of an app (patch 0014, [os/docs/flatpak-ceiling.md](../../docs/flatpak-ceiling.md)). It counts a yes only when `asked` names the install that starts. Nothing within 5 seconds, an error or a damaged file: the app starts without what is asked about.

**Settings** saves with `origin: "settings"` and the last `revision` it was given, and shows what the reply says. Without a `revision` the call is a `BadRequest`. After `Changed` it reads again and shows that. It has a switch for the microphone only where the saved answer is `yes` or `no`: an app that is `unanswered` has none.

**Whoever goes on showing the answers** watches `/run/rouge/answers`: the file `<user number>.json` there has the person's `revision` before the reply of each change. The rule for a reader is at the head of [com.rougeos.Answers.varlink](com.rougeos.Answers.varlink). No connection is held for it: a person has four.

**The rule beside the sound server** ([os/files/microphone](../../files/microphone/README.md)) reads the answers for `microphone` at its start and after each change, and gives no app the microphone without a yes.

**The account service** calls `Said` for `reauthentication` each time an app asks whether it is the person ([spec 26 section 18.6](../../../specs/26-account-service.md)), so that a no given in Settings counts for the next question of an app that is running. Anything but `yes` is a no, and so is no answer within 5 seconds.

**Whoever installs and removes apps** calls `Forget` when an app is removed, when one is installed that was not there, and for every app with answers that is no longer installed.

**After `Failed`** it is not known whether a `Save` was kept: read again. A `Read` and a `Forget` may be repeated at any time. A repeated `Save` of the question alone says `AlreadyAsked`, and `Read` then gives the answer.

## The app for a kind of link

An app's own kind of link, such as `example://` ([D473](../../../decisions/D473-a-browser-may-lead-back-into-an-app.md)), goes to the app that the person chose **for that kind**. Not for the app: a yes for one kind says nothing of another that an update of the same app declares, which may be the kind of a bank's app.

- At most one app a kind: `SaveLink` puts it in the place of another. Only a yes is kept. A question that is closed saves nothing.
- A choice names the app's `id`, `source` and `installation` as `Links` of `com.rougeos.Apps` gives them. The reader compares all three with what `Links` says now, and another one counts for nothing. The copy that comes with the system has no `installation`; a choice without one counts for a copy with `place` `image` alone.
- With two apps that declare one kind, the desktop gives the link to the one that was chosen, else it asks. A later app changes nothing.
- `ForgetLink` takes one back, and the next link is asked about. `Forget` of an app drops every kind that leads to it.
- A kind is refused by its form alone. Which kinds are the system's own is for who asks: `Links` says `kind` `system` for them.
- No `revision` counts these calls and no file in `/run` says that they changed. Settings reads `ListLinks` when it shows them.

## What it keeps

| Where | What |
| --- | --- |
| `/var/lib/rouge/area/services/rouge-answers/<user number>.json` | one person's answers, replaced whole at each change. Limit: 128 KiB, 1,000 apps. With all five words and `asked` for each app, the 128 KiB hold about 440 |
| `/var/lib/rouge/area/services/rouge-answers/<user number>.links.json` | one person's chosen links, replaced whole. Limit: 32 KiB, 256 kinds. A file of its own: an image from before it goes on with the answers, and does not look at this one |
| `/run/rouge/answers/<user number>.json` | the number of the person's last change, and nothing of the answers. The folder is the base's (`os/files/answers-rights`), there from the start of the computer |

- **A user number can be given again** after an account is removed, from the machine's next start on: the account service keeps the numbers it gave since the last one (`subid::take` in `os/accounts`, `/run/rouge/accounts/ids-given`), so two accounts never have one number while this service runs. The answers carry the UUID of the file system in the person's encrypted folder, which is made with the account. With another UUID the old answers count for nothing. The service reads it from `/sys` and opens nothing of the person's.
- **The choices of links** carry the same UUID, and count for nothing with another.
- **The files of removed accounts** go at the service's first call after a start.
- **The person's folder has to be open.** For somebody who is signed out every call says `Failed`.
- **A file that cannot be read,** or that a newer version wrote, is left as it is, and the person's calls that need it say `Failed`. With a links file like that, `Forget` drops the answers and says `Failed`. The service never starts again from nothing, and today the person has no way out of it but root's.
- **When it is full** a new app's first answer is not kept, a no as little as a yes: `Full`. The question comes again with the next notice.
- **The words** are in [words](words), built into the program.
- **The words of folders** (`folder:rw:NAME`, `folder:ro:NAME`) are not in that list: their form is checked, and nothing else. An image from before them does not know them, so they give nothing there, and `files` says what it said.
- **A word that this image does not know** stays in the file, unseen, for the newer image that wrote it. A field that it does not know makes the file unreadable: an image from before `asked` says `Failed` to a person whose file has one, until the newer image is back.
- **Where the machine area is closed** (no security chip, or it did not open) the service does not start. After many calls systemd closes the socket too, until the next start of the machine. Nobody can be asked then, and nothing is allowed.

## Threat list

- **Who can reach the socket.** Every local process (mode 0666). A Flatpak app does not see it by default.
- **Who gets what.** A person's programs outside a sandbox, the units of their own session among them (the portal's, `rouge-portal.service`): that person's answers and links, every call but `Said`. Root: `Said` alone, one word of one app of the person it names; it can read the files anyway. The system's services and sandboxed apps: `NotAllowed`, before anything of the call is read.
- **What it cannot tell.** One of a person's unsandboxed programs from another ([D183](../../../decisions/D183-an-apps-name-only-restricts.md)). Any of them can answer for the person. It already has what a yes gives.
- **What it can do that its caller cannot.** Write its own folder in the machine area and its own in `/run`, and nothing else.
- **What it reads that others control.** One call of at most 16 KiB within 10 s, into its type. An app's id is held to Flatpak's rule: letters, digits, `_` and `-` between dots, no empty part. The account's name comes from the account service, the UUID from the kernel.
- **What one person can do to another.** Fill 160 KiB of the folder's 1 MiB, 128 of answers and 32 of links; it takes six people at their limit to leave no room. Four connections a person and 32 in all, on 37 threads made at the start: eight people who hold all theirs keep others out.
- **What another person can learn.** Nothing of the answers: the folder is open to the service alone. The folder in `/run` can be listed, so anyone sees whose answers were read since they signed in. Its files are each for one person and root, by an access list that the service sets on its own file: it has no right to give a file away.
- **A full `/run`** fails no call. The old number is taken away, one line in the journal says so, and the next call writes the file.
- **When it cannot tell** which folder is open for the caller, or whether the account service is right: `Failed`, and nothing is changed. An account's file is removed only when the account service has just named another account and says that this one is not there. It says so of an account whose record is damaged too: such an account cannot sign in until it is removed.
- **A power cut** leaves the old answers or the new, never a part. A reply is sent when the new ones are on the disk. When that is not known, the call says `Failed`, and so do the person's next ones until it is.
- **A caller that has gone** before its change is written changes nothing.
- **An app that goes and comes back** between two starts of `rouge-apps`, both by the `flatpak` command: its old answers are still here, and `asked` names the install that is gone. Its next start asks anew. An answer that names no install counts for none.

## Tests

The unit tests run in the element's build. On the image: part `AN` of the accounts test (`os/tests/answers-guest.py`), `AN1` to `AN9`, with two people signed in, a folder closed and opened again, an account removed and its number given again, a power cut during saves, and `rouge-apps` that removes and installs apps. `AN6` is one cut, at one moment: that a file is replaced whole at any other is `rouge-peer`'s to show.

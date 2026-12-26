# rouge-answers: what each person said an app may do

The service keeps a person's answers to an app's permissions and gives them back to that person's programs (task T1733). It asks nobody: the desktop draws the question and saves the answer. The first word is `notifications`.

Varlink on `/run/rouge-answers/answers`, one call a connection: `Read`, `Save` and `Forget`. The names, the types and the errors are in [com.rougeos.Answers.varlink](com.rougeos.Answers.varlink), and the tests hold the code to that file.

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

**Settings** saves with `origin: "settings"` and the last `revision` it was given, and shows what the reply says. After `Changed` it reads again and shows that.

**Whoever installs and removes apps** calls `Forget` when an app is removed, when one is installed that was not there, and for every app with answers that is no longer installed.

**After `Failed`** it is not known whether a `Save` was kept: read again. A `Read` and a `Forget` may be repeated at any time. A repeated `Save` of the question alone says `AlreadyAsked`, and `Read` then gives the answer.

## What it keeps

| Where | What |
| --- | --- |
| `/var/lib/rouge/area/services/rouge-answers/<user number>.json` | one person's answers, replaced whole at each change. Limit: 128 KiB, 1,000 apps |
| `/run/rouge-answers/grants/<user number>/<app id>` | for each yes that Flatpak has to know, the line of the app's grant file. In memory, and gone with the service |

- **A user number can be given again** after an account is removed. So the answers carry the UUID of the file system in the person's encrypted folder, which is made with the account. With another UUID the old answers count for nothing. The service reads it from `/sys` and opens nothing of the person's.
- **The files of removed accounts** go at the service's first call after a start.
- **The person's folder has to be open.** For somebody who is signed out every call says `Failed`.
- **A file that cannot be read,** or that a newer version wrote, is left as it is, and that person's calls say `Failed`. The service never starts again from nothing.
- **The words** are in [words](words), built into the program. After a word stands the line of the grant file that a yes becomes. `notifications` has none, since Flatpak decides nothing there. Nothing reads the grants yet: that comes with the first dialog.
- **A word that this image does not know** stays in the file, unseen, for the newer image that wrote it.

## Threat list

- **Who can reach the socket.** Every local process (mode 0666). A Flatpak app does not see it by default.
- **Who gets what.** A person's programs outside a sandbox: that person's answers, all three calls. Root, services and sandboxed apps: `NotAllowed`, before anything of the call is read. No call names a person.
- **What it cannot tell.** One of a person's unsandboxed programs from another ([D183](../../../decisions/D183-an-apps-name-only-restricts.md)). Any of them can answer for the person. It already has what a yes gives.
- **What it can do that its caller cannot.** Write the grants that Flatpak will trust, for the caller's own apps only, and only the lines that `words` lists.
- **What it reads that others control.** One call of at most 4,096 bytes within 10 s, into its type. An app's id becomes a file's name, so it is checked first: letters, digits, `_` and `-` between dots, no empty part. The account's name comes from the account service, the UUID from the kernel.
- **What one person can do to another.** Fill 128 KiB of the folder's 1 MiB; it takes seven people at their limit to leave no room. Four connections a person and 32 in all, on 37 threads made at the start: eight people who hold all theirs keep others out.
- **What another person can learn.** Nothing of what is in a file: the grants are in a folder that an access list opens to that person alone, and nobody can list the folder above it. Whether somebody has called since the service started shows, by asking for the folder of their number.
- **When it cannot tell** which folder is open for the caller, or whether the account service is right: `Failed`, and nothing is changed. An account's file is removed only when the account service has just named another account and says that this one is not there. It says so of an account whose record is damaged too: such an account cannot sign in until it is removed.
- **A power cut** leaves the old answers or the new, never a part. A reply is sent when the new ones are on the disk.

## Tests

The unit tests run in the element's build. On the image: part `AN` of the accounts test (`os/tests/answers-guest.py`), `AN1` to `AN7`, with two people signed in, a folder closed and opened again, an account removed and its number given again, and a power cut during saves.

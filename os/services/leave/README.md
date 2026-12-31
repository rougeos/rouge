# rouge-leave: sign out, restart, shut down

One call each, for the person at the screen (task T878), or for the sign-in screen while it is in front (T2455): that one may restart and shut down, not sign out. The desktop's menu calls it, and the sign-in screen's compositor. The service itself can do nothing: a restart is the login service's, a sign-out the account service's, and an administrator is asked by the account service and the desktop.

Varlink on `/run/rouge-leave/socket`, asked with `"more": true` because there may be a second reply. One call a connection, or `Prepare` and then the call that it prepared:

- `com.rougeos.Leave.SignOut()`
- `com.rougeos.Leave.Restart()`
- `com.rougeos.Leave.ShutDown()`
- `com.rougeos.Leave.Prepare(what)`, with `"signOut"`, `"restart"` or `"shutDown"`: may that happen now? It orders nothing, and that call may then follow on the same connection ([below](#prepared-first)).

[com.rougeos.Leave.varlink](com.rougeos.Leave.varlink) has all of its words.

With someone else signed in, a restart and a shutdown take an administrator ([D422](../../../decisions/D422-a-restart-with-someone-else-signed-in.md)). For the sign-in screen, anybody is someone else. `Prepare` has one asked, at a person's own desktop ([below](#an-administrators-yes)). Everywhere else the service says who is signed in and does nothing. Nothing in a call goes past that.

**[examples.jsonl](examples.jsonl)** has each call and each answer once. `callers` says who may make the call, or can get the answer: `person`, `sign_in_screen`. Anybody who is not named at a call gets `NotAllowed`. A line with `after` is the last reply of a call that had that state before ("begun" or "asking"); one without it is a first reply. The service's own test brings each line about.

## The answers

The first comes at once, but for the case at the end of this section:

| Reply | Meaning |
| --- | --- |
| `{"parameters":{"state":"begun"},"continues":true}` | Begun: the login service has taken the restart, or the service manager the sign-out. The call stays open. |
| `{"parameters":{"state":"asking"},"continues":true}` | To `Prepare` only: others are signed in, and the desktop asks for an administrator's password now. Nothing was begun. The next reply is "ready" or any error, and it can take 11 minutes. |
| `{"parameters":{"state":"ready"}}` | To `Prepare` only: it may happen now, and nothing was begun. The connection stays open for the call itself. |
| `com.rougeos.Leave.Held` `{lines: [{who, why}]}` | The system has to finish something first, a firmware update for example. Nothing passes it. `who` and `why` are the holder's own words, in the language it was written in. |
| `com.rougeos.Leave.AdministratorNeeded` `{people: [name], more}` | Others are signed in, or anybody at all where the sign-in screen asks. `people` are their account names, ten at most, and `more` is how many there are beside those. An account that has no name any more is its number. Nothing was begun, and no administrator can be asked: the call was not prepared, the desktop cannot put the question, the computer has no administrator, or it is the sign-in screen that asks. Also when somebody has signed in since the yes. Say who it is; they can sign out first. `Held` comes before it, where both are so. |
| `com.rougeos.Leave.Declined` `{how}` | Only after "asking": an administrator was asked and gave no yes. Nothing was begun. `declined`: the person said no themselves, and nothing needs to be said. `locked`, `sleep`, `behind`: the screen locked, the computer slept, or somebody else came to the front. `time`: nobody answered. `failed`: the question could not go on. |
| `com.rougeos.Leave.NotAllowed` | The caller is not a program of the person at the screen, nor the sign-in screen's compositor while that is in front, or is in a sandbox. Also a sign-out asked by the sign-in screen. |
| `com.rougeos.Leave.BadRequest` | Not a call that can be read, one with a parameter it does not have, or one over 4096 bytes. After "ready" also `Prepare` again, or another of these calls than the one that was prepared. That comes before the `NotAllowed` for a call: a sign-out from the sign-in screen, after it prepared a restart, is a `BadRequest`. |
| `com.rougeos.Leave.Failed` `{reason: "busy"}` | Only after "asking": another question stands, or one ended seconds ago. Nothing was begun: try again in a moment. |
| `com.rougeos.Leave.Failed` `{reason: "unknown"}` | The login service did not say what has to be known first, or the computer is about to sleep. Nothing was begun, and nothing was refused: offer to try again. |
| `com.rougeos.Leave.Failed` `{reason: "refused"}` | The system refused it, or could not take it. Nothing was begun, and trying again will not help. |
| `com.rougeos.Leave.Failed` `{reason: "notYet"}` | A stop is under way already, or nobody said whether this one was taken. It may still happen. |

**When the account service stands still altogether,** the first reply takes long, since polkit waits for that service: `refused` after 25 s for a sign-out, `notYet` after 10 s for a restart. That restart did not come later when it was tried, which is no promise: `notYet` always means that it still may. The power button is left: it asks nobody.

A connection that is closed without any reply met more calls at that moment than there are places for, or a service that was being stopped, perhaps by the very restart. So nobody knows, and a caller does not send the call again by itself: if it is still there after the time in "What the caller does", counted from the call, it says so and offers to try again. Nor does it wait for "begun": the first reply can be the last. **Not so for `Prepare`,** which orders nothing: when it is closed without a word, the caller waits for nothing and asks again at once (a few times at most). The other reasons, below, come only after "begun".

At most three lines, 120 characters a text. A text can be empty. **The names and texts are other people's words: show them as plain text**, never as markup or a link.

What the others are doing is in no answer. The caller's own lines are not either: the desktop reads those itself and asks before it calls (T858).

**What may be added,** so that a caller written today goes on working:

- Cover the screen at `"state":"begun"` and at nothing else. A state you do not know means: wait for the next reply.
- An error you do not know means that it does not happen: say so.

After "begun", when all goes well, nothing more comes: the caller ends with its session. When it does not, the last reply is `Failed`, with the reason:

| `reason` | Meaning | When |
| --- | --- | --- |
| `signOutFailed` | The sign-out ended with an error. | Within a second of it |
| `stillSignedIn` | It ended without an error, or never ran because the account service does not start, and the caller is still there. | After 1 s |
| `takenBack` | The login service took the restart back. | Within a second of it, about 5 s after "begun" |
| `notYet` | It has not happened, and still may. | After 45 s for a sign-out, 10 s for a restart |

**What the caller does.** On "begun" it covers its windows. On `Failed` it takes the cover away and says so. If the connection ends without a last reply and the caller is still there, the restart is going on or this service has crashed. It then waits until 45 s (sign-out) or 35 s (restart) after "begun" and takes the cover away by itself. The 35 s are the 5 s for which programs may delay a restart, and the 30 s that all of a person's programs have to end.

## Prepared first

The menu closes the windows before it restarts, and each may ask whether to save. So that nobody closes everything to hear "not now", it asks before:

1. It connects and sends `Prepare(what)`. The service looks at the same things as for the call itself, in the same order and by the same code. The answer is "ready", or the first error that the looks give, and "asking" before either where it takes an administrator. After "ready" the order itself can still be refused (`Failed`).
2. The menu closes the windows. If the person cancels, it closes the connection: nothing has happened, and nothing is kept.
3. It sends the call that it prepared, on the same connection, and **only after it has read "ready"**: what is sent before that is lost. One message, answered as if it were the first, one with an unknown method or without `more` too: **everything is looked at anew**, the caller too, so `Held` and `AdministratorNeeded` can still come.

**The service ends the connection, without a word,**

- ten minutes after "ready", the time that the computer slept included;
- when the caller's session is no longer the one in front, though it comes back at once. Also when a session behind it on that screen begins or ends;
- when another program of the same user's prepares a call;
- with an administrator's yes, also when the screen locks or the computer sleeps, however short.

A call that has already arrived when the service sees the second or, with a yes, the last of these is answered instead: `Failed` with `unknown`, and nothing was begun.

What the menu does then depends on whether it has sent the call:

- **Before it has sent it,** nothing was begun. It prepares again.
- **After it has sent it, and before "begun", nobody knows.** The restart may be going on, as with a first call that ends without a reply, and the menu does the same as there: it waits, and never sends the call again by itself.

"Ready" is no promise and no right, and nobody has to ask for it: a call as the first message is answered as ever.

## An administrator's yes

`Prepare` finds others signed in and nothing of the system's in the way. Then, for a restart or a shutdown at a person's own desktop:

1. It says "asking" and asks the account service ([com.rougeos.Question](../../accounts/com.rougeos.Question.varlink)), with everybody else who is signed in. The desktop puts the question and the account service checks the password ([spec 26](../../../specs/26-account-service.md), section 18.4). No password comes to this service.
2. The question is taken back when the caller closes its connection or another program of the person's prepares. Once the call that was prepared has arrived, another `Prepare` ends nothing of it.
3. After a yes it looks at all of it anew, and says "ready". The ten minutes begin then.
4. The call that was prepared goes past those people and nobody else. With one more signed in, it is `AdministratorNeeded` again, with everybody's names. Somebody who has signed out since changes nothing.

**The yes lives in that connection and nowhere else.** It is for one call, of one kind. It ends when the screen was locked, when the computer slept and when somebody else may have been in front, from before the question until right before the order, though all of that is over again. Once the call was sent, the menu hears `Failed` with `unknown` for it, and nothing was begun; before that the connection ends without a word.

The question's connection is a second one, to a socket that only this service's unit and two others may open. When it cannot be opened, nobody can be asked: `AdministratorNeeded`, without "asking".

## How it decides

1. The person at the screen is the one whose session is the active one on `seat0`. The caller's user ID, which the kernel gives, must be theirs: asked before anything of the call is read, and again after it. The call never names a person.
   - **Or the active session is the sign-in screen's own,** by its user (`rouge-greeter`, 849) and its class (`greeter`), both. The setup of a new computer has a session of that class too, of another user, and gets `NotAllowed`.
   - At the sign-in screen only the program that leads its session is answered, which is the compositor: any other gets `NotAllowed`, before anything is asked or an open `Prepare` is touched.
   - What the sign-in screen has prepared ends when somebody's desktop comes in front of it, as a person's does (6).
   - Someone whose sign-in is still under way has no session yet and is not seen here, so the sign-in screen offers neither call meanwhile. Should one come all the same, whoever was signing in finds a computer that restarts, and nothing worse (below).
2. A restart is held by a shutdown line of mode `block` or `block-weak` whose holder is root or a system account. The login service takes that account from the bus, not from what the line says.
3. Everyone else who has a session, at the screen or from afar, is signed in, and it takes an administrator, or one's [yes](#an-administrators-yes) for just these people. So is everyone whose service manager runs: while a crashed desktop is started again its person has nothing else. Not someone whose sessions are all ending. Root and the accounts of services hold nobody, an administrator at work as root from afar included.
   - A sign-out ends the service manager first and closes the folder then. Once the manager has ended the person is not named any more, though the folder may still be closing. A restart in that moment cuts nothing: the account service's stop finishes the closing (below).
   - A session that ended without a sign-out (one from afar, or a desktop that was not started again) leaves the manager for up to a minute. Its person is named until then.
   - **What is under way in the account service is safe without being named.** Its stop opens no folder any more, waits for one that is just being opened or closed, and closes all that are open; it has five minutes for that. And a cut at any point of a sign-in or a sign-out leaves a closed folder ([spec 26](../../../specs/26-account-service.md), sections 6.5 to 6.7).
4. It asks the login service, past the lines of people's programs only when there are some. Of those it looks at the account and the kind, never at the texts. With no line at all the login service checks again itself, for lines of mode `block`.
5. For a sign-out it starts `rouge-leave-signout@NAME.service`, a unit of the base's that runs `rouge-accounts signout NAME`. It has begun once the service manager has taken the job. How it ended is read from the unit. One that failed stays listed (`systemctl --failed`) until that person's next sign-out by this service.

6. While a call is prepared it asks nothing. The login service writes the seat's file anew (`/run/systemd/seats`) at each change of who is in front; the kernel tells this service of that, and the connection ends. The file is also written when a session on that seat begins or ends behind the person, or with a graphics card that comes or goes. Those end the connection too: two writes close together can arrive as one, so a change away and back could not be told from them.

**What gives it the right** is not in this folder: a polkit rule and that unit, in `os/files/leave-rights`, installed by an element of the base. A change to the service cannot widen them.

## Threat list

- **Who can reach the socket.** Every local process (mode 0666). A Flatpak app does not see it by default.
- **What it can do that its caller cannot.** Restart and power off past a person's line, and start the one unit that signs a person out. It has no capability, no network and no state.
- **What it has the right to and does not do.** Restart while someone else is signed in. The login service compares the sessions with whoever asks it, and that is this service: the caller's own session is another's to it, so it asks for this right each time. That nobody else is signed in, or that an administrator said yes to it, is checked here alone (`rule.rs`, `asking.rs`).
- **Who gets what.** A program of the person at the screen, outside a sandbox: all four calls. The sign-in screen's compositor while that is in front: a restart and a shutdown, with nobody signed in; with anybody, their account names. That is more than the screen shows by itself: it lists the accounts, and learns here which of them are signed in, from afar too. Whoever stands there can hold the power button. Everyone else, root and system services included: `NotAllowed`. The desktop cannot be told from that person's other unsandboxed programs, and is given nothing more ([D183](../../../decisions/D183-an-apps-name-only-restricts.md)): any of them could restart the machine before, unless another person was signed in or held a line. What they gain is that another account's line does not stop them.
- **A person signed in elsewhere** (another account behind the switch, or from afar) can sign nobody out and restart nothing. The same person, signed in both at the screen and from afar, is one person here: a call from afar passes.
- **What it reads that others control.** From the caller, the person at the screen or the sign-in screen in front, one message of at most 4096 bytes within 10 s, into its type, and after "ready" one more; from anyone else nothing. The texts of the system's lines and the names of accounts: cleaned of control characters and of those that turn the direction of writing, cut to 120 characters, never put into a command or the journal. The account name, from the login service: checked against the account service's rule before it goes into a unit's name.
- **What a prepared connection is worth.** Nothing but itself: no right, no name and nothing on the disk, and it ends with the connection. The second message passes every check that a first one does. The process that connected must also still run, as the same user and outside a sandbox.
- **What an administrator's yes is worth.** A restart or a shutdown past the people it was said for, once, in the connection that it was asked for. Another program of the person's at the screen can have the question put, as it can have anything put on that screen. The question says what it is for and who loses their work. It gets nothing from a yes that another program was given.
- **What it reads of the account service.** One reply of at most 4096 bytes, and nothing but the yes, letter for letter, counts as one.
- **When it cannot tell.** `Failed` with `unknown`, and nothing is begun. A list in which the caller is missing, the sign-in screen too, is not believed. When the login service cannot give its list, which is so when the list is too long too, the answer is `unknown`: the menu says so, and the power button is left.
- **How long it may take.** The questions before the order have 10 s together, the order itself 10 s.
- **Limits.** Four calls per user ID and 16 in all, root apart: 21 threads made at the start, and one program at most for each that serves, so `TasksMax=41`; `MemoryMax=48M` (seen: 22 MB, with four calls at once over thousands of lines). Another account's call is answered before it is read, so a silent connection holds its place for that moment only. Four other accounts that keep opening them can still turn a call away; the next one gets through. A sandboxed app shares its person's four, and holds one for the moment of the check. That person's own programs can fill their four; they could end the desktop too.
- **A prepared connection holds one of the four, and its thread, for ten minutes.** One that has an administrator asked can take 11 minutes longer. So there is one for a person at most. A new one ends the old one: were it refused, a program that hangs would keep the menu from asking for ten minutes. It never holds up a stop of the service, since nothing was ordered on it.

## What is left open

- **A gap between the look and the stop.** Milliseconds as a rule, but the login service first waits for polkit, 10 s at the most, and then up to 5 s for programs that delay the stop.
  - Someone who signs in in that time is signed out by the restart.
  - A line of the system's that starts before the order is taken does not hold it when a person's line has to be passed, since the order then says "past every line". A weak one (`block-weak`) does not hold it in any case. A firmware update that begins in that moment is cut. Once the order is taken, the login service accepts no new line.
- **The login service has no separate right** for a restart through kexec or for one of the programs alone: polkit gives this user those too. The code asks for neither.
- **A folder that would not close is told to nobody,** at a sign-out as at a restart. The person's programs have ended by then, the caller among them, and the account service says it in its log only: that the folder is still open, or that the last writes may be lost. One follow-up of T878 covers both: the account service keeps the result, and the sign-in screen says it.

## Tests

`src/tests.rs` runs a call against a login service, a `systemctl` and a `busctl` of its own. On the TEST image: `LV2` (`os/tests/leave-service-guest.sh`), beside `LV1`, which measures how long a restart takes with people's programs in the way.

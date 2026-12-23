# A second start of an installed app that is open

Status: a design for T661, accepted by the framework's coordinator on 2026-12-23. Both parts are
written. The private `/tmp` change has landed. The rule for sandboxes passes its checks with a stand-in
for the sandbox, and both outside readers have read it; what they found is in the text below. Checks 11
to 19, on the image, are still to be run.

An installed app is a Flatpak. Each start of it is a sandbox of its own. Today, clicking the icon
of one that is open does nothing: the second start finds the app's name taken, cannot tell who
holds it, and ends with status 1 (seen in the test image on 2026-12-23).

**Wanted:** the click brings the open app forward, and a file opened with it reaches the running
copy. A launch from another app's sandbox stays refused.

## The answer, in short

1. **The bus cannot say who a caller is, from inside a sandbox.** The same app, another app and an
   ordinary program all look alike there. So no rule can be built on its credentials.
2. **Flatpak gives all copies of one app a folder that no other app sees.** Each copy writes an
   empty file there, named by its own name on the bus, before it does anything else.
3. **The running copy takes a launch only from a name listed in that folder. The second copy hands
   its launch only to a name listed there.** There is no secret to steal, and no permission is given
   for an app's name (D183).
4. The rest stays as it is: the same calls, the same bounds, the same exit statuses.
5. A program of the image with a private `/tmp` needs a different and smaller change, which can land
   first and alone.

## What was measured

Stock Flatpak 1.18.6 with `dbus-daemon` 1.16.4, on a Linux arm64 machine, 2026-12-23. These are the
image's Flatpak version and kind of session bus, without the image's patches. Seven small test apps
and a stand-in for the rule; none of our own code ran. **Read** marks what comes from a text.

### What each side can learn of the other

`GetConnectionCredentials` answers through the proxy, `ProcessFD` included. What it describes is
the other side's **proxy**, as the base system saw on the image (`os/docs/service.md`).

| Asked from | User | Process descriptor | Control group, root, program |
| --- | --- | --- | --- |
| Inside a sandbox, about anyone | yes | its number reads 0; asking the kernel about it gives `EREMOTE` | none: that process is not in the sandbox's `/proc` |
| Outside, about a sandboxed app | yes | whole | all of it: the proxy's, with `/.flatpak-info` under its root |

Inside, the answers about another copy, another app and an unsandboxed program had the same form.
All that is left is the user, and whether the process still lives.

### Who can reach the name `com.example.App`

| Caller | Sees the owner | Its call arrives | May own the name |
| --- | --- | --- | --- |
| Another copy of the app | yes | yes | yes |
| Another app, no permission | no | no (`ServiceUnknown`) | no |
| An app granted the name (`talk`) | yes | **yes** | not tried |
| An app granted to own it, or the whole session bus | yes | **yes** | **yes** |
| `com.example.App.Extra` calling `com.example.App` | no | no | no |
| `com.example.App` calling `com.example.App.Extra` | yes | **yes** | **yes**, for a name under its own (tried with one) |
| An unsandboxed program | yes | yes | yes |

So the proxy keeps strangers out by default, and that is not enough to build on:

- a grant or the whole bus breaks it. The image's ceiling drops both unless listed (**read**), but the
  app cannot see whether it runs under that ceiling;
- **an app whose id is the beginning of ours needs no grant at all.** This is Flatpak's default, and
  the ceiling keeps it (**read**);
- an unsandboxed program passes, and looks no different from the app.

### The folder

`$XDG_RUNTIME_DIR/app/<app id>`, mode 700, in memory:

- Two copies of an app see the same one, and both can write in it.
- The app granted the name, the one with the whole bus, both apps of the prefix pair (each for the
  other's folder), and one with `--filesystem=host` or `home` do not see it.
- A sub-sandbox started with the portal's sandbox flag does not see it either. One started without
  that flag, which has the app's own rights, does.
- **One way in:** `--filesystem=xdg-run/app/com.example.App`, that folder by its name.

### The rule, tried with a stand-in

| Case | What happened |
| --- | --- |
| A second copy | taken |
| Two copies started at once, 5 times | one owned the name, the other handed over, 5 times |
| A copy that did not list itself | refused |
| Apps granted the name, granted to own it, or with the whole bus, each having written the same file in its own sandbox | refused |
| `com.example.App` calling `com.example.App.Extra` | refused |
| An unsandboxed program that did not list itself | refused |
| The name held by an unsandboxed program, or by the app granted to own it | the copy saw it was not listed, and sent nothing |
| The app killed, then started again | the new one owned the name; the old file stayed, and did no harm |

## The rule

**Where we run is read once, at the start, from our own root:** `/.flatpak-info` is there or it is
not. Never from the environment, and never from a read that failed: outside a sandbox, "I cannot
see who you are" stays a refusal, with today's rules unchanged.

**In a sandbox:**

1. Before asking for its name, a start writes an empty file
   `$XDG_RUNTIME_DIR/app/<app id>/launch-1/<the bus's id>/<its unique name>`.
   - The id comes from `/.flatpak-info`, and must be the app's declared one.
   - The bus gives a unique name once in its life, so a file left by a crash never names another
     process. The bus's id (`GetId`, the same from inside and outside) covers a bus that restarts.
2. **The owner, on a call:** is the sender listed? Yes: rules 4 and 5 of `launch.rs`, as today. No:
   refused, with a new name, `com.rougeos.Launch.NotACopy`.
3. **The second copy, before it sends anything:** is the owner of the name listed? No: it asks for
   the name again, as today when an owner ends, and then ends with 1 and a line. No paths and no
   token are sent.
   **The launch goes to the unique name it found listed, never to the app's name** (as `forward`
   does today). The app's name could change hands between the look and the call; a unique name
   cannot.
4. The file is removed at the end. Each copy also holds a lock on its own file for its life, which the
   kernel lets go when the process ends, however it ends. The owner removes the files whose lock it can
   have: those of copies that crashed.

A look at the folder is one `lstat` on a file system in memory. No question goes to the bus.

**For the code's owner** (T486's agent, asked; T630 and T590 change none of these functions):

- A listed name is remembered as allowed, as now, and one that is not listed as refused: a copy lists
  itself before it makes any call.
- The look does not count against `Questions`. That count bounds trips to the bus, and a look is one
  `stat` in memory. Counted, callers who are not copies could fill it and have the copies refused.
- There is no control group to key the rate by, so each copy is counted by its unique name, and all of
  them together by the bound for everyone (50 a second). One key for all would lose launches: each
  click is a new copy, and an open answered `Busy` is sent again four times a second.
- If the folder cannot be written, the app still takes its name and says so in a line. Second starts
  are then refused. Owning nothing instead would let two copies run on the same data.

### What it does not hold against

- **The person's unsandboxed programs.** They can write in the folder. They are the person (D183), and
  can already do more than a launch does.
- **An app with the whole session bus** can have the session's manager start anything (spec 03), so
  it is no longer sandboxed.
- **An app given our folder by its name.** The base system never grants it (answer 1).
- **An app whose id begins ours, taking our name first.** Nothing is sent to it, but our app cannot
  open. It is a nuisance and no leak, and it is prevented by the ids themselves (answer 3).

### Options not taken

| Option | Why not |
| --- | --- |
| Trust the proxy's filter alone | The prefix case, any grant, and an owner that is not the app |
| Refuse when a grant exists | The app cannot see what other apps were granted |
| A secret in the folder, sent with the call | A program that watches the bus reads it, and it can be used again. A listed name cannot |
| A socket in the folder instead of the bus | The same guarantee, and a second way in with bounds of its own |

## The desktop

**It never calls an installed app's name.** The strip, the launcher and the entry point for files
(T625) run the desktop entry's `Exec` line, since an installed app's entry is not `DBusActivatable`
(T656). That starts a second copy, inside the app's own sandbox, which hands over by the rule. So
the running app has one door, and no way to recognize the desktop is needed.

- The activation token arrives: `flatpak run` passed `XDG_ACTIVATION_TOKEN` on. `forward` already
  sends it with the launch. Using it on the window is T511's.
- The cost is a sandbox and a start of the launcher. `flatpak run` of a program that does nothing
  took 66 to 85 ms; our launcher's part is not measured.
- **If that is too slow,** the desktop can call the name itself in a later step. It is outside, so it
  can know the owner: by the shared reader of T677 (the proxy's control group and the running
  instance). It would then list itself in the folder. No third reader is written for it.

## What the second copy does

| Case | What it does | Status |
| --- | --- | --- |
| The owner took the launch | nothing more | 0 |
| No launch of its own (`--windowless`) | sends nothing | 0 |
| The owner is ending | asks for the name again, for 1 s | the new app's, or 1 |
| The owner judges another open | sends the open again every 250 ms, for 22 s | 0 or 1 |
| The owner refused (a kind it does not open, an unreadable path) | says why in a line | 1 |
| **No answer** in 12 s (22 s for an open) | says so, never sends again, **never opens a second window** | 1 |
| The owner is not listed | says the name is held by something that is not this app | 1 |

Only the last row's reason is new. A person sees nothing of the lines. An app that hangs is for the dock to
show, as the owner answered on T590.

**After an update** the open copy keeps running the old version, and the click brings that one
forward. The new version comes with the next start. Two versions at once would write the same
database, one of them without knowing the other's changes. So:

- The new copy hands over whatever the owner's version is. An action the old one does not have is
  refused by it, `UnknownAction`.
- **The folder's form becomes a promise between versions,** and `launch-1` is its number. It belongs in
  what the framework's interface number covers (T427). A framework from before this rule lists
  nothing, so a copy would refuse it. That matters only if one is published first.

## Files

**A document from the portal opens in the running copy too.** This is not what we expected. The portal
gives a document to the app and not to one start of it:

- a file given to the second copy (`/run/user/1000/doc/…/name`) could be read by another copy that
  was given nothing, also after the second had ended. A folder gets a path of the same form (reading it
  from another copy was not tried);
- another app does not see the path.

If the app may read the file itself, Flatpak passes the real path, and the running copy has the same
right. `/tmp` is shared by the copies too.

**What the running copy cannot open:**

- a place given to one start only (`flatpak run --filesystem=…` by hand), or allowed since the
  running copy started;
- a path of the sandbox itself: `/app` and `/usr` may be another version's, `/proc` is each one's own.

The running copy judges each path itself, as today, and answers `Unreadable`. Nothing is passed on
unjudged.

**Tried by the base system on the lab machine, with a stand-in app (T701, 2026-12-23):** an exported
entry with `%F` gives the portal's path, and the open copy can read it. **It can also write through it:**
Flatpak always asks for both. Whoever opens the file can give the right to read alone, by asking the
portal for the document itself before it starts the entry. An app that says it only shows files gets that,
and every other app gets both (D239; [open-file.md](open-file.md)).

## A program of the image with a private `/tmp`

This one is not in a sandbox. For a person's programs, systemd makes `PrivateTmp=yes` with a user
namespace of its own (T657), and the kernel then refuses part of what we read of a caller:

| Read of an ordinary program | Without | With `PrivateTmp=yes` |
| --- | --- | --- |
| Process descriptor and number, control group | yes | **yes** |
| Its root, its mount namespace | yes | **refused** (`EACCES`) |
| Its mount list | yes | yes, but a proxy's does not show `/.flatpak-info`, so it does not help |
| Its name (`/proc/<pid>/comm`) | yes | **yes**, `xdg-dbus-proxy` for a proxy |

**The rule:** a program that is itself in such a user namespace judges a caller by user, control group
and name, and does not look under its root. A caller named `xdg-dbus-proxy` is refused, as one in a
Flatpak's scope is.

- It is decided once, from our own `/proc/self/uid_map` (our user alone, mapped to itself), not from the
  refused read. Every other program keeps the look. Read on the image by the base system: `1000 1000 1`.
- Never inside a Flatpak's sandbox, which has the same map: our own root is asked too.
- **A sandboxed app without a scope of its own is still refused.** Flatpak starts one so when it cannot
  reach the service manager (`os/docs/service.md`). The app reaches the bus through the proxy, whose
  name it cannot change. The image will also refuse such a start (answer 2).
- **What is not told apart:** such an app that was given the whole session bus, and so has no proxy. It
  can start any program outside its sandbox (spec 03).

**Built, and accepted on 2026-12-23.** The callers it takes that other apps refuse are listed in
[app-lifetime.md](app-lifetime.md), section 4.

**It could land first and alone.** It touches `flatpak_info_of` and one fact read at the start, shares
nothing with the rest, and lets the image turn `PrivateTmp` on. T657 does not wait for it: it gives each
app a temporary folder of its own by `TMPDIR`. It changes how a caller is
judged, so both outside readers read it.

## The code

One page. Everything outside a sandbox stays as it is.

**One fact, read once in `claim`:** where we run. Our own root holds `/.flatpak-info`, or it does not,
or it could not be read. Only the first turns the new rule on. In the other two, today's rules hold,
and they refuse whoever they cannot read.

| | Outside | In a sandbox |
| --- | --- | --- |
| Before the name is asked for | nothing | our file is written |
| Who is a caller? | user, control group and root, through the bus | is its unique name listed? |
| Who is the owner? | the same, and the app's unit | is its unique name listed? |
| Questions to the bus about them | one for each | **none** |
| Key of the rate | the control group | the unique name |

**Where it goes:**

- `kit/crates/core/src/launch.rs`, plain functions: the app's id in the text of `/.flatpak-info`;
  whether a text is a unique name; two new kinds of `Read`, `Copy` and `NotListed`; the refusal
  `NotACopy`, for a caller and for an owner.
- `kit/crates/core/src/copies.rs`, new, where the workflow runs its unit tests: the folder. It lists us, looks a name up, removes our
  file, and removes old ones.
- `bus.rs`: `claim` reads the fact and lists us; `Application::read` and `forward` ask the folder in a
  sandbox, and `caller_of` outside; the serving thread's end removes the file.

**What the design left open, and how it is settled:**

1. **The path is fixed:** `/run/user/<uid>/app/<id>`, never from `XDG_RUNTIME_DIR`. It must be there
   already. We make only `launch-1/<the bus's id>` under it, mode 700. A sub-sandbox has no such folder,
   and one made by us would list nobody. The folder is opened once, by descriptor, and each part from
   `<id>` on without following a link. (`app` itself is a link of Flatpak's own.) `<id>` and both of ours
   must be the person's own and closed to others, or the start counts as one that cannot list itself.
2. **The look goes through the open folder** (`fstatat`, links not followed), and wants a plain file of
   our user. A unique name is checked to be `:`, digits, `.`, digits before it is used as a file's name.
   So no sender can name a path.
3. **What is remembered:** `Copy`, as allowed, and `NotListed`, as refused. A look that failed for any
   other reason than "no such file" is `Unreadable`: refused as `UnknownCaller`, and asked again after a
   second. No look counts against `Questions`.
4. **The second connection to the bus is not opened in a sandbox,** nor its process descriptors asked
   for: nothing there uses them. `GetId` is the one question added. The bus library sends one question
   at a time, so it is a trip of its own; the connection not made pays for it. Measured without
   Flatpak's proxy (aarch64, the middle of 7 starts each): the claim takes 0.34 ms with the rule and
   0.33 ms without it. Behind the proxy it is for the image's test (check 16).
5. **At the owner's end** the name is let go first, and the file removed after. The other way round, a
   second copy would meet an owner that is not listed. If the bus does not confirm that the name is
   gone, the connection is closed before the file goes.
6. **The file belongs to the claim, not to the call.** It goes on every way out that does not own the
   name, and stays when the start becomes the app: an owner that answers `Ending` sends the second copy
   back to ask for the name, and it may then get it. An app that hung and comes
   back later then refuses that call. It is the same today outside: the caller has gone, so it cannot
   be read.
7. **An owner that is not listed** is asked about again every 50 ms for 1 s, as one that is ending is.
   Then the start ends with 1 and a line of its own.
8. **Files left by a crash** are removed once, by the owner of the name, after its first frame, out of at
   most 1,000 looked at. A file goes only if its lock can be had, so a living copy's never does. No clock
   is asked: neither a suspend nor a clock that is set counts for anything. What is left over waits for
   the next owner, and lists nobody.
   - **Between making the file and locking it,** a removal can take it away. So after the lock, a start
     looks that the name still leads to this very file (device and inode), and else makes it again, 20
     times at most.
   - The file must not be there before (`O_EXCL`). One that is there is not ours: it is left alone, and
     the start counts as one that cannot list itself.
9. **A start that cannot list itself says so once in the log,** with the cause and no path. It still asks
   for the app's name, because a start by the bus must own it. **With the name free it runs,** and takes no
   launch. **With the name held it ends** with 1 and a line of its own, and hands nothing over.
10. **The folder stays the one that was opened.** Nothing of ours removes it. If something else removed
   `launch-1` under a running app, its later copies would be refused until it ends.
11. **The launch goes to the unique name that was looked up.** The stand-in did the same through
   Flatpak's proxy. `forward` holds it in one variable from
   the look to the call; check 5 breaks that on purpose.

**How the checks are seen to fail,** each time by one line changed:

- the look answers "listed" for everyone: checks 3 and 4 fail;
- the look answers "not listed" for everyone, which is how an installed app behaves today: 1 and 2 fail;
- the launch is sent to the app's name: 5 fails;
- files left are never removed, or are removed without their lock: 7 fails;
- a start that is not listed takes launches all the same: 8 fails;
- the count of one caller, or of all, is not looked at: the bursts over them fail;
- the id is not compared, or the folder's mode: 8 fails;
- all copies share one key of the rate: the dozen clicks in a second fail;
- a second start removes its file when it is answered `Ending`: the start after it is not forwarded;
- the new rule is on outside a sandbox too: 9 fails.

## Checks

Each is seen to fail first. A refusal passes on today's code, where everything is refused, so those
are first run with the rule replaced by "take every caller".

**In the unit tests:** the rule as a plain function, over where we run, whether the name is listed,
and each side.

**In the workflow:** two starts of the fixture, told by a hook of the checks' build that they are in a
sandbox. The container lets no process make a user namespace (seen on 2026-12-23), so neither Flatpak
nor a sandbox of our own can run there. The hook, `KIT_TEST_ROOT`, names a folder that stands for `/`
in the two paths we read: `/.flatpak-info` and `/run/user/<uid>/app/<id>`. The rest is the real code on
a real bus. What the hook cannot show is that other apps do not see the folder: that was measured with
Flatpak, and the image's checks hold it.

1. A second start: forwarded, status 0, one process. An open too. Six opens across the app's end: each
   comes once.
2. Two starts at once, each time in a new folder: one owner, one forwarded, and only the owner listed
   after.
3. A caller that is not listed; one listed in another app's folder; one listed under another bus's id.
4. The name held by a program that is not listed: nothing sent. The holder records what it gets.
5. The owner replaced between the look and the call: whoever took the name gets nothing, neither of a
   click nor of a file with its token.
6. An owner that does not answer: status 1, no second process.
7. An owner killed: its file stays, the next start owns the name and then removes the file. The file of a
   living copy stays, with a date a day old.
8. No folder, or one open to others; an id in `/.flatpak-info` that is not the declared one. A listed
   caller is refused too.
9. Outside a sandbox: a caller that cannot be read is still refused. This guards the old rule.
10. With a private `/tmp`: an ordinary program is taken, one in a Flatpak's scope is refused.

**On the image, in a virtual machine** (the base system's test, T245):

11. The test app started twice from its entry: one window, and the second start ends with 0.
12. A file opened with it while it is open, from Home and from outside what it may read.
13. Another test app, granted the name for the test: refused. The prefix pair: refused.
14. The app updated while open: the open one comes forward.
15. The folder as described here, under the image's patches and ceiling.
16. The time a start's claim takes behind Flatpak's proxy: `KIT_TRACE_LAUNCH=1` writes it to the app's log
    (`"what":"claimed"`, and `"what":"listed"` for the rule's part). Without the proxy it is 0.34 ms.
17. **The sandbox is told from the app's own root.** The workflow's checks name another folder, so the real
    look at `/.flatpak-info` never ran in them. On the image, `"what":"listed","is_listed":true` in the app's
    log shows it.
18. **A call to a unique name goes through the proxy,** and which error the proxy gives when the owner has
    just let the name go. `ServiceUnknown` and `NameHasNoOwner` have the second start ask for the name
    again; any other has it give up. The error is in its log (`"what":"retry","after":…`) or in its last
    line.
19. **A lock taken in one sandbox is seen in another:** with a second copy running, `"what":"left-files"` in
    the owner's log does not count its file, and the file is still there.

**Only on the lab machine,** which is the base system's to run: the time from the click to the window
in front, on real hardware and a real display. The window coming forward needs T511 as well.

## Order

1. The private `/tmp` change, alone.
2. The rule for sandboxes, with the checks above, read by both outside readers.
3. The image test, then T511's token on the window.

## Answered by the base system's coordinator, 2026-12-23

1. **The folder is never granted.** Today the ceiling gives an app nothing under `xdg-run`. It becomes a
   fixed refusal too: not even a grant file can name `xdg-run/app` or a folder under it.
2. **A Flatpak that gets no scope of its own will not start** on our image. That is a patch of the base
   system's, still to be made. The private `/tmp` change does not have to wait for it.
3. **Ids that begin another's:** Flatpak refuses an id of fewer than three parts, so nothing can begin
   an id of exactly three, such as `com.rougeos.Files`. The packaging step is to hold our own ids to
   three. For other authors' longer ids it is a rule for the store, later.

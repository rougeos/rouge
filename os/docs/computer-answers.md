# What the computer itself remembers

The computer keeps four answers of its own: its language, its keyboard, its time zone and its name. The setup screen asks for them before anybody has an account; Settings changes them later; the sign-in screen needs the first two before any account is open. Task T863, stage 1.

A person's own language and keyboard are on their account, not here (D111), and win once that person is chosen on the sign-in screen. There is one time zone, the computer's: a person has none of their own ([D421](../../decisions/D421-the-computer-keeps-its-language-keyboard-and-time-zone.md)).

### A person's own

They are fields of the account (spec [26](../../specs/26-account-service.md), section 6.9), and hold from the person's next sign-in, by whatever way:

- **Language:** `LANG` in the whole session, the person's service manager and all it starts included. It is the person's own; else what `kept` has for the computer, read at that moment; else the image's `en_US.UTF-8`. We never set `LANGUAGE`.
- **Keyboard:** `/run/rouge/keyboard/<uid>.json`, `{"layout": "ch", "variant": "fr"}`, there before the sign-in. The desktop watches it. No file: the computer's.

## Where they are kept

In the machine area, in `/var/lib/rouge/area/shared/computer/`, which is root's alone. systemd's own services write them:

| Answer | Set and read through | File |
| --- | --- | --- |
| Language | `org.freedesktop.locale1`, `SetLocale` | `locale.conf` |
| Keyboard | `org.freedesktop.locale1`, `SetX11Keyboard` | `vconsole.conf` |
| Time zone | `org.freedesktop.timedate1`, `SetTimezone` | `localtime`, a link |
| Name | `org.freedesktop.hostname1`, `SetStaticHostname` | `hostname` |

`/etc` is new at every start, so a drop-in for each service (`50-rouge-computer.conf`) names the folder instead. Reading needs no right. Setting asks for an administrator, as before.

**A computer that was never named** is `rouge-` and four hex digits, such as `rouge-d60f`: systemd fills each `?` of `rouge-????` from a hash of the machine ID, so the name is the same after every start and holds nothing of the person or the device (T1946). The image says it twice: `DEFAULT_HOSTNAME` in `os-release`, which hostnamed answers with (`DefaultHostname`, and the name once a set one is taken back), and `/etc/hostname`, without which the computer would be named anew at every start (the initramfs's systemd names it from a random ID before the machine's is there, and the system keeps a name it finds). The ID comes from the TPM, so the same computer installed again has the same name until its TPM is cleared; with no TPM it is made at the first start and kept, so a new installation has a new name. In a start where an expected TPM does not answer, the name is another for that start. Nothing checks the network for a computer that already has the name: four digits are 65,536 names.

## What our program does

`rouge-computer.service` runs `/usr/libexec/rouge/computer` once the area is open, and again when the folder changes. It:

- moves a bad file aside as `NAME.refused` and names it in the journal: one that is empty, over 4 KiB, a link or a folder where a file is meant, or that names a language, layout or zone this image does not have. Each answer is on its own: a bad file, a full disk or a read error with one leaves the others checked and in use;
- keeps a copy of each good answer in `kept/`, and puts it back when the file itself turns out bad. hostnamed does not write a new name through to the disk, so a power cut can leave the file empty with the old name gone. The two change places in one step, so the file's name is never missing: a missing one means that the answer was taken back, and the copy goes too. A question counts as not answered only when there is no good copy either;
- writes the good files through to the disk;
- points `/etc/localtime` at the zone, and gives the running system the name;
- writes the list of answered questions, with what is kept for each;
- says whether the screen reader was last on (below);
- writes the language once more, alone, for the sign-in screen's unit: `LANG=fr_CH.UTF-8` in `/run/rouge-computer/language.env`. This file is ours and no interface for apps, which read the list. It is there only while the computer has a language of its own. The screen reads it when it starts, so a change made while it is up shows the next time it comes.

The three services wait for it at a start, so they never read a file it has not checked.

**How a change starts it.** `rouge-computer.path` watches the folder and starts `rouge-computer-changed.service`, which does nothing and ends at once; its end starts the program.

- A path unit does not watch while what it started runs, and does not ask later what it missed. With the program in that place, a change that came while it ended was applied only at the next one or the next start (seen once in CA1, 2026-12-26).
- `rouge-computer-changed.service` never runs beside the program, so a change that comes during a run gives one more run after it.
- systemd puts the watch back before it starts the next program (261.5: the first at normal priority, the second from the run queue, the lowest). So whatever came while the watch was off for this is in the folder when the program looks, however slow the machine is. A reload of systemd is another matter ("What to know").
- The end of localed, timedated and hostnamed starts `rouge-computer-changed.service` too, about half a minute after the last call to each: one more look, for a change that the watch did not see. The program uses none of the three, so this does not go round.
- What the program writes in the folder starts it again too, so it writes there only to put an answer right. Everything unfinished is in `kept/`, which is not watched.

**What it runs as:** root, because the folder, `/etc` and the running name belong to root. It has no capability, no network and no device, and may write in those three places only.

## Which questions are answered

`/run/rouge-computer/answered.json`, for example:

```json
{"answered": ["language", "keyboard", "timeZone", "name"],
 "kept": {"language": "fr_CH.UTF-8", "keyboard": {"layout": "ch", "variant": "fr"},
          "timeZone": "Europe/Zurich", "name": "marie-laptop"},
 "looked": 81234567}
```

- `kept` has one value for each word in `answered`, and no other. It is what our program read from the area's files, checked and wrote through to the disk; never what a service says.
- The language is `LANG` alone. The keyboard is as localed has it, lists too (`us,ch` with `,fr`), and `variant` is always there: `""` when there is none.
- `looked` is when the reading that the list comes from began, in microseconds of `CLOCK_MONOTONIC`. The list is written anew after every reading, also when nothing else in it changed.
- Do not ask the services whether a question was answered: with nothing chosen timedated says `UTC`. localed then names no language; the computer runs in `en_US.UTF-8`.
- Anyone may read the list (mode 0644): the values are public through the services too.
- **No file means "not known"**, for example when the machine area did not open. It never means "nothing answered".
- After a change, the list follows within about half a second, when only a value changed too. It is a new file each time, put in the old one's place: watch the folder, or open it again.
- An answer whose file cannot be read just now is not in the list either, and has no value.

**To know that a choice was kept**, a first answer or a later one alike:

1. Send nothing only if the service **and** `kept` both have the wanted value already and no earlier change is open. It is kept, and a service that is given the value it has writes nothing, so no new reading would follow. The two can differ: after a change to B that could not be written, the disk holds A while the service says B, and choosing A then has to be sent once.
2. Otherwise note the time, send one change and wait for its answer.
3. **Kept:** `kept` has the wanted value, and `looked` is later than the noted time. As a rule this comes within half a second.
4. About three seconds after the answer, without that:
   - **Not kept:** `looked` is later than the noted time, with another value in `kept`. That one holds.
   - **Not known:** there is no later reading, or no list that can be read.

- **For UTC, offer and send `Etc/UTC`**, which `ListTimezones` has too. The bare name `UTC` is what timedated says with nothing chosen, so on a new computer it says yes to it and writes nothing.
- **The yes of a service proves nothing**, for a keyboard above all: localed says it also when it could not write the file.
- **Compare `looked` with a time taken in the same start of the computer**, never with a saved one: the clock begins again at each start.
- **One change at a time**, the next only once the last has settled. A change whose answer timed out (the permission check can be slow) may still take effect, even after a later one. It stays unconfirmed until it settles, or until its service (`org.freedesktop.locale1`, `timedate1` or `hostname1`) has lost its owner on the bus.
- **After an answer that never came** (T1820): the permission check is all that can hold a change back, and it ends after 25 seconds at the most, then with a refusal. So nothing of an earlier time can still come once the service has no owner on the bus, or 27 seconds after the change was sent. A program that has just started asks once whether there is an owner (`NameHasOwner`); to wait for the end it listens for `NameOwnerChanged` and neither calls the service nor reads its properties, which would keep it alive. A person's new choice need not wait: it is sent at once, and it is kept for good when `kept` still has it after that time. Read in the source of systemd 261.5.
- **Trying the same value again** after it was not kept counts only once the service has lost its owner, about half a minute after the last call to it. Until then localed and hostnamed may say yes to it without writing it, even when the disk has room again, and the outcome is "not known" (seen with localed 259; 261.5 and hostnamed read in the source).
- **By hand or in a test**, without waiting by the clock: restart `rouge-computer.service`, wait for the job's end, and read the list. Restart and not start: a start would join a run that may already have had its last look.

## Whether the screen reader was last on

One yes or no of the computer's own (T2712), so that the sign-in screen speaks by itself after a restart. Only the last word counts, whoever said it. No name or time is kept with it, and nothing is said when a session starts or ends.

**To say it,** at the moment of the press.

| Who | Socket | Line |
| --- | --- | --- |
| The sign-in screen's compositor | `/run/rouge/greet`, a connection of its own | `{"op":"reader","on":B}` |
| First setup | `/run/rouge/first-account`, a connection of its own | `{"op":"reader","on":B}` |
| The compositor of a person's session | `/run/rouge/accounts-reader`, one connection that stays | `{"op":"reader","on":B,"number":N}` |

On the first two the answer is `{"answer":"done"}`, or `{"answer":"unavailable","reason":R}`. There the next word is sent only after the answer to the last: each has its own connection, and nothing else orders them. A word that arrives after its sender's session has ended is neither taken nor answered.

**A session's socket** admits what the password check's admits: the leader of a session of our sign-in. It is its own so that no word stands in front of a password or behind one. It says `{"say":"ready"}` first, then answers each word with its number (`os/accounts/reader-examples.jsonl`):

- `{"answer":"done","number":N}`.
- `{"answer":"old","number":N}`: N is not above the last one on this connection; nothing changed. Numbers begin anywhere.
- `{"answer":"unavailable","reason":R,"number":N}`: `session` (it is ending), `account` (signing out, being changed or removed) or `error` (not kept).

Any other line is answered `request` and ends the connection. A session has one connection: a new one takes the old one's place. The whole lines that are there on the old one, up to 16 KiB, are taken without an answer (so are those of a caller that has closed), it is closed, and only then the new one says `ready`.

**A refused word** is said again with a new, higher number, never the same one.

**Between two sessions** the order is the one in which the service takes the words. Presses of two sessions within the same few milliseconds have no order.

Which session is in front is not asked. The word is sent at a press and at nothing else, and only the person in front can press, so one that arrives late from a session that has just left the front is still the last press. The word is the computer's, not a person's: the last one taken counts. No app and no other program can say it: none of them is let onto these sockets.

**Kept** by the account service in `screen-reader` in the folder above: there for yes, written whole, synced and renamed; removed for no. The same word again writes nothing.

**Read** in `/run/rouge-computer/screen-reader`, which our program writes: `on` and a line end, or no file. Anything else there, no file and a file that cannot be read all mean off. The program has run before the sign-in screen starts; with a machine area that did not open there is no file. Anyone may read it (0644): it holds no name, and the sign-in screen says aloud to whoever is there what it says. A sandboxed app has a `/run` of its own.

## What the image can offer

No service lists languages or layouts, so a program reads the image:

- **Languages:** the folders of `/usr/lib/locale`, or `localectl list-locales`, which reads the same. Use those whose character set is UTF-8. A folder's name does not say: `hi_IN.UTF-8` is in `hi_IN`. Names to show come from the framework (`Intl.DisplayNames`).
- **Keyboards:** `/usr/share/X11/xkb/rules/evdev.xml`. It has each layout and variant with an English name, its countries and its languages, so a layout can be proposed from the language. `localectl list-x11-keymap-layouts` and `list-x11-keymap-variants` give the bare names. Translated names are in `xkeyboard-config-2.mo` of each language under `/usr/share/locale`.
- **Time zones:** `ListTimezones` on `org.freedesktop.timedate1`. `/usr/share/zoneinfo/zone1970.tab` has their countries and places.

**The image has every language the C library knows** (counted on the aarch64 development image, 2026-12-23): 500 entries, 326 of them UTF-8, in 211 languages, 233 MB in all. The other 174 use older character sets and take 24 MB. Beyond English, French adds almost nothing, German 0.4 MB, Spanish 2.6, Japanese 1.1, Korean 1.4 and Chinese 3.2. This is what programs need to sort, count and write dates in a language; whether our own apps are translated is another matter.

**The regions of the first release's languages** ([D262](../../decisions/D262-the-languages-of-the-first-release.md)) are all there: German in Austria and Switzerland, French in Canada, Spanish in Latin America, Portuguese in Portugal and so on. freedesktop-sdk leaves out two by mistake, Spanish in Ecuador and English in the Seychelles; `rouge/locales-left-out.bst` adds them (T172). `os/tests/languages-guest.sh` asks for each region in every image.

## What to know

- **With an area that does not open**, the services answer as the image does, and localed names no language. A new language, time zone or name is refused with an error.
- **For whoever draws Settings: do not trust the yes to a new keyboard.** localed says yes even when it could not write the file, and then repeats the new layout when it is asked, so reading it back there proves nothing. The layout is kept once `kept.keyboard` in the list has it, layout and variant. A second layout that could not be written over a first one, on a full area, leaves the first one there; localed goes on naming the second until it ends for lack of work. How to tell is above, under "To know that a choice was kept".
- **The text console keeps the US layout.** systemd sets it from `/etc/vconsole.conf`, before the area is open.
- **A network is told the computer's own name, or none.** NetworkManager starts once the name has been checked (`os/files/network/50-rouge-network.conf`, T897), and gives a network only a name that somebody chose. A name changed later is told at the next connection.
- **A change made while systemd reloads its units** (`systemctl daemon-reload`) is not seen at once: systemd takes the watch off and puts a new one on. It is in its file, and is applied and in the list once the service that wrote it has ended, about half a minute after the last call to it. Until then the outcome is "not known". Measured on systemd 259: 50 of 50 not seen during a reload, none of 170 that came just before one. localed asks for a reload after each new language, and answers only once it is over, so whoever sends one change at a time does not meet that one.
- **A change made while the computer shuts down** is not applied any more. It is in its file all the same, and the next start checks and applies it.
- **A change made in the second before a power cut may be lost:** hostnamed says yes before the name is on the disk. The one before it holds.
- **The three services start even if our check failed.** That is meant: a computer whose check fails still has its name and its language.
- **On a full disk** a bad file stays where it is when the last good copy cannot be written beside it. It does not count as answered, and the copy is tried again at the next change or start.
- **A refused name stays the running one until the restart**, when there is no good copy: hostnamed gave it to the system itself.
- **`LC_` lines:** Settings writes `LANG` alone. Lines an administrator added to `locale.conf` are checked like it.
- **When the machine area is closed before a shutdown** (the tests do it), our service, its watch and systemd's three services end first, so that nothing holds it open. A change made while it is closed is refused, but for the keyboard. The service that was asked then goes on refusing until it ends for lack of work, even when the area is open again.
- **A name with spaces** ("Marie's laptop", hostnamed's pretty name) is not kept yet.

Tests: `os/tests/test_computer.py`, and CA1 to CA4 in `os/tests/integrity.py`.

# The microphone stays shut until the person says yes

An app in a sandbox gets nothing from the microphone until the person allowed it to that app (task T2299; [D443](../../../decisions/D443-what-the-first-dialog-asks.md), [D450](../../../decisions/D450-a-package-names-the-microphone-in-a-section-of-ours.md)). The sound permission of its package gives it the sound server, as before: playing never needs a yes.

In the TEST/dev image only (`os/files/product-absent`). The sound server's next version, 1.6.12, comes first: `os/tools/product-absent image` refuses a product image that has the rule with an older one.

**It needs the desktop's dialog,** which listens only when the image's ceiling has an `ask` line ([os/docs/flatpak-ceiling.md](../../docs/flatpak-ceiling.md)). In an image without one an app would hear silence, and nobody would be asked: G39 is red there.

## What an app gets

| The person's answer | The app sees | It records |
| --- | --- | --- |
| None yet, or a no in the first dialog | one microphone, "Microphone", also where the computer has none | silence, and the question comes after 300 ms. With the yes the same recording goes on with the real one |
| Yes | the microphones. "Microphone" too on a connection that had it, until that ends | the microphone it asks for, and the usual one for "Microphone". A recording that waits where the computer has none gets the first that comes |
| No, as the last word | none | nothing |
| It cannot be read | none | nothing |

- **What the computer plays is not given,** whatever the answer ([D452](../../../decisions/D452-the-microphone-does-not-give-what-the-computer-plays.md)), nor what another program plays or records. An app that asks for it hears silence, and nobody is asked. It is given a source called "Silence", which only the connection that asked sees, from then on.
- **A no while an app records** ends the sound at once: the last of it was measured 2 to 60 ms after the no is kept. The test allows 1 second, for a busy machine, and writes down what it was. A recording that asks not to be moved ends with it, also one that only heard silence so far.
- **A device that also plays** (`Audio/Duplex`, some headsets) stays in every app's list, so that playing works. It gives its microphone as any other does.
- **A filter counts as what it takes:** as a microphone when one of its inputs has one.
- **Programs outside a sandbox** are not held: the desktop's, a dev environment's. They do not see the silent microphone. For that a program on the usual sound socket waits until the session manager looked at it, about 5 ms: without that nearly half of all listings had it.
- **An app is known by the id that the sound server reads from its sandbox.** One that cannot be named gets no microphone, and neither does a recording whose program is not known yet.

It is held in three places: what an app sees, where its recording goes, and every link that there is. A link from a microphone to an app without a yes is taken down, whoever made it and whatever the recording asks for. So is one from what the computer plays, also when the person made it by hand in a sound tool (one exception is under [Known limits](#known-limits)).

**What has to stay true:** the rule holds for what the sound server itself offers, and no program may load a module into it ([`os/files/sound/50-rouge-sound.conf`](../sound/50-rouge-sound.conf), test G24); whoever changes that file keeps this.

Why silence and not an error:

- **For the microphone:** most apps look for one once, at their start or as a call begins, and give up on an error. Tried with six real apps, an app that heard silence had sound at the yes, without a restart. For that a connection that had "Microphone" keeps it with the yes: Firefox ends a recording whose source goes from the list. With a no it goes.
- **For what the computer plays:** Firefox opens one stream for both ways. With an error a page loses its own playing too. After a no that is no rare case: what the speakers play is then the only source that Firefox lists, so a page that asks for a microphone is given it. With silence the page plays on.
- **"Silence" is shown only to the connection that asked:** when every app saw it, Chromium took it for a microphone after a no, and reported a fault where it otherwise says that there is none. Nor can it be hidden from the app that is given it: the sound server never answers a recording from a source that it does not list, and the app waits for good.

## The parts

| File | What it does |
| --- | --- |
| `rouge-microphone.lua` | the rule, in the session manager (WirePlumber): what each app sees, and where each recording goes |
| `rouge-local-call.c` | a plugin for it: speaks with a service over its socket |
| `60-rouge-microphone.conf` | starts both, as required: without the rule there is no session manager, and so no sound |
| `60-rouge-stand-in.conf` | the silent microphone, and "Silence" |
| `60-rouge-apps-socket.conf`, `60-rouge-apps-socket.socket.conf` | a sound socket for sandboxed apps, `pulse/apps`. Our Flatpak hands it in (patch 0010) |

**The number of the silent microphone** (`priority.session`, 1605) has two sides. An app that cannot see the usual microphone is given the source with the highest number, and what the speakers play counts as a source, with up to 1600: below that an app would be given the speakers. Microphones begin at about 1616: above that the session manager would choose the silent one for programs outside a sandbox. Should it choose it all the same, the rule takes the best of the others, or none.

The rule asks two services:

- **`rouge-answers`** ([os/services/answers](../../services/answers/README.md)), for all answers of the person at once: at the start, and again when the person's file in `/run/rouge/answers` says that something changed. A recording waits for no call.
- **`rouge-permissions`** ([os/services/permissions](../../services/permissions/README.md)), which it tells of each program that records from a microphone, on one connection. That service puts the question and has the list for the sign on the screen. It gets a number, the app's id, the state, and for a program outside a sandbox the name that it gives itself. It says nothing back. `open` is told when a link from a microphone is there, never before. All recordings of a program are told as one, open if one of them is: so no number of them fills the list. One that a no refused is told once, and that service keeps it for ten seconds.

## Why a plugin in C

WirePlumber's scripts cannot open a socket. The other way was a program of ours in Rust that reads the answers and writes them into PipeWire as metadata, which scripts can read.

- **When that program is gone,** its metadata goes with it, and every app loses the microphone in the middle of a call. If the data were made to outlive it, an old yes would stand after a no, with nobody there to take it back. The plugin is in the one process that decides: there is no third one to fail.
- **Who else could write there:** any program of the person's that reaches PipeWire with all rights. `rouge-answers`' reply comes from a socket that only the system's service can open.

The plugin is small, and knows nothing of answers or microphones. It opens a connection, sends texts, and hands over what comes back. Everything is bounded: 1 MiB each way, a time for a call that has an end, and 5 seconds in which the other side has to take some of what is sent. It waits in the main loop alone, so a service that is silent holds nothing up.

## When a service fails

| What happens | Then |
| --- | --- |
| `rouge-answers` is silent or gone, and no change was announced | what was read counts on: an app with a yes keeps its microphone. Read again after 1 second, then 2, 4, and so on up to a minute |
| It announced a change (the person's file is another one, or gone, as when the service starts again), and does not say which within 2 seconds | no app has the microphone, until it is read. The 2 seconds count from the first change, also when another one comes meanwhile |
| It answers with an error, or with something that cannot be understood | the same. Nothing that it says ends the session manager |
| Its changes cannot be seen: the folder is not there | the same, from the start. Tried again after 1 second, then 2, 4, and so on up to a minute |
| A change is kept, and no word of it comes | a new recording of an app without a yes has the answers read once more, at most once a second: a yes that was missed counts then, without a new sign-in. An app with its yes costs no read, so a no that was missed counts only once another change or such a recording comes |
| `rouge-permissions` is gone | nobody is asked, and the sign knows nothing. An app with a yes records. It is called again in the same way, and told of everything |

Playing goes on in every case, and so does every program outside a sandbox.

The folder of the changes is made by the base when the computer starts, and neither the service nor the base ever replaces it (`os/files/answers-rights`): so one watch on it holds for as long as the rule runs.

**The rule is a required part:** without it there is no session manager, and so no sound. The script, the plugin and the sound server come in one image, so a rule that does not load is a fault of our build, and G39 finds it. Nothing outside the image can keep it from loading: a service, its socket or its folder that is missing only shuts the microphone. G39 starts the sound servers with both services masked, and an app plays.

## Known limits

- With today's sound server (1.6.11) an app that begins to record after a no hears silence, where it should get an error, and is not told of as `refused`.
- With an answer that is a yes, an app that asks for another program's stream may get the microphone instead.
- A link that somebody makes by hand to an app is there until the rule sees it, a few milliseconds.
- The rule looks at the device that a link comes from, not at its connectors. Where one device plays and records and also gives back what it plays, a link that the person makes by hand from there to an app with a yes stays.
- Some apps look at the microphones only once: after a no that Settings turned into a yes, Mumble has to be started again, and a web page has to ask again.
- An answer goes when the app is removed through the App Store's service, and at the first start of a new install once the first dialog is on. Until then an app that is removed and installed again on the command line keeps its answer.
- A program outside a sandbox that speaks with PipeWire itself (`pw-dump`, `pw-cli`) may see the two silent sources in the first moment after it connects, and always sees their ports. No app has that way in.
- It holds the sound server's way in. A program that opens a sound device itself is not held: no sandboxed app gets one (patch 0010).

## Tests

G39 (`os/tests/microphone-guest.py`), in the machine of G3 beside G24 and G32, with both real services, our Flatpak and a made-up microphone. Its other part, `os/tests/microphone-orders.lua`, runs the rule itself and its plugin with made-up events.

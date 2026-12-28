# The microphone stays shut until the person says yes

An app in a sandbox gets nothing from the microphone until the person allowed it to that app (task T2299; [D443](../../../decisions/D443-what-the-first-dialog-asks.md), [D450](../../../decisions/D450-a-package-names-the-microphone-in-a-section-of-ours.md)). The sound permission of its package gives it the sound server, as before: playing never needs a yes.

In the TEST/dev image only (`os/files/product-absent`). The sound server's next version, 1.6.12, comes first: `os/tools/product-absent image` refuses a product image that has the rule with an older one.

## What an app gets

| The person's answer | The app sees | It records |
| --- | --- | --- |
| None yet, or a no in the first dialog | one microphone, "Microphone" | silence, and the question comes after 300 ms. With the yes the same recording goes on with the real one |
| Yes | the microphones | what it asks for |
| No, as the last word | none | nothing |
| It cannot be read | none | nothing |

- **What the computer plays is not given,** whatever the answer ([D452](../../../decisions/D452-the-microphone-does-not-give-what-the-computer-plays.md)), nor what another program plays or records. An app that asks for it hears silence, and nobody is asked.
- **A no while an app records** ends the sound within 60 ms.
- **Programs outside a sandbox** are not held: the desktop's, a dev environment's. They do not see the silent microphone. For that a program on the usual sound socket waits until the session manager looked at it, about 5 ms: without that nearly half of all listings had it.
- **An app is known by the id that the sound server reads from its sandbox.** One that cannot be named gets no microphone.

Why silence and not an error: most apps look for a microphone once, at their start or as a call begins, and give up on an error. Tried with six real apps, an app that heard silence had sound at the yes, without a restart.

## The parts

| File | What it does |
| --- | --- |
| `rouge-microphone.lua` | the rule, in the session manager (WirePlumber): what each app sees, and where each recording goes |
| `rouge-local-call.c` | a plugin for it: speaks with a service over its socket |
| `60-rouge-microphone.conf` | starts both, as required: without the rule there is no session manager, and so no sound |
| `60-rouge-stand-in.conf` | the silent microphone |
| `60-rouge-apps-socket.conf`, `60-rouge-apps-socket.socket.conf` | a sound socket for sandboxed apps, `pulse/apps`. Our Flatpak hands it in (patch 0010) |

The rule asks two services:

- **`rouge-answers`** ([os/services/answers](../../services/answers/README.md)), for all answers of the person at once: at the start, and again when the person's file in `/run/rouge/answers` says that something changed. A recording waits for no call.
- **`rouge-permissions`** ([os/services/permissions](../../services/permissions/README.md)), which it tells of each recording from a microphone, on one connection. That service puts the question and has the list for the sign on the screen. It gets the recording's number, the app's id, its state, and for a program outside a sandbox the name that it gives itself. It says nothing back.

## Why a plugin in C

WirePlumber's scripts cannot open a socket. The other way was a program of ours in Rust that reads the answers and writes them into PipeWire as metadata, which scripts can read.

- **When that program is gone,** its metadata goes with it, and every app loses the microphone in the middle of a call. If the data were made to outlive it, an old yes would stand after a no, with nobody there to take it back. The plugin is in the one process that decides: there is no third one to fail.
- **Who else could write there:** any program of the person's that reaches PipeWire with all rights. `rouge-answers`' reply comes from a socket that only the system's service can open.

The plugin is small, and knows nothing of answers or microphones. It opens a connection, sends texts, and hands over what comes back. Everything is bounded: 1 MiB each way, and a time for the whole call. It waits in the main loop alone, so a service that is silent holds nothing up.

## When a service fails

| What happens | Then |
| --- | --- |
| `rouge-answers` is silent or gone, and no change was announced | what was read counts on: an app with a yes keeps its microphone. Read again after 1 second, then 2, 4, and so on up to a minute |
| It announced a change, and does not say which within 2 seconds | no app has the microphone, until it is read |
| It answers with an error, or with something that cannot be understood | the same |
| `rouge-permissions` is gone | nobody is asked, and the sign knows nothing. An app with a yes records. It is called again in the same way, and told of everything |

Playing goes on in every case, and so does every program outside a sandbox.

## Known limits

- With today's sound server (1.6.11) an app that begins to record after a no is not told of as `refused`. It hears nothing, as it should.
- With an answer that is a yes, an app that asks for another program's stream may get the microphone instead.
- Some apps look at the microphones only once: after a no that Settings turned into a yes, Mumble has to be started again, and a web page has to ask again.
- An answer goes when the app is removed through the App Store's service, and at the first start of a new install once the first dialog is on. Until then an app that is removed and installed again on the command line keeps its answer.
- A program outside a sandbox that speaks with PipeWire itself (`pw-dump`, `pw-cli`) may see the silent microphone in the first moment after it connects, and always sees its two ports. No app has that way in.
- It holds the sound server's way in. A program that opens a sound device itself is not held: no sandboxed app gets one (patch 0010).

## Tests

G34 (`os/tests/microphone-guest.py`), in the machine of G3 beside G24 and G32, with both real services, our Flatpak and a made-up microphone.

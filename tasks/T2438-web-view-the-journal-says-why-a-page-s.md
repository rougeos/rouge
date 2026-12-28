---
id: T2438
title: Web view: the journal says why a page's process ended
status: in-progress
owner: t2418-web-door
area: kit
created: 2026-12-28
updated: 2026-12-28T17:25Z
parent: T2435
---

## Goal

When a page stops by itself, the web view shows that it stopped, but throws away the reason the engine gives for it.

The app's journal then says nothing. Nobody can tell later on a person's computer whether the page crashed, was ended for want of memory, or was killed.

The engine hands both a status and an error code to `on_render_process_terminated` in `kit/crates/web-cef/src/view.rs`. They go to the app's journal in one line, and nothing of the page does.

Asked for by the base system's coordinator on 2026-12-28, beside T2435.

## Done when

- [ ] When a page's process ends, the app's journal has one line with the engine's status and error code, and no address of the page
- [ ] Seen on Linux with a page's process ended by a check, for an end by itself and for a kill

## Log

- 2026-12-28T16:57Z started
- 2026-12-28T16:57Z assigned: t2418-web-door
- 2026-12-28T16:58Z Read: the engine program's error output is thrown away unless a trial switch is set, so a line printed there would not reach the journal. Proposed to kit-coordinator that the engine says it over the line and the app prints it; waiting before building. No other engine backend exists.
- 2026-12-28T16:58Z The brief's place does not work: the engine's error output is closed on purpose, so the engine says the reason over the line and the app prints it (go from kit-coordinator: closed list and a number, one line a stop, a bound of 20 a minute).
- 2026-12-28T17:17Z Widened with the base's finding in T2435: the engine's main program can end by itself soon after its first picture. First its own end goes to the journal, then a page's; and a trial that starts it many times is to show the cause.
- 2026-12-28T17:18Z Grown by kit-coordinator (T2435's finding): first the engine program's own end goes to the app's journal (signal or exit code, how long it ran), then the page's end; why 'the web engine is gone' is not in an image's journal; and hosted rounds to make the end happen.
- 2026-12-28T17:25Z Built on kit/t2438-page-ended (106f35671): a page's end said over the line and written by the app (20 a minute at most), and the engine program's own end written by its minder with signal or code and how long it ran. Found: kit-run unsets KIT_WEB_ENGINE_ERRORS, so DL7's engine errors went nowhere (told os-coordinator). Three hosted jobs started: checks on arm64, 40 starts on arm64 and x86_64.

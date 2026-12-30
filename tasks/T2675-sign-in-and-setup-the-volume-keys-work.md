---
id: T2675
title: Sign-in and setup: the volume keys work while the computer speaks
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T01:31Z
parent: T2603
---

## Goal

At the sign-in screen and in the setup of a new computer the computer can speak now, for a person who does not see the screen. The volume keys do nothing there yet.

They should work while the voice is on, and a person must not be able to make it so quiet that they no longer hear how to make it louder.

## Done when

- [ ] While the reader is on at the sign-in screen and in setup, the volume keys make the voice louder and quieter, and each press says the new figure
- [ ] It never goes below a level that can be heard, and the mute key does not silence the only way to use the computer
- [ ] With the reader off, and in a person's own session, the keys do what they did before
- [ ] Heard on a real computer (the lowest level is chosen there)

## Log

- 2026-12-30T00:48Z started
- 2026-12-30T00:52Z Volume keys built (volume.rs, stand-in wpctl step) and pushed to kit/t2675-voice-volume; hosted runs on both processors started.
- 2026-12-30T01:31Z First runs (gh-52650944585, gh-52650967081): unit 778 passed, clippy clean both ways, 22 neighbour steps 0 failed; the new step found the keys taken with the reader off, fixed. Added: stick's PIPEWIRE_RUNTIME_DIR, and a voice that is gone has its target ordered again (from the coordinator). New green and red runs started.

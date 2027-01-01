# Notes

Write and reopen notes in a local library. The app's tests are `test/notes.test.mjs`
(`yarn test` here).

## When text is saved

Typed text is held in memory and written to the library after 400 ms without a key, and at
the latest 2 s after the first key that waits (`src/heldEdits.ts`). The list and every
editor show it at once. It is written at once before another note is chosen or made,
before a search, a Retry or a Save a Copy, when the window loses the keyboard, when it is
closed, and when Notes or the session ends. A Quit with text waiting writes it and asks
nothing; it asks only when the write fails.

A crash, `kill -9` or a power cut can lose **at most what was typed in the last 2 s**.
After a power cut SQLite may also lose its newest commits, as before (`synchronous=NORMAL`,
[spec 10](../../specs/10-reactive-data.md#a-planned-update-and-an-abrupt-stop)).

A second window shows the same held text and may go on typing in it. Another program's
write to the same note does not replace text that waits: the write of it fails instead, and
Notes keeps it on screen to be saved as a copy.

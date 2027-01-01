#!/usr/bin/env node
// What `startFakeComputer` (testing.ts) puts in the helper's place: the computer's stand-in, or for
// the accent and the wallpaper, which setup asks on the same screens, their own.
await import(process.argv[2] === "appearance" || process.argv[2] === "wallpaper" ? "./fakeLookHelper.mjs" : "./fakeComputerHelper.mjs");

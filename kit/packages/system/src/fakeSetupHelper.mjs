#!/usr/bin/env node
// What `startFakeComputer` (testing.ts) puts in the helper's place: the computer's stand-in, or for
// the accent, the wallpaper and the screens' sizes their own.
await import(["appearance", "wallpaper", "display"].includes(process.argv[2]) ? "./fakeLookHelper.mjs" : "./fakeComputerHelper.mjs");

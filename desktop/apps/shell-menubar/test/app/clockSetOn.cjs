// For menubar.py, loaded with NODE_OPTIONS=--require, which reaches the thread of the app's JavaScript: the
// time of day is as many milliseconds on as the file CLOCK_SET_ON says now, while the timers run on as they
// were. So is a computer's after a sleep.
const { readFileSync } = require("node:fs");

const now = Date.now;
Date.now = () => now() + Number(readFileSync(process.env.CLOCK_SET_ON, "utf8"));

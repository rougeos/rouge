#!/usr/bin/env node
// A program in the place of `flatpak-spawn`, and of Flatpak's portal behind it: it starts the command
// it is given in a process that is no child of the caller's, with the caller's input and output, and
// ends with its status. The command is ended when nobody reads its output any more, which the helper sees
// to itself. A word before the options says what is different:
//
// - `refuse`: nothing is started;
// - `slow=NOTE`: the command starts late, as in a sandbox that takes its time, and the file NOTE is told
//   of each start and end;
// - `deaf`: the command does not end with its output, only by the signal that this program hands on;
// - `stubborn`: nor by that.
import { spawn } from "node:child_process";
import { appendFileSync } from "node:fs";
import { Socket } from "node:net";

const OPTIONS = ["--sandbox", "--no-network", "--directory=/"];

const [, self, first, ...rest] = process.argv;
if (first === "portal") {
  const how = rest.shift();
  if (how === "slow") await new Promise((done) => setTimeout(done, 300));
  const command = spawn(rest[0], rest.slice(1), { stdio: "inherit" });
  const end = () => command.kill("SIGKILL");
  // Node gives a child a socket for its output, so its other end can be seen to close.
  if (how === "slow" || how === "plain") new Socket({ fd: 1, readable: true }).on("error", end).on("close", end).resume();
  if (how !== "stubborn") process.on("message", end);
  command.once("exit", (status, signal) => {
    if (!process.connected) process.exit();
    process.send(signal ? 128 + 9 : status, () => process.exit());
  });
} else {
  const stop = (why) => {
    process.stderr.write(`flatpak-spawn: Portal call failed: ${why}\n`);
    process.exit(1);
  };
  const words = [first, ...rest];
  const [how, note] = words[0].startsWith("--") ? ["plain"] : words.shift().split("=");
  if (how === "refuse") stop("The name is not activatable");
  if (note) appendFileSync(note, "start\n");
  if (OPTIONS.some((option, i) => words[i] !== option)) stop(`not the options that make it safe: ${words.join(" ")}`);
  const portal = spawn(process.execPath, [self, "portal", how, ...words.slice(OPTIONS.length)], { detached: true, stdio: [0, 1, 2, "ipc"] });
  process.on("SIGTERM", () => portal.send("end"));
  portal.once("message", (status) => {
    if (note) appendFileSync(note, "end\n");
    process.exit(status);
  });
}

#!/usr/bin/env node
// A program in the place of `flatpak-spawn`, and of Flatpak's portal behind it: it starts the command
// it is given in a process that is no child of the caller's, with the caller's input and output, and
// ends with its status. The command is ended when this program is killed, as the portal does for
// `--watch-bus`, and when nobody reads its output any more, which the helper sees to itself. Words
// before the options say what goes wrong: `refuse`.
import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { Socket } from "node:net";

const OPTIONS = ["--sandbox", "--no-network", "--watch-bus", "--directory=/"];

const [, self, first, ...rest] = process.argv;
if (first === "portal") {
  const command = spawn(rest[0], rest.slice(1), { stdio: "inherit" });
  const end = () => command.kill("SIGKILL");
  process.once("disconnect", end);
  // Node gives a child a socket for its output, so its other end can be seen to close.
  new Socket({ fd: 1, readable: true }).on("error", end).on("close", end).resume();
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
  if (words[0] === "refuse") stop("The name is not activatable");
  if (OPTIONS.some((option, i) => words[i] !== option)) stop(`not the options that make it safe: ${words.join(" ")}`);
  const command = words.slice(OPTIONS.length);
  if (!existsSync(command[0])) stop("no such program");
  const portal = spawn(process.execPath, [self, "portal", ...command], { detached: true, stdio: [0, 1, 2, "ipc"] });
  portal.once("message", (status) => process.exit(status));
}

#!/usr/bin/env node
// A program in the place of `flatpak-spawn`, and of Flatpak's portal behind it: it starts the command
// it is given in a process that is no child of the caller's, with the caller's input and output, and
// ends with its status. The command is ended when nobody reads its output any more, which the helper sees
// to itself. A word before the options says what is different: `refuse`, or `slow=NOTE`, where the
// command starts late, as in a sandbox that takes its time, and each start is noted in the file NOTE.
import { spawn } from "node:child_process";
import { appendFileSync, existsSync } from "node:fs";
import { Socket } from "node:net";

const OPTIONS = ["--sandbox", "--no-network", "--directory=/"];

const [, self, first, ...rest] = process.argv;
if (first === "portal") {
  if (rest.shift() === "slow") await new Promise((done) => setTimeout(done, 300));
  const command = spawn(rest[0], rest.slice(1), { stdio: "inherit" });
  const end = () => command.kill("SIGKILL");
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
  const isSlow = words[0].startsWith("slow=");
  if (isSlow) appendFileSync(words.shift().slice("slow=".length), "start\n");
  if (OPTIONS.some((option, i) => words[i] !== option)) stop(`not the options that make it safe: ${words.join(" ")}`);
  const command = words.slice(OPTIONS.length);
  if (!existsSync(command[0])) stop("no such program");
  const portal = spawn(process.execPath, [self, "portal", isSlow ? "slow" : "at once", ...command], { detached: true, stdio: [0, 1, 2, "ipc"] });
  portal.once("message", (status) => process.exit(status));
}

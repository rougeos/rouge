// What a piece of the shell hands its children (test/shell_feed.py; T430, T431): a bar that, as
// the app starts and again once it is shown, starts a child with the environment it would give
// any child, and prints what that child holds on standard error, one line each, prefixed
// "feed-probe WHEN:": its open descriptors (number and target) and the values of WAYLAND_SOCKET,
// ROUGE_SHELL_FEED, ROUGE_SHELL_LOCK and ROUGE_SHELL_SETUP. A child of a piece must hold neither the piece's display
// connection nor its feed or the locked screen's line, nor the variables that name them. And the
// feed as the app gets it: "feed-probe feed: number N" (or "number none"), then "feed-probe feed:
// line TEXT" for each line read from it; and the locked screen's line, which is read the same way:
// "feed-probe lock: number N", with whether this process holds it close-on-exec; personal setup's the
// same way ("feed-probe setup: number N").
import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { Socket } from "node:net";
import { useEffect, type FC } from "react";
import { log, render, shellFeed, shellLock, shellSetup, ShellSurface } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

// Lists the shell's own descriptors (what it inherited, and its standard output, a pipe), then
// the variables.
const SCRIPT = [
  'for f in /proc/$$/fd/*; do printf "fd %s %s\\n" "${f##*/}" "$(readlink "$f")"; done',
  'printf "env WAYLAND_SOCKET=%s\\n" "${WAYLAND_SOCKET-unset}"',
  'printf "env ROUGE_SHELL_FEED=%s\\n" "${ROUGE_SHELL_FEED-unset}"',
  'printf "env ROUGE_SHELL_LOCK=%s\\n" "${ROUGE_SHELL_LOCK-unset}"',
  'printf "env ROUGE_SHELL_SETUP=%s\\n" "${ROUGE_SHELL_SETUP-unset}"',
].join("; ");

function report(when: string): void {
  const child = spawn("/bin/sh", ["-c", SCRIPT], { stdio: ["ignore", "pipe", "inherit"] });
  let out = "";
  child.stdout.setEncoding("utf8");
  child.stdout.on("data", (chunk: string) => {
    out += chunk;
  });
  child.on("close", () => {
    out.split("\n").filter((line) => line !== "").forEach((line) => log(`feed-probe ${when}: ${line}`));
    log(`feed-probe ${when}: end`);
  });
}

report("start");

// (Nobody else may look into the piece that draws the locked screen.)
for (const [name, fd] of [["lock", shellLock()], ["setup", shellSetup()]] as const) {
  if (fd !== undefined) {
    const flags = parseInt(/^flags:\s*(\d+)/m.exec(readFileSync(`/proc/self/fdinfo/${fd}`, "utf8"))?.[1] ?? "0", 8);
    log(`feed-probe ${name}: number ${fd}, close-on-exec ${(flags & 0o2000000) !== 0}`);
  }
}

const feed = shellFeed();
log(`feed-probe feed: number ${feed ?? "none"}`);
if (feed !== undefined) {
  let pending = "";
  const socket = new Socket({ fd: feed, readable: true, writable: false });
  socket.setEncoding("utf8");
  socket.on("data", (chunk: string) => {
    const lines = (pending + chunk).split("\n");
    pending = lines.pop() ?? "";
    lines.forEach((line) => log(`feed-probe feed: line ${line}`));
  });
}

//
// Style.
//

const Bar = tiwi.view`
  w-full
  h-[28px]
  bg-[#c02040]
`;

//
// Component.
//

const Probe: FC = () => {
  useEffect(() => {
    const timer = setTimeout(() => report("shown"), 1500);
    return () => clearTimeout(timer);
  }, []);

  return (
    <ShellSurface name="feed-probe" level="aboveWindows" edge="top" isSpaceReserved thickness={28}>
      <Bar role="none" />
    </ShellSurface>
  );
};

render(<Probe />);

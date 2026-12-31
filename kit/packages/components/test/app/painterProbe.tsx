// What a piece that draws nothing hands its children (test/shell_feed.py; T431): a painter
// (`hasSurfaces: false`, so its script runs in the main thread with no drawing loop) that starts a
// child as its script starts, asks to serve as the desktop's painter (refused under sway, which
// offers no painter's interface, after its connection to the display is made from the
// descriptor the launcher kept), and starts another child after that. Each child prints, one
// line each, prefixed "feed-probe WHEN:": its own open descriptors, its parent's (this
// process's), and the values of WAYLAND_SOCKET and ROUGE_SHELL_FEED. Then "feed-probe serve:" and
// the painter's answer.
import { spawn } from "node:child_process";
import { log, painter } from "@rouge-kit/react";

//
// Constants.
//

const SCRIPT = [
  'for f in /proc/$$/fd/*; do printf "fd %s %s\\n" "${f##*/}" "$(readlink "$f")"; done',
  'for f in /proc/$PPID/fd/*; do printf "parent fd %s %s\\n" "${f##*/}" "$(readlink "$f")"; done',
  'printf "env WAYLAND_SOCKET=%s\\n" "${WAYLAND_SOCKET-unset}"',
  'printf "env ROUGE_SHELL_FEED=%s\\n" "${ROUGE_SHELL_FEED-unset}"',
  'printf "env ROUGE_SHELL_LOCK=%s\\n" "${ROUGE_SHELL_LOCK-unset}"',
  'printf "env ROUGE_SHELL_SETUP=%s\\n" "${ROUGE_SHELL_SETUP-unset}"',
].join("; ");

function report(when: string, then?: () => void): void {
  const child = spawn("/bin/sh", ["-c", SCRIPT], { stdio: ["ignore", "pipe", "inherit"] });
  let out = "";
  child.stdout.setEncoding("utf8");
  child.stdout.on("data", (chunk: string) => {
    out += chunk;
  });
  child.on("close", () => {
    out.split("\n").filter((line) => line !== "").forEach((line) => log(`feed-probe ${when}: ${line}`));
    log(`feed-probe ${when}: end`);
    then?.();
  });
}

report("start", () => {
  try {
    painter.serve("feed-probe", () => ({ element: undefined }));
    log("feed-probe serve: served");
  } catch (e) {
    log(`feed-probe serve: refused: ${(e as Error).message}`);
  }
  report("served");
});

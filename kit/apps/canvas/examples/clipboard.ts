// The canvas's stand-in for a clipboard: the framework has no clipboard service yet
// (kit/design/inventory.md, "Copy button"), so the examples page hands the code view a copy
// function that runs the platform's own command: `pbcopy` on macOS, `wl-copy` in a Wayland
// session, `xclip` under X11. It runs in the canvas's Node process; an app could not rely on it.
import { spawnSync } from "node:child_process";

export function copyText(text: string): boolean {
  const cmd =
    process.platform === "darwin" ? ["pbcopy"] :
    process.env.WAYLAND_DISPLAY ? ["wl-copy"] :
    process.env.DISPLAY ? ["xclip", "-selection", "clipboard"] : null;
  if (!cmd) return false;
  try {
    const r = spawnSync(cmd[0], cmd.slice(1), { input: text, timeout: 2000 });
    return r.status === 0;
  } catch {
    return false;
  }
}

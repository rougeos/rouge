// The play set's apps, and opening another window of one: the development strip's controller
// (kit/docs/app-structure.md).
//
// The list is a file, one app a line: its name, a tab, its label (`--list PATH` among the app's
// arguments, before any `--`; else /usr/lib/rouge/dev/apps.list). Opening runs the image's opener
// (`--opener PATH`, else /usr/libexec/rouge-dev/rouge-dev-app) with the app's name. The opener asks
// the user's service manager for the window, so the app is the manager's child and not this
// process's: it gets none of this piece's descriptors (its connection to the compositor among
// them) and none of its environment. The opener itself is started with a short environment of
// its own, without the Wayland variables, and with what lets the app come forward for this press
// (launchEnvironment; T511), which the opener passes on by name.
import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { controller, launchEnvironment, log } from "@rouge-kit/react";
import { useState } from "react";

export interface DevApp {
  readonly name: string;
  readonly label: string;
}

export interface DevAppsController {
  readonly apps: readonly DevApp[];
  /** Why the list could not be read, as the system said it; undefined when it was read. */
  readonly listProblem: string | undefined;
  readonly open: (name: string) => void;
}

/** The value of `--NAME VALUE` among the app's own arguments, else `fallback`. */
function argument(name: string, fallback: string): string {
  const all = process.argv;
  const own = all.slice(0, all.includes("--") ? all.indexOf("--") : undefined);
  const at = own.indexOf(`--${name}`);
  return (at >= 0 ? own[at + 1] : undefined) || fallback;
}

const LIST = argument("list", "/usr/lib/rouge/dev/apps.list");
const OPENER = argument("opener", "/usr/libexec/rouge-dev/rouge-dev-app");

/** What the opener gets: enough to reach the user's service manager, nothing else. */
const PASSED = ["HOME", "USER", "LOGNAME", "LANG", "XDG_RUNTIME_DIR", "DBUS_SESSION_BUS_ADDRESS"];

function readList(): { apps: DevApp[]; problem: string | undefined } {
  try {
    const apps = readFileSync(LIST, "utf8")
      .split("\n")
      .filter((line) => line.trim() !== "" && !line.startsWith("#"))
      .map((line) => {
        const [name, label] = line.split("\t");
        return { name: name.trim(), label: (label ?? name).trim() };
      });
    return { apps, problem: undefined };
  } catch (e) {
    return { apps: [], problem: (e as Error).message };
  }
}

async function openApp(name: string): Promise<void> {
  // First: it stands for the press being answered.
  const forThisPress = await launchEnvironment();
  const env: Record<string, string> = { PATH: "/usr/bin", ...forThisPress };
  for (const k of PASSED) if (process.env[k]) env[k] = process.env[k]!;
  const child = spawn(OPENER, [name], { env, stdio: "ignore", detached: true });
  child.on("error", (e) => log(`[dev-strip] ${name}: ${OPENER} did not start: ${e.message}`));
  child.on("exit", (code) => log(`[dev-strip] ${name}: ${OPENER} exited ${code}`));
  child.unref();
}

export const useDevApps = controller(function useDevApps(): DevAppsController {
  const [list] = useState(readList);
  return { apps: list.apps, listProblem: list.problem, open: name => void openApp(name) };
});

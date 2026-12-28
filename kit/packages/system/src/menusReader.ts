// The program that reads the menus of the apps' windows for the desktop, `rouge-menus` (T741; its lines are in
// kit/system/menus/src/lib.rs). It is started here and kept running: when it ends it is started again after a
// pause, 1 s and then twice as long each time, 30 s at most. For the desktop's one program.
//
// On an image without it, or with one that speaks otherwise, there are no menus: said once in the log.
import { helperCandidates, readHelper } from "./family.ts";

export interface MenusReaderOptions {
  /** It runs, the first time or again: it knows of nothing, and its numbers begin anew. */
  readonly onStart: () => void;
  /** A line of its own, read. */
  readonly onLine: (line: Record<string, unknown>) => void;
  /** It has ended. */
  readonly onEnd: () => void;
}

export interface MenusReader {
  /** Gives it a line, if it runs. */
  readonly say: (line: object) => void;
}

const FIRST_PAUSE_MS = 1000;
const LAST_PAUSE_MS = 30_000;
/** After one that ran so long the pause is the first one again. */
const STEADY_MS = 60_000;

/** It is beside the helper, wherever that may be. */
function programPath(): string | undefined {
  const { existsSync } = process.getBuiltinModule("node:fs");
  const { dirname, join } = process.getBuiltinModule("node:path");
  return helperCandidates(process.env).map((helper) => join(dirname(helper), "rouge-menus")).find((path) => existsSync(path));
}

const log = (text: string) => process.stderr.write(`rouge-menus: ${text}\n`);

/** Starts it, for the life of this process. */
export function startMenusReader({ onStart, onLine, onEnd }: MenusReaderOptions): MenusReader {
  const path = programPath();
  let say: MenusReader["say"] = () => {};
  let pauseMs = FIRST_PAUSE_MS;

  const start = (program: string) => {
    const { spawn } = process.getBuiltinModule("node:child_process");
    const startedAt = performance.now();
    let isRefused = false;
    let hasEnded = false;
    // (Two memory pools: family.ts.)
    const child = spawn(program, [], { env: { ...process.env, MALLOC_ARENA_MAX: "2" }, stdio: ["pipe", "pipe", "inherit"] });
    child.stdin.on("error", () => {});
    child.stdout.setEncoding("utf8").on("data", readHelper("menus", {
      onAccept: () => {
        say = (line) => child.stdin.write(`${JSON.stringify(line)}\n`);
        onStart();
      },
      onRefuse: (first) => {
        isRefused = true;
        log(`it says ${first}, which is not known here: no menus of apps`);
        child.stdin.end();
      },
      onLine: (line) => {
        let read: Record<string, unknown>;
        try {
          read = JSON.parse(line);
        } catch {
          // (Nothing of it: it has an app's words.)
          log(`a line of ${line.length} characters is not JSON`);
          return;
        }
        onLine(read);
      },
    }));
    const over = (why: string) => {
      if (hasEnded) {
        return;
      }
      hasEnded = true;
      say = () => {};
      onEnd();
      if (isRefused) {
        log(`it ${why}`);
        return;
      }
      pauseMs = performance.now() - startedAt > STEADY_MS ? FIRST_PAUSE_MS : pauseMs;
      log(`it ${why}; started again in ${pauseMs / 1000} s`);
      setTimeout(() => start(program), pauseMs);
      pauseMs = Math.min(LAST_PAUSE_MS, pauseMs * 2);
    };
    child.on("error", (e: NodeJS.ErrnoException) => {
      isRefused ||= e.code === "ENOENT" || e.code === "EACCES";
      over(`could not be started (${e.message})`);
    });
    child.on("exit", (code, signal) => over(signal ? `was ended by ${signal}` : `ended with ${code}`));
  };

  if (path === undefined) {
    log("the program was not found: no menus of apps");
  } else {
    start(path);
  }
  return { say: (line) => say(line) };
}

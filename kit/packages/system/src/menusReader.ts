// The program that reads the menus of the apps' windows for the desktop, `rouge-menus` (T741; its lines are in
// desktop/system/menus/src/lib.rs). It is started here and kept running: when it ends it is started again after a
// pause, 1 s and then twice as long each time, 30 s at most. For the desktop's one program.
//
// On an image without it, or with one that speaks otherwise, there are no menus: said once in the log.
//
// It takes its lines at once, as nothing in it waits for an app. If it does not, no line is kept for it here: the
// caller says again what is so once it takes them again, and after some seconds it is ended and started again.
import { helperCandidates, readHelper } from "./family.ts";

export interface MenusReaderOptions {
  /** It runs, the first time or again: it knows of nothing, and its numbers begin anew. */
  readonly onStart: () => void;
  /** A line of its own, read. */
  readonly onLine: (line: Record<string, unknown>) => void;
  /** It takes lines again, after one that it did not take. */
  readonly onRoom: () => void;
  /** It has ended: nothing more is heard of it. */
  readonly onEnd: () => void;
}

export interface MenusReader {
  /** Gives it a line: false if it does not run, or has not taken those before. */
  readonly say: (line: object) => boolean;
}

const FIRST_PAUSE_MS = 1000;
const LAST_PAUSE_MS = 30_000;
/** After one that ran so long the pause is the first one again. */
const STEADY_MS = 60_000;
/** One that takes no line for so long is ended. */
const STUCK_MS = 5000;

/** It is beside the helper, wherever that may be. */
function programPath(): string | undefined {
  const { existsSync } = process.getBuiltinModule("node:fs");
  const { dirname, join } = process.getBuiltinModule("node:path");
  return helperCandidates(process.env).map((helper) => join(dirname(helper), "rouge-menus")).find((path) => existsSync(path));
}

const log = (text: string) => process.stderr.write(`rouge-menus: ${text}\n`);

/** Starts it, for the life of this process. */
export function startMenusReader({ onStart, onLine, onRoom, onEnd }: MenusReaderOptions): MenusReader {
  const path = programPath();
  let say: MenusReader["say"] = () => false;
  let pauseMs = FIRST_PAUSE_MS;

  const start = (program: string) => {
    const { spawn } = process.getBuiltinModule("node:child_process");
    const startedAt = performance.now();
    let isRefused = false;
    let hasEnded = false;
    /** While it has not taken what it was given. */
    let stuck: ReturnType<typeof setTimeout> | undefined;
    // (Two memory pools: family.ts.)
    const child = spawn(program, [], { env: { ...process.env, MALLOC_ARENA_MAX: "2" }, stdio: ["pipe", "pipe", "inherit"] });
    child.stdin.on("error", () => {});
    child.stdin.on("drain", () => {
      clearTimeout(stuck);
      stuck = undefined;
      onRoom();
    });
    const read = readHelper("menus", {
      onAccept: () => {
        say = (line) => {
          if (stuck !== undefined) {
            return false;
          }
          if (!child.stdin.write(`${JSON.stringify(line)}\n`)) {
            stuck = setTimeout(() => {
              log("it takes no lines");
              child.kill("SIGKILL");
            }, STUCK_MS);
          }
          return true;
        };
        onStart();
      },
      onRefuse: (first) => {
        isRefused = true;
        log(`it says ${first}, which is not known here: no menus of apps`);
        child.stdin.end();
      },
      onLine: (line) => {
        let said: unknown;
        try {
          said = JSON.parse(line);
        } catch {}
        if (typeof said === "object" && said !== null) {
          onLine(said as Record<string, unknown>);
        } else {
          // (Nothing of it: it has an app's words.)
          log(`a line of ${line.length} characters is not one of its own`);
        }
      },
    });
    child.stdout.setEncoding("utf8").on("data", (chunk: string) => {
      if (!hasEnded) {
        read(chunk);
      }
    });
    const over = (why: string) => {
      if (hasEnded) {
        return;
      }
      hasEnded = true;
      clearTimeout(stuck);
      say = () => false;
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
    // (Not `exit`: what it said last can still come then.)
    child.on("close", (code, signal) => over(signal ? `was ended by ${signal}` : `ended with ${code}`));
  };

  if (path === undefined) {
    log("the program was not found: no menus of apps");
  } else {
    start(path);
  }
  return { say: (line) => say(line) };
}

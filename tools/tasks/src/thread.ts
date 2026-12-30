// A design round's thread in a task's body (specs/14-task-board.md, "Previews and the thread"): a
// `## Thread` section of dated entries, the owner's and the agent's, newest last, each going on
// over `  - ` lines as a log entry does. tools/task writes it (`thread owner` for the owner, `say`,
// `state` and `iteration` for the agent). The details and the focused canvas draw it as a thread,
// not as Markdown; a section that does not follow the rules is left in the body and drawn as the
// text it is. No JSX: runs under plain Node for the unit tests.
import { stampSeconds } from "./parse.ts";

export type ThreadWho = "owner" | "agent";
export type ThreadKind = "message" | "state" | "iteration";

export interface ThreadEntry {
  /** Seconds since the epoch. */
  readonly at: number;
  readonly who: ThreadWho;
  readonly kind: ThreadKind;
  /** An iteration's number, counted from 1. */
  readonly iteration: number | undefined;
  /** The first line, then each further line. */
  readonly lines: readonly string[];
}

/** Where a round stands, from its last entries: nothing yet; an iteration for the owner to look
 *  at (only the agent's states after it); the owner's remark with the agent (or the agent at work,
 *  its state last); the agent's message last. */
export type ThreadMoment = "empty" | "look" | "working" | "answered";

/** Writes the owner's message in a task's thread; rejects with a one-line reason. */
export type Replier = (tid: string, text: string) => Promise<void>;

const ENTRY = /^- (\S+) (owner|agent)(?:, (state|iteration (\d+)))?: (\S.*)$/;
const FURTHER = /^ {2,}- (\S.*)$/;
const HEADING = /^## (.+?)\s*$/;
const FENCE = /^\s*(```|~~~)/;

function readEntries(lines: readonly string[]): ThreadEntry[] | undefined {
  const out: { at: number; who: ThreadWho; kind: ThreadKind; iteration: number | undefined; lines: string[] }[] = [];
  for (const line of lines) {
    if (!line.trim()) {
      continue;
    }
    const m = ENTRY.exec(line);
    const at = m ? stampSeconds(m[1]!) : null;
    if (m && at != null) {
      const kind: ThreadKind = m[3] == null ? "message" : m[3] === "state" ? "state" : "iteration";
      if (m[2] === "owner" && kind !== "message") {
        return undefined;
      }
      out.push({ at, who: m[2] as ThreadWho, kind, iteration: m[4] != null ? Number(m[4]) : undefined, lines: [m[5]!.trim()] });
      continue;
    }
    const f = FURTHER.exec(line);
    if (f && out.length) {
      out[out.length - 1]!.lines.push(f[1]!.trim());
      continue;
    }
    return undefined;
  }
  return out;
}

/** The body without its Thread section, and the thread it holds; the body as it is and no thread
 *  when there is none or it does not follow the rules. */
export function splitThread(body: string): { body: string; thread: readonly ThreadEntry[] | undefined } {
  const lines = body.split(/\r?\n/);
  let fence = false;
  let start = -1;
  let end = lines.length;
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i]!;
    if (FENCE.test(line)) {
      fence = !fence;
      continue;
    }
    const m = fence ? null : HEADING.exec(line);
    if (!m) {
      continue;
    }
    if (start >= 0) {
      end = i;
      break;
    }
    if (m[1]!.toLowerCase() === "thread") {
      start = i;
    }
  }
  if (start < 0) {
    return { body, thread: undefined };
  }
  const thread = readEntries(lines.slice(start + 1, end));
  if (!thread) {
    return { body, thread: undefined };
  }
  return { body: [...lines.slice(0, start), ...lines.slice(end)].join("\n"), thread };
}

/** The last iteration's number, if there is one. */
export function latestIteration(thread: readonly ThreadEntry[]): number | undefined {
  return [...thread].reverse().find((e) => e.kind === "iteration")?.iteration;
}

/** Where the round stands (ThreadMoment). */
export function threadMoment(thread: readonly ThreadEntry[]): ThreadMoment {
  const last = thread[thread.length - 1];
  if (!last) {
    return "empty";
  }
  const lastNotState = [...thread].reverse().find((e) => e.kind !== "state");
  if (lastNotState?.kind === "iteration") {
    return "look";
  }
  if (last.who === "owner" || last.kind === "state") {
    return "working";
  }
  return "answered";
}

/** The agent's state, while it is the last entry ("working on it", "needs a rebuild"). */
export function latestState(thread: readonly ThreadEntry[]): ThreadEntry | undefined {
  const last = thread[thread.length - 1];
  return last?.kind === "state" ? last : undefined;
}

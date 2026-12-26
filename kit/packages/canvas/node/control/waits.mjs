// A wait that runs out says so (T419). A poll here once gave up and went on without a word: the
// stage kept a size nobody asked for, every check stayed green and only the time moved (T410).
//
// So whatever waits in the control server waits with `waitUntil`, or `atRest` for the window's own
// rest. When the time is up, a wait whose failure would make the answer wrong is an error
// (`isFault`); any other goes on and says so with one line, `WAIT <name> <ms> ms: <why>`, in the
// canvas's log and in the request's answer (`waits`), which the client prints. A CI job's summary
// counts these lines (kit/docs/ci.md, "A wait that runs out says so").
import { sleep } from "./helpers.mjs";

/** The line a wait that ran out prints, at the start of a line for the job's summary to count. */
export const waitLine = ({ name, ms, why }) => `WAIT ${name} ${ms} ms${why ? `: ${why}` : ""}`;

export function waits({ say = (line) => console.error(line) } = {}) {
  let ran = [];

  /** Says that the wait `name` ran out after `ms`. */
  function ranOut(name, ms, why) {
    const w = { name, ms: Math.round(ms), why };
    ran.push(w);
    say(waitLine(w));
  }

  /**
   * Waits until `holds()` is true, asking every `every` ms, and returns what it gave. When `ms` have
   * passed first it says so and returns undefined; with `isFault` it throws, with `why()` as the
   * error's message. `why()` is asked only then: what was still missing.
   */
  async function waitUntil(name, holds, { ms, every = 20, why, isFault = false }) {
    const t0 = Date.now();
    for (;;) {
      const v = await holds();
      if (v) return v;
      if (Date.now() - t0 >= ms) break;
      await sleep(every);
    }
    if (isFault) {
      const message = why();
      say(message);
      throw new Error(message);
    }
    ranOut(name, Date.now() - t0, why());
    return undefined;
  }

  /** Waits for the window to be at rest (the inspect interface's `idle`); false when it is not in
   *  `seconds`, which it says. */
  async function atRest(name, ins, seconds = 3) {
    const t0 = Date.now();
    try {
      await ins.call({ op: "idle", timeout: seconds }, (seconds + 5) * 1000);
      return true;
    } catch (e) {
      ranOut(name, Date.now() - t0, e.message);
      return false;
    }
  }

  /** The waits that ran out since this was last asked, for the answer to carry. */
  const takeWaits = () => ran.splice(0);

  return { ranOut, waitUntil, atRest, takeWaits };
}

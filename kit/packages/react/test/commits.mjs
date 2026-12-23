// How the package's plain tests wait for React. No verdict rests on how fast the machine is (T705,
// T827): a test waits for the state it judges, a turn of the event loop at a time. A fixed wait of
// 20 or 30 ms was over before React's commit on a busy machine, and the test read the state before it.
import assert from "node:assert/strict";
import { useEffect } from "react";

/** Only for giving up. */
const GIVE_UP_MS = 30_000;

const turn = () => new Promise((r) => setImmediate(r));

/** Waits for `isSo`. */
export async function until(isSo, what) {
  const end = performance.now() + GIVE_UP_MS;
  while (!isSo()) {
    assert.ok(performance.now() < end, `given up after ${GIVE_UP_MS / 1000} s waiting for ${what}`);
    await turn();
  }
}

let renders = 0, done = 0;

/** For the component a test changes: what `settled` waits for. */
export function useSettled() {
  const render = ++renders;
  useEffect(() => { done = render; });
  useEffect(() => () => { done = ++renders; }, []);
}

/**
 * Makes `change`, which renders or removes a component with `useSettled`, and waits until React has
 * done with it: committed, also when nothing drawn changed, with the batch sent and what was removed
 * let go of. React does that last in the passive effects after the commit, before it runs the
 * component's own. The effects of a render from before the change do not count.
 */
export async function settled(change) {
  const before = renders;
  change();
  await until(() => done > before, "React's commit and its effects");
  // An `instantly` commit runs them within `change`; its batch goes at the end of the task.
  await turn();
}

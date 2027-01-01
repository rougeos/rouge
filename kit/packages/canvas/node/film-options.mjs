// What `kit-canvas film` is asked for: the times of its frames, the input that starts the movement.

/** The most frames of one film. */
export const MOST_FRAMES = 600;

/** "600", "600ms" or "0.6s" in milliseconds. */
export function parseMs(flag, text) {
  const m = /^(\d+(?:\.\d+)?|\.\d+)(ms|s)?$/.exec(String(text ?? ""));
  if (!m) throw new Error(`${flag}: "${text}" is not a time (600ms, 0.6s)`);
  return Number(m[1]) * (m[2] === "s" ? 1000 : 1);
}

const round = (ms) => Math.round(ms * 1000) / 1000;

/** The frames' times in milliseconds: `--at 0,50,100`, or `--every 16.7ms --for 600ms` (both ends
 *  included where `--for` is a whole number of steps, to the tenth of a millisecond). */
export function frameTimes({ at, every, for: whole }) {
  let times;
  if (at !== undefined) {
    if (every !== undefined || whole !== undefined) throw new Error("--at, or --every with --for: not both");
    times = String(at).split(",").map((t) => round(parseMs("--at", t.trim())));
    if (times.some((t, i) => i && t <= times[i - 1])) throw new Error("--at: the times go up");
  } else {
    if (every === undefined || whole === undefined) throw new Error("say when the frames are: --every 16.7ms --for 600ms, or --at 0,100,200");
    const step = parseMs("--every", every), end = parseMs("--for", whole);
    if (!(step >= 1)) throw new Error("--every: at least 1ms");
    const count = Math.floor((end + 0.1 * Math.ceil(end / step)) / step) + 1;
    times = Array.from({ length: Math.min(count, MOST_FRAMES + 1) }, (_, i) => round(i * step));
  }
  if (times.length > MOST_FRAMES) throw new Error(`more than ${MOST_FRAMES} frames: take them further apart`);
  return times;
}

const TRIGGERS = { press: "click", hover: "hover", down: "down", up: "up", key: "key" };

/** The input sent at time 0, from `--press ID`, `--hover ID`, `--down ID`, `--up ID` or `--key
 *  NAME`; none, and the film is of what happens as the entry appears. */
export function parseTrigger(opts) {
  const given = Object.keys(TRIGGERS).filter((k) => k in opts);
  if (given.length > 1) throw new Error(`one thing starts a film, not --${given.join(" and --")}`);
  const [flag] = given;
  if (!flag) return undefined;
  if (!opts[flag]) throw new Error(`--${flag} needs ${flag === "key" ? "a key's name" : "a test id"}`);
  return { type: TRIGGERS[flag], [flag === "key" ? "name" : "id"]: opts[flag] };
}

export function parseSize(text) {
  const m = /^(\d+)x(\d+)$/.exec(String(text ?? ""));
  if (!m) throw new Error(`--size: "${text}" is not WIDTHxHEIGHT`);
  return [Number(m[1]), Number(m[2])];
}

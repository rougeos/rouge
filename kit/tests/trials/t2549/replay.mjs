// T2549, a trial and not to land: what the shell's own judges say of what was told of the real LibreOffice.
import { readFileSync } from "node:fs";
import { leftStartsFinder } from "../../../apps/shell/src/leftStarts.ts";
import { appStatesJoiner } from "../../../apps/shell-app-states/src/joinAppStates.ts";

const find = leftStartsFinder();
const joiner = appStatesJoiner();
const left = new Set();
let step = "";
let printed = "";
for (const { t, mark, apps, runs } of JSON.parse(readFileSync(process.argv[2], "utf8"))) {
  if (mark !== undefined) {
    console.log(`SHELL ${step}: icons ${printed}; starts left so far ${left.size}`);
    step = mark;
  }
  const told = {
    apps: apps.map((r) => ({ id: r.id, windows: r.windows, answers: r.answers !== false, opening: r.opening && { since: r.opening.since, isLate: r.opening.late === true }, waitingSince: r.waiting, of: r.of, ownWindows: r.ownWindows })),
    programs: [],
    focus: undefined,
  };
  const { states } = joiner.join(told, runs, t);
  printed = JSON.stringify(states.map((s) => `${(s.appId ?? "?").replace("org.libreoffice.", "")} ${s.condition} ${s.windows}`));
  for (const one of find({ told, runs, icons: { icons: [], isWhole: true } }, t).unseen.filter((u) => u.isLeft)) {
    if (!left.has(one.run.start)) {
      console.log(`LEFT during ${step}: ${one.run.id} (sandbox ${one.run.sandbox})`);
    }
    left.add(one.run.start);
  }
}
console.log(`SHELL ${step}: icons ${printed}; starts left in all ${left.size}`);

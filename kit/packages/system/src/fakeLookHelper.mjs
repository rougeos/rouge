// The stand-in for `kit-system appearance`, `kit-system wallpaper` and `kit-system display` that
// `startFakeComputer` (testing.ts) puts in the helper's place (fakeSetupHelper.mjs runs it for
// these). The first two
// are processes of their own, as the helper's are, and share what is chosen in the file
// `KIT_FAKE_COMPUTER_PLAN.look`. They follow the helper's rules for an accent that follows the
// wallpaper, but know a picture's color only from the plan, and name no copy: the picture told is
// the path that was written.
import { appendFileSync, readFileSync, renameSync, writeFileSync } from "node:fs";

const family = process.argv[2];
const source = `${family}.settings`;
const file = `${process.env.KIT_FAKE_COMPUTER_PLAN}.look`;
const read = () => JSON.parse(readFileSync(file, "utf8"));
const say = (line) => process.stdout.write(`${JSON.stringify(line)}\n`);
let last = "";
const tell = () => {
  const value = read()[family];
  // (No screens told: the source stays not known.)
  if (value === undefined) return;
  const text = JSON.stringify(value);
  if (text === last) return;
  last = text;
  say({ source, state: "value", value });
};

/** Gives the accent the present picture's color, where it has one. */
function match(look) {
  const color = look.pictureAccents[look.wallpaper.picture];
  if (color !== undefined) look.appearance.accentColor = color;
}

/** As the helper and the desktop after it: a size is kept once the screen has it, and one that it
 *  is not offered is refused and changes nothing. A screen that is not there changes nothing that is
 *  told. Returns why it is refused. */
function choose(look, { screen, size, isDefault }) {
  const at = look.display?.screens.find((s) => s.id === screen);
  if (at === undefined) return undefined;
  if (isDefault !== true && !at.sizes.some((s) => s.width === size.width && s.height === size.height)) return "not_offered";
  delete at.problem;
  if (isDefault === true) {
    delete at.chosen;
    at.now = at.default;
  } else {
    at.chosen = size;
    at.now = size;
  }
  return undefined;
}

function change(look, value) {
  if (family === "display") return choose(look, value);
  const [[key, set]] = Object.entries(value);
  if (family === "wallpaper") {
    const picture = Array.isArray(set) ? Buffer.from(set).toString() : set;
    look.wallpaper = picture === null ? { choice: "gradient" } : { choice: "picture", picture };
    if (look.appearance.accentFollowsWallpaper === true) match(look);
    return;
  }
  // Null is the default: the key is not there.
  if (set === null) delete look.appearance[key];
  else look.appearance[key] = set;
  if (key === "accentColor") look.appearance.accentFollowsWallpaper = false;
  if (key === "accentFollowsWallpaper" && set === true) match(look);
}

say({ protocol: 1, family });
tell();
setInterval(tell, 20);
let rest = "";
process.stdin.setEncoding("utf8");
process.stdin.on("data", (chunk) => {
  rest += chunk;
  let at;
  while ((at = rest.indexOf("\n")) >= 0) {
    const { id, value } = JSON.parse(rest.slice(0, at));
    rest = rest.slice(at + 1);
    const result = JSON.parse(readFileSync(process.env.KIT_FAKE_COMPUTER_PLAN, "utf8")).result ?? "done";
    appendFileSync(`${process.env.KIT_FAKE_COMPUTER_PLAN}.writes`, `${JSON.stringify({ question: family, value })}\n`);
    let detail;
    if (result === "done") {
      const look = read();
      detail = change(look, value);
      writeFileSync(`${file}.${process.pid}`, JSON.stringify(look));
      renameSync(`${file}.${process.pid}`, file);
      tell();
    }
    say({ source, write: id, ...(detail === undefined ? { result } : { result: "refused", detail }) });
  }
});
process.stdin.on("end", () => process.exit(0));

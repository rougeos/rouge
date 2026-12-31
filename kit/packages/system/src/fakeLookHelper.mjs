// The stand-in for `kit-system appearance` and `kit-system wallpaper` that `startFakeComputer`
// (testing.ts) puts in the helper's place (fakeComputerHelper.mjs runs it for these two). The two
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

function change(look, key, value) {
  if (family === "wallpaper") {
    const picture = Array.isArray(value) ? Buffer.from(value).toString() : value;
    look.wallpaper = picture === null ? { choice: "gradient" } : { choice: "picture", picture };
    if (look.appearance.accentFollowsWallpaper === true) match(look);
    return;
  }
  // Null is the default: the key is not there.
  if (value === null) delete look.appearance[key];
  else look.appearance[key] = value;
  if (key === "accentColor") look.appearance.accentFollowsWallpaper = false;
  if (key === "accentFollowsWallpaper" && value === true) match(look);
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
    const [[key, set]] = Object.entries(value);
    const result = JSON.parse(readFileSync(process.env.KIT_FAKE_COMPUTER_PLAN, "utf8")).result ?? "done";
    appendFileSync(`${process.env.KIT_FAKE_COMPUTER_PLAN}.writes`, `${JSON.stringify({ question: family, value })}\n`);
    if (result === "done") {
      const look = read();
      change(look, key, set);
      writeFileSync(`${file}.${process.pid}`, JSON.stringify(look));
      renameSync(`${file}.${process.pid}`, file);
      tell();
    }
    say({ source, write: id, result });
  }
});
process.stdin.on("end", () => process.exit(0));

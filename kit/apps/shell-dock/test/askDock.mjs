// A program of the person's that asks the dock about its folders, as Files does (T2417). A path is given in
// base64, since not every name on a disk is text.
//
//   node askDock.mjs keep PATH      or letGo PATH: prints what came of it
//   node askDock.mjs follow         prints the list at once and at each change, a line each
//   node askDock.mjs flood PATH     asks as fast as it can, in every wrong way and in the right one, until it
//                                   is ended; prints how many calls it made each second
import { createConnection } from "node:net";
import { dockFolders, keepInDock } from "@rouge-kit/system/dock-folders";

const [what, given = ""] = process.argv.slice(2);
const path = Buffer.from(given, "base64");
const say = line => process.stdout.write(`${typeof line === "string" ? line : JSON.stringify(line)}\n`);

if (what === "keep" || what === "letGo") {
  say(await keepInDock(path, what === "keep"));
} else if (what === "follow") {
  dockFolders.observe(
    folders => say(folders.map(folder => folder.word ?? { path: Buffer.from(folder.path).toString("base64") })),
    () => say("noService"),
    () => say("unknown"),
  );
} else if (what === "flood") {
  const call = (method, parameters) => `${JSON.stringify({ method: `com.rougeos.Dock.${method}`, parameters })}\0`;
  let calls = 0, turn = 0;
  const texts = [
    () => call("KeepFolder", { path: given, isKept: ++turn % 2 === 0 }),
    () => "x".repeat(60_000),
    () => call("GetFolders", {}),
    () => "{\0",
  ];
  const one = text => {
    const connection = createConnection(`${process.env.XDG_RUNTIME_DIR}/com.rougeos.Dock`);
    connection.on("error", () => {});
    connection.on("connect", () => connection.write(text()));
    connection.on("data", () => {});
    connection.on("close", () => {
      calls += 1;
      setImmediate(one, text);
    });
  };
  texts.forEach(text => [1, 2, 3].forEach(() => one(text)));
  setInterval(() => {
    say(`${calls}`);
    calls = 0;
  }, 1000);
}

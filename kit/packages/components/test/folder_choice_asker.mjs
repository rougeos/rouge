// The asking app of folder_choice_portal.py: `chooseFolder` and `folderChooser` as an app uses them, with
// no window. A JSON line in: {"follow": true}, {"choose": {"title": …, "folder": …}} or {"giveUp": true}.
// A line out for each value: {"available": true}, {"answer": {"kind": …}}.
import { createInterface } from "node:readline";
import { chooseFolder, folderChooser } from "../../system/src/index.ts";

const say = line => process.stdout.write(`${JSON.stringify(line)}\n`);
let giveUp;

createInterface({ input: process.stdin }).on("line", line => {
  const command = JSON.parse(line);
  if (command.follow) folderChooser.observe(value => say({ available: value.isAvailable }), () => {}, () => {});
  if (command.giveUp) giveUp.abort();
  if (command.choose) {
    giveUp = new AbortController();
    const { title, folder } = command.choose;
    void chooseFolder({ title, folder: folder ?? undefined, signal: giveUp.signal }).then(answer => say({ answer }));
  }
});

// Synthetic provider entry for both Node and the disposable test package.
import { receive } from "./lines.mjs";
import { mount } from "./page.mjs";

const scenario = process.argv[2] ?? "confirm";

let revision = -1;
let isChecked = false;
const press = mount(scenario === "refuse", (snapshot) => {
  revision++;
  isChecked = snapshot.isChecked;
  process.stdout.write(JSON.stringify({ version: 1, revision, isChecked, status: snapshot.status }) + "\n");
});

receive(process.stdin, (event) => {
  if (event.version !== 1 || Object.keys(event).length !== 3 || event.revision !== revision ||
      event.isChecked !== !isChecked || revision < 0) {
    throw new Error("Unexpected change");
  }
  switch (scenario) {
    case "stall": return;
    case "crash": process.exit(1);
    case "invalid": process.stdout.write("broken\n"); return;
    case "incompatible":
      process.stdout.write(JSON.stringify({ version: 2, revision: revision + 1, isChecked: true, status: "on" }) + "\n");
      return;
    case "inconsistent":
      process.stdout.write(JSON.stringify({ version: 1, revision: revision + 1, isChecked: true, status: "off" }) + "\n");
      return;
    case "oversize": process.stdout.write("x".repeat(2048)); return;
    case "stale": process.stdout.write(JSON.stringify({ ...event, status: "on" }) + "\n"); return;
    default: press();
  }
}, () => process.exit(1));

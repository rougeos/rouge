// An app's side of the power check (power.py): Node with the package (packages/system), as an app
// has it, with nothing else. `node app.mjs watch` watches the battery and writes each value it
// sees as a line; `node app.mjs none` imports the package and watches nothing. Both write
// "app: ready" once set up, and end when their input closes.
const { power, watch, current } = await import("../../../kit/packages/system/src/index.ts");

if (process.argv[2] === "watch") {
  watch(power.battery, () => process.stdout.write(`${JSON.stringify(current(power.battery))}\n`));
}
process.stdout.write("app: ready\n");
process.stdin.resume();
process.stdin.on("end", () => process.exit(0));

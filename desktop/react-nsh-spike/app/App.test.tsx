// Headless checks of the React proof through Native Shell's own test driver (`nsh test`).
import { expect, open, test } from "nsh/test";

const g = globalThis as any;

test("counter, controlled field, keyed list, tabs", async () => {
  const app = await open("./App.tsx");
  expect(app.texts()).toContain("0");
  await app.press("Increment");
  await app.press("Increment");
  await app.press("Decrement");
  expect(app.texts()).toContain("1");
  expect(app.texts()).toContain("double: 2, odd");

  expect(app.texts()).toContain("Wi-Fi off");
  await app.press("Wi-Fi");
  expect(app.texts()).toContain("Wi-Fi on");
  await app.press("Wi-Fi");
  expect(app.texts()).toContain("Wi-Fi off");

  await app.type("Name", "héllo");
  console.log("after typing:", JSON.stringify(app.texts().filter((t: string) => t.startsWith("Upper"))));

  await app.press("Tab List");
  console.log("list:", JSON.stringify(app.texts()));
  await app.press("Add");
  await app.press("Remove 2");
  await app.press("Reverse");
  await app.press("Change first");
  console.log("list after add/remove/reverse/change:", JSON.stringify(app.texts().filter((t: string) => t.startsWith("Item"))));
  await app.press("Rotate");
  console.log("list after rotate:", JSON.stringify(app.texts().filter((t: string) => t.startsWith("Item"))));

  await app.press("Tab Basics");
  expect(app.texts()).toContain("0"); // the counter was unmounted: React state is gone, as expected
  console.log("basics again:", JSON.stringify(app.texts()));
});

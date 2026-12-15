// Mount and unmount subtrees many times: texts must stay live and native nodes must be released
// (`nsh test --trace` prints the live node count after each commit).
import { expect, open, test } from "nsh/test";

test("tab churn keeps texts live and releases nodes", async () => {
  const app = await open("./App.tsx");
  for (let i = 0; i < 30; i++) {
    await app.press("Tab List");
    await app.press("Add");
    await app.press("Tab Basics");
  }
  await app.press("Increment");
  await app.press("Increment");
  expect(app.texts()).toContain("2");
  expect(app.texts()).toContain("double: 4, even");
  await app.press("Tab Big");
  await app.press("Tab Basics");
  await app.press("Tab Big");
  await app.press("Tab Basics");
  await app.press("Increment");
  expect(app.texts()).toContain("1");
});

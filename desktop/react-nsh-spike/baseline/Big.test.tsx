import { open, test } from "nsh/test";

test("one-row change in 1,000 rows (signals baseline)", async () => {
  const app = await open("./App.tsx");
  await app.press("Tab Big");
  for (let i = 0; i < 10; i++) await app.press("Change row 500");
});

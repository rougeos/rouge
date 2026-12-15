// React rows inside Native Shell's virtualised list (`nsh test --trace` shows the ops).
import { open, test } from "nsh/test";

const rows = (app: any) => JSON.stringify(app.texts().filter((t: string) => t.startsWith("Virtual row")).slice(0, 8));

test("10,000 rows in the native list, rows rendered by React", async () => {
  const app = await open("./App.tsx");
  await app.press("Tab Virtual");
  console.log("virtual:", rows(app));
  for (let i = 0; i < 5; i++) await app.press("Change row 5");
  console.log("after:", rows(app));
});

// The app's last moment as its process ends (test/closing.py; docs/app-structure.md, "When the
// process ends"): a handler that finishes a held write 30 ms after `closing` (a debounced
// draft's last flush) and writes why to CLOSING_OUT, and one that throws, which must not stop
// it. CLOSING_MODE `never`: the first handler never settles; `hang`: it never returns (its
// thread is held). Either way the process must end at the bound.
//
// With CLOSING_DB, the app also writes that database once the file CLOSING_GO is there (T2231): one
// transaction of two rows that holds its thread for CLOSING_HOLD ms between them, after it has made
// CLOSING_GO.begun. CLOSING_BUSY is how long it waits for another's lock.
import { existsSync, writeFileSync } from "node:fs";
import type { FC } from "react";
import { LiveDb } from "@rouge-kit/live-query";
import { log, onClosing, render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const OUT = process.env.CLOSING_OUT ?? "";
const MODE = process.env.CLOSING_MODE ?? "write";
const DB = process.env.CLOSING_DB;
const GO = process.env.CLOSING_GO ?? "";
const HOLD = Number(process.env.CLOSING_HOLD ?? 0);
const BUSY = Number(process.env.CLOSING_BUSY ?? 5000);

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  bg-white
`;

//
// Component.
//

const App: FC = () => {
  return <Page id="page" />;
};

onClosing(async (reason) => {
  if (MODE === "hang") for (;;);
  if (MODE === "never") await new Promise(() => {});
  await new Promise((settle) => setTimeout(settle, 30));
  writeFileSync(OUT, JSON.stringify({ reason, at: Date.now() }));
});
onClosing(() => {
  throw new Error("a handler that fails (test/closing.py)");
});

if (DB) {
  // (Shared: the check holds its lock, and reads what was written.)
  const db = await LiveDb.open(DB, { isShared: true });
  db.raw.exec(`PRAGMA busy_timeout = ${BUSY}`);
  const add = (n: number) => db.run("INSERT INTO rows VALUES (?)", [n], ["rows"]);
  const wait = setInterval(() => {
    if (!existsSync(GO)) return;
    clearInterval(wait);
    writeFileSync(`${GO}.begun`, "");
    try {
      db.transaction(() => {
        add(1);
        Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, HOLD);
        add(2);
      });
    } catch (error) {
      log(`[closing] the write failed: ${String((error as Error).message)}`);
    }
  }, 10);
}

render(<App />);

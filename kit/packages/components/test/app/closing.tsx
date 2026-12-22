// The app's last moment as its process ends (test/closing.py; docs/app-structure.md, "When the
// process ends"): a handler that finishes a held write 30 ms after `closing` (a debounced
// draft's last flush) and writes why to CLOSING_OUT, and one that throws, which must not stop
// it. CLOSING_MODE `never`: the first handler never settles; `hang`: it never returns (its
// thread is held). Either way the process must end at the bound.
import { writeFileSync } from "node:fs";
import type { FC } from "react";
import { onClosing, render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const OUT = process.env.CLOSING_OUT ?? "";
const MODE = process.env.CLOSING_MODE ?? "write";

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

render(<App />);

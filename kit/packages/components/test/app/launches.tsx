// Launches that reach a running app (test/launches.py; docs/app-structure.md, "Launches").
// Started in a folder whose package.json declares the app's id and its actions, with or without
// `kit.runsWithoutWindow`. Each launch the app is given is written to LAUNCHES_OUT, a JSON line
// each, with the time it came. An app that runs without a window opens it on a launch.
//
// Its exported actions (the folder's package.json): `quit` asks the app to quit, as its Quit
// command would; `echo` takes a text and only writes it down. `{"event":"evaluated"}` is written
// as the bundle is evaluated, so that a check can tell that none of the app's code ran (T558).
import { appendFileSync } from "node:fs";
import { createRequire } from "node:module";
import { useEffect, useState, type FC } from "react";
import { isWindowlessStart, notifyOnNextCommit, onClosing, onLaunch, render, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const OUT = process.env.LAUNCHES_OUT ?? "";

const note = (line: object) => {
  if (OUT) appendFileSync(OUT, JSON.stringify({ ...line, at: Date.now() }) + "\n");
};

note({ event: "evaluated" });

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  bg-white
  p-4
`;

const Label = tiwi.text`
  text-xs
  text-primary
`;

//
// Component.
//

const App: FC = () => {
  const [isOpen, setOpen] = useState(!isWindowlessStart());

  useEffect(
    () =>
      onLaunch((launch) => {
        note({ event: "launch", launch });
        if (launch.kind === "action" && launch.name === "quit") {
          createRequire(import.meta.url)(process.env.KIT_ADDON ?? "").quit();
          return;
        }
        if (launch.kind === "action") return;
        if (!isOpen) {
          const asked = Date.now();
          notifyOnNextCommit().then(({ ms }) => note({ event: "shown", ms: Math.round((ms - asked) * 10) / 10, frameAt: ms }));
        }
        setOpen(true);
      }),
    [isOpen],
  );

  if (!isOpen) return null;

  return (
    <Window onClose={() => setOpen(false)}>
      <Page id="page">
        <Label>Launches</Label>
      </Page>
    </Window>
  );
};

onClosing(async (reason) => {
  note({ event: "closing", reason });
  // Held for the launches' check of a call that comes while the app ends.
  if (process.env.LAUNCHES_SLOW_CLOSING === "1") await new Promise((r) => setTimeout(r, 150));
});

render(<App />);

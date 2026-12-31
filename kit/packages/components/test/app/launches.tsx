// Launches that reach a running app (test/launches.py; docs/app-structure.md, "Launches").
// Started in a folder whose package.json declares the app's id and its actions, with or without
// `kit.runsWithoutWindow`. Each launch the app is given is written to LAUNCHES_OUT, a JSON line
// each, with the time it came. An app that runs without a window opens it on a launch.
//
// Its exported actions (the folder's package.json): `quit` asks the app to quit, as its Quit
// command would; `echo` takes a text and only writes it down.
//
// Each launch's line and each first frame's carry the collection at rest as the app's code sees it
// then (T541; react's release.ts): how many ran and were held, when the last was due and ran, and
// whether a `gc` is in sight, in the app's realm or in a context it makes.
//
// With LAUNCHES_LOAD_WHEN, a file's path, its loading waits for that file and then does what it says
// (T714): `go` on, `throw`, `throw-unwritable` (to an error output that cannot be written to), or
// `kill` the process. With LAUNCHES_LOAD_AFTER_RENDER too, it waits after its render, the app having
// connected and been given its launches.
//
// `{"event":"evaluated"}` is written as the bundle is evaluated, so that a check can tell that
// none of the app's code ran (T558). It carries the app's own folders, as the app finds them (T894).
//
// A path given as bytes (T663) is written as JSON writes a Buffer, and `{"event":"odd"}` says which
// files the app finds by them, by their numbers on the disk.
import { appendFileSync, closeSync, existsSync, openSync, readFileSync, statSync } from "node:fs";
import { createRequire } from "node:module";
import { runInNewContext } from "node:vm";
import { useEffect, useState, type FC } from "react";
import { isWindowlessStart, notifyOnNextCommit, onClosing, onLaunch, render, stats, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { appFolders } from "@rouge-kit/system";

//
// Constants.
//

const OUT = process.env.LAUNCHES_OUT ?? "";
const SAYS_PRESS = process.env.LAUNCHES_SAY_PRESS === "1";

const note = (line: object) => {
  if (OUT) appendFileSync(OUT, JSON.stringify({ ...line, at: Date.now() }) + "\n");
};

note({ event: "evaluated", folders: appFolders() });

const LOAD_WHEN = process.env.LAUNCHES_LOAD_WHEN;
const LOADS_AFTER_RENDER = process.env.LAUNCHES_LOAD_AFTER_RENDER === "1";

const loadsWhen = async (path: string) => {
  while (!existsSync(path)) await new Promise((done) => setTimeout(done, 5));
  const how = readFileSync(path, "utf8");
  if (how === "throw-unwritable") {
    closeSync(2);
    openSync("/dev/null", "r"); // the lowest number that is free: 2
  }
  if (how.startsWith("throw")) throw new Error("a load the checks fail");
  if (how === "kill") process.kill(process.pid, "SIGKILL");
};

if (LOAD_WHEN && !LOADS_AFTER_RENDER) await loadsWhen(LOAD_WHEN);

const release = () => ({
  ran: stats.releases,
  held: stats.releasesCancelled,
  armedAt: stats.releaseArmedAt,
  ranAt: stats.lastReleaseAt,
  ms: Math.round(stats.lastReleaseMs * 100) / 100,
  gc: typeof (globalThis as { gc?: unknown }).gc,
  contextGc: runInNewContext("typeof gc") as string,
});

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
        // An activate's `isByPress` is written only for the check that asks for it: the others compare
        // the launch whole, whoever pressed.
        note({ event: "launch", launch: launch.kind === "activate" && !SAYS_PRESS ? { kind: launch.kind } : launch, release: release() });
        const odd = launch.kind === "open" ? launch.paths.filter((path) => typeof path !== "string") : [];
        if (odd.length > 0) note({ event: "odd", files: odd.map((path) => statSync(path).ino) });
        if (launch.kind === "action" && launch.name === "quit") {
          createRequire(import.meta.url)(process.env.KIT_ADDON ?? "").quit();
          return;
        }
        if (launch.kind === "action") return;
        if (!isOpen) {
          const asked = Date.now();
          notifyOnNextCommit().then(({ ms }) => note({ event: "shown", ms: Math.round((ms - asked) * 10) / 10, frameAt: ms, release: release() }));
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
  // The handler's end: written only if it ran to it (T579, a stop signal in the closing).
  note({ event: "closing-done", reason });
});

render(<App />);

if (LOAD_WHEN && LOADS_AFTER_RENDER) await loadsWhen(LOAD_WHEN);

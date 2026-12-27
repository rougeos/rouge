// `kit-react did-not-start ID` (T714; docs/proposals/app-lifetime.md, section 4): run by an app's
// own unit each time it stops (`ExecStopPost=`, service-files.mjs), never by hand. When the app ended
// before it was up, the session's bus does not learn of it and would hold every launch it has for the
// app for two minutes; the native module answers them (`didNotStart`,
// crates/backend-rune/src/bus.rs), with the error com.rougeos.Launch.DidNotStart.
//
// After an end with status 0 that the manager calls a success there is nothing to answer: every
// start that ends so had its name, or found another process holding it. The manager's own word is
// read too: a start it ended for taking too long may exit with 0, and it gives no status at all when
// it could not begin the program. On the image the launcher's script sees that first, before Node is
// started (os/files/kit-launcher/kit-react): it is what each ordinary quit costs.
import { createRequire } from "node:module";
import { writeSync } from "node:fs";
import { addonPath } from "@rouge-kit/react/addon";
import { recordCrash } from "@rouge-kit/react/runs-record";

export const endedWell = (env) => env.SERVICE_RESULT === "success" && env.EXIT_CODE === "exited" && env.EXIT_STATUS === "0";

export function didNotStart(id) {
  if (endedWell(process.env)) return;
  // First, as what follows ends the process.
  recordCrash(process.env, id);
  // Written at once, as the process ends at once (start-failure.mjs).
  const say = (line) => writeSync(2, `kit-react did-not-start: ${line}\n`);
  let host;
  try {
    if (!id) throw new Error("the app's id is missing");
    host = createRequire(import.meta.url)(addonPath());
    host.didNotStart(id);
  } catch (e) {
    say(e.message);
    if (!host?.exitNow) process.exit(1);
    host.exitNow(1);
  }
  // The name goes with the process: nothing is written from here on, for a write may wait.
  host.exitNow(0);
}

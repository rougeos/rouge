import { ask, type OpenOptions } from "./request.ts";
import { startResult, type StartResult } from "./results.ts";

/**
 * Starts an app, or has the one that runs come forward: a press on its icon. `appId` is an id of
 * `apps.names` (`@rouge-kit/system`).
 *
 * Call it first thing in the press's handler: the app's window comes in front, with the keyboard, for
 * that press. With no press it opens behind, or asks for attention.
 *
 * You may quit or close the app's last window right after: the process ends once the request has,
 * 3 s at most. Wait for the answer only to know it. An end by a signal does not wait. So too for
 * {@link openFile} and the rest that start an app.
 *
 * An app that only its command line reaches is `started` every time, also when a copy runs. It is for
 * the caller to bring that copy's window forward instead, if it shows one.
 *
 * It answers when the app has begun or has taken the request, usually well within a second, and can
 * take about 45 seconds as {@link openFile} can. For the desktop's parts and the apps we ship.
 */
export async function startApp(appId: string, options?: OpenOptions): Promise<StartResult> {
  if (typeof appId !== "string") {
    throw new TypeError("expected an app's id");
  }
  const [answer] = await ask(1, options, (host, request) => host.startApp?.(appId, request));
  return startResult(answer!);
}

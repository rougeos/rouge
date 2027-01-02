import { ask, type OpenOptions } from "./request.ts";
import { startResult, type StartResult } from "./results.ts";

/**
 * Asks one of our own apps for one of its actions: one it declares (`kit.actions`) and that takes no
 * input. The app is started if it does not run. "Empty Trash…" on the dock's Trash asks Files.
 *
 * **Who may use it:** the desktop's parts and the apps we ship, of each other. Only an app of the
 * system's image is ever asked (anything else is `appMissing`), and a sandboxed app is refused. It is a
 * launch like any other: the app asked cannot tell who asks, and any program of the person's can ask it
 * the same. So an action deletes, sends and changes nothing; at most it brings up the app's own
 * question, which the person answers.
 *
 * Call it first thing in the press's handler, as {@link startApp}, whose results it has: `started` and
 * `activated` say that the app took the action.
 */
export async function askApp(appId: string, action: string, options?: OpenOptions): Promise<StartResult> {
  if (typeof appId !== "string" || typeof action !== "string") {
    throw new TypeError("expected an app's id and an action's name");
  }
  const [answer] = await ask(1, options, (host, request) => host.askApp?.(appId, action, request));
  return startResult(answer!);
}

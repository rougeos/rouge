import { loadHost } from "@rouge-kit/react/platform";
import type { SaveResult } from "./results.ts";

/**
 * Saves the app that opens a kind from now on: the person's own choice, for Settings and for "Always open with…".
 * Only for a choice that the person makes there, never for an app that wants to be the default.
 *
 * `kind` as {@link appsForKind} takes it, and `appId` an id of the apps that it gives. The web is one choice:
 * `x-scheme-handler/https` saves http with it. The choices of other kinds stay as they are.
 */
export async function saveDefaultApp(kind: string, appId: string): Promise<SaveResult> {
  if (typeof kind !== "string" || typeof appId !== "string") {
    throw new TypeError("expected a kind and an app's id");
  }
  const host = loadHost();
  if (!host.saveDefaultApp) {
    throw new Error("saving a default app: the native module is older than @rouge-kit/apps; build it again");
  }
  const { kind: answer, didOthersChange = false } = await host.saveDefaultApp(kind, appId);
  switch (answer) {
    case "saved":
    case "failed":
      return { kind: answer, didOthersChange };
    case "sandboxed":
    case "timedOut":
      return { kind: "unavailable", reason: answer };
    default:
      return { kind: answer };
  }
}

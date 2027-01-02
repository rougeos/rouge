import { ask, type OpenOptions } from "./request.ts";

export type OwnSettingsResult =
  /** Settings confirmed that it has the request. */
  | { readonly kind: "delivered" }
  /** Nothing opened: the desktop refused, or Settings is not there. The app says so in its own window. */
  | { readonly kind: "notOpened" }
  /** Nobody confirmed it. Settings may still open: never tell the person that nothing happened. */
  | { readonly kind: "unconfirmed" };

/**
 * Opens Settings at this app's own page: a gear, a "Text Size…" in a menu. `row`: a row to go to, as the
 * app's description of its settings names it. For an app that declares `kit.hasSettings`; in a sandbox
 * too. It changes nothing itself.
 *
 * Only for a press by the person, first thing in its handler: the desktop refuses a call that no press
 * stands behind. An app's Settings command and Command-comma do this by themselves (@rouge-kit/commands).
 */
export async function openOwnSettings(row?: string, options?: Pick<OpenOptions, "press">): Promise<OwnSettingsResult> {
  const [answer] = await ask(1, options, (host, request) => host.openOwnSettings?.(row ?? "", request));
  const kind = answer!.kind;
  return { kind: kind === "delivered" ? "delivered" : kind === "noAnswer" || kind === "canceled" ? "unconfirmed" : "notOpened" };
}

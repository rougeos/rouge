import { ask, type OpenOptions } from "./request.ts";
import { settingsLink, type SettingsPage } from "./settingsLink.ts";

export type SettingsResult =
  /** Settings confirmed that it has the request. Whether it could show that page is not said. */
  | { readonly kind: "delivered" }
  /** Nobody confirmed it. Settings may not be here, or may not have started. It may also have the request, its
   *  answer lost or late, and still open: never tell the person that nothing happened. */
  | { readonly kind: "unconfirmed" };

/**
 * Opens Settings at a page, for the person to change something there: "Choose the app for PDF files…".
 * It changes nothing itself, and the app learns nothing of what is there or what the person does.
 *
 * Only for a press by the person, first thing in its handler. Never by itself, at start or on a timer.
 */
export async function openSettings(to: SettingsPage, options?: Pick<OpenOptions, "press">): Promise<SettingsResult> {
  const link = settingsLink(to);
  const [answer] = await ask(1, options, (host, request) => host.openSettings?.(link, request));
  return { kind: answer!.kind === "delivered" ? "delivered" : "unconfirmed" };
}

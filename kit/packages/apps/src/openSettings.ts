import { ask } from "./request.ts";
import { settingsLink, type SettingsPage } from "./settingsLink.ts";

export type SettingsResult =
  /** Settings has the request. Whether it could show that page is not said. */
  | { readonly kind: "delivered" }
  /** Settings is not here, could not be started, or gave no answer in time: it may still open. */
  | { readonly kind: "notDelivered" };

/**
 * Opens Settings at a page, for the person to change something there: "Choose the app for PDF files…".
 * It changes nothing itself, and the app learns nothing of what is there or what the person does.
 *
 * Only for a press by the person, first thing in its handler. Never by itself, at start or on a timer.
 */
export async function openSettings(to: SettingsPage): Promise<SettingsResult> {
  const link = settingsLink(to);
  const [answer] = await ask(1, undefined, (host, request) => host.openSettings?.(link, request));
  return { kind: answer!.kind === "delivered" ? "delivered" : "notDelivered" };
}

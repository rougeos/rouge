// Whether an app's own settings can be shown (T3109): Settings asks the app's page process for them
// (specs/18-settings.md, "Settings of our own apps"). The prototype has them at once; canvas entries
// fake the moment before they arrive and the failure to read them. The values themselves are kept
// with every other setting (useSettingValues.ts).
import { controller } from "@rouge-kit/react";

export interface AppSettingsController {
  readonly status: "loading" | "ready" | "unreadable";
  /** Asks again after they could not be read. */
  readonly retry: () => void;
}

export const useAppSettings = controller(function useAppSettings(_appId: string): AppSettingsController {
  return { status: "ready", retry: () => {} };
});

// What the Apps place shows and does: installed apps by name and icon, then those removed with their
// data kept (T771). A design preview (T2985): the real build has no reader for it yet, so it answers
// nothing, and a sample stands in.
import type { Text } from "@rouge-kit/intl";
import { controller } from "@rouge-kit/react";
import type { AppIconFile } from "@rouge-kit/system";

//
// Types.
//

export interface AppEntry {
  /** Also the name of the app's folder in Apps. */
  readonly id: string;
  /** Changes on every replacement of this record, also with the same id. */
  readonly revision: number;
  readonly name: string;
  readonly publisher: string;
  readonly isInstalled: boolean;
  readonly isSystemApp: boolean;
  /** Undefined where nothing says whether there is data to keep. */
  readonly hasData?: boolean;
  readonly size?: string;
  readonly icon: AppIconFile | undefined;
}

export type AppQuestion = "remove" | "reinstall" | "showData";

export interface AppsPlaceController {
  readonly entries: readonly AppEntry[];
  readonly isGroupedByStatus: boolean;
  /** The question over the window, about one record: it closes when that record goes. */
  readonly prompt: { readonly app: AppEntry; readonly question: AppQuestion } | undefined;
  readonly message: Text | undefined;
  readonly deletionFailure: AppEntry | undefined;
  readonly groupByStatus: (isGroupedByStatus: boolean) => void;
  readonly ask: (app: AppEntry, question: AppQuestion) => void;
  readonly cancel: () => void;
  readonly act: (app: AppEntry, action: "open" | "reinstall" | "keep" | "reset" | "delete") => void;
}

//
// Controller.
//

export const useAppsPlace = controller(function useAppsPlace(): AppsPlaceController | undefined {
  return undefined;
});

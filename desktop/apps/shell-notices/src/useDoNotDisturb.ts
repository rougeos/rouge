// Do Not Disturb, for its tile in the column and its mark beside the clock.
import { useCallback } from "react";
import { useLiveQuery } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";
import { startNotices } from "./start.ts";

//
// Types.
//

export interface DoNotDisturbController {
  readonly isOn: boolean;
  readonly set: (isOn: boolean) => void;
}

//
// Controller.
//

export const useDoNotDisturb = controller(function useDoNotDisturb(): DoNotDisturbController {
  // Before the first query: it makes the tables.
  void startNotices();
  const rows = useLiveQuery("SELECT id FROM settings WHERE id = 'doNotDisturb'", [], ["settings"]);
  const set = useCallback((isOn: boolean) => void startNotices().then(notices => notices.setDoNotDisturb(isOn)), []);
  return { isOn: rows.length > 0, set };
});

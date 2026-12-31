// Whether there is a notice that was not seen in the column, which the clock says.
import { useLiveQuery } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";
import { startNotices } from "./start.ts";

//
// Controller.
//

export const useHasNewNotices = controller(function useHasNewNotices(): boolean {
  // Before the first query: it makes the tables.
  void startNotices();
  return useLiveQuery("SELECT id FROM notices WHERE isSeen = 0 LIMIT 1", [], ["notices"]).length > 0;
});

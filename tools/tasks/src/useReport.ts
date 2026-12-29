// The reports of one day, for the day's details (reportDay.tsx): one per area that wrote one
// (reports/README.md). A controller (kit/docs/app-structure.md): a live query on the app's
// database (store.ts).
import { useLiveQuery } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";
import { REPORTS_SQL, type ReportRow } from "./store.ts";

export interface ReportController {
  /** The day's reports, in no order of areas (the details put them in the board's). */
  readonly reports: readonly ReportRow[];
}

export const useReport = controller(function useReport(folder: string, day: string): ReportController {
  return { reports: useLiveQuery<ReportRow>(REPORTS_SQL, [folder, day], ["reports"]) };
});

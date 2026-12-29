// The days of the coordinators' reports, for the window (tasks-state.ts): newest first, each with
// the areas that wrote one (reports/README.md). A controller (kit/docs/app-structure.md): a live
// query on the app's database (store.ts), which the app fills from the reports folder beside the
// task folder (folder.ts).
import { useLiveQuery } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";
import { useMemo } from "react";
import { REPORT_DAYS_SQL } from "./store.ts";

/** A day with at least one report. */
export interface ReportDay {
  readonly id: number;
  /** `2026-12-21`. */
  readonly day: string;
  /** The ids of the areas that wrote a report that day, in no order. */
  readonly areas: readonly string[];
}

export interface ReportsController {
  /** Newest first. */
  readonly days: readonly ReportDay[];
}

export const useReports = controller(function useReports(folder: string): ReportsController {
  const rows = useLiveQuery<{ id: number; day: string; areas: string }>(REPORT_DAYS_SQL, [folder], ["report-days", "reports"]);
  const days = useMemo(() => rows.map((r) => ({ id: r.id, day: r.day, areas: r.areas.split(" ") })), [rows]);
  return { days };
});

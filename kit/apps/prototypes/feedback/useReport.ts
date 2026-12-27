// The report being written (T1902): what was typed, the picture as it was taken and what the
// person did to it, what goes with it, and whether it has been sent. A prototype: nothing is sent.
import { useState } from "react";
import { controller } from "@rouge-kit/react";

//
// Types.
//

/** A rectangle in shares of the screen (0 to 1). */
export interface Area {
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
}

export interface Picture {
  readonly isIncluded: boolean;
  /** The whole screen, or the window that was in front. */
  readonly scope: "screen" | "window";
  /** What the person kept with Crop; without it, all of the scope. */
  readonly cropped: Area | undefined;
  /** The covered parts, in shares of the screen: they stay on what they hide whatever is cropped. */
  readonly covers: readonly Area[];
}

export type DetailId = "system" | "computer" | "app";

export type ReportKind = "problem" | "idea";

export type ReportStage = "writing" | "sent" | "kept";

export interface Report {
  readonly text: string;
  readonly kind: ReportKind;
  readonly picture: Picture;
  /** The details the person left out. */
  readonly leftOut: readonly DetailId[];
  readonly address: string;
  readonly stage: ReportStage;
}

export interface ReportController {
  readonly report: Report;
  readonly write: (text: string) => void;
  readonly setKind: (kind: ReportKind) => void;
  readonly setPicture: (picture: Picture) => void;
  readonly setLeftOut: (leftOut: readonly DetailId[]) => void;
  readonly setAddress: (address: string) => void;
  readonly send: (isOnline: boolean) => void;
  /** A new report: the old one is gone. */
  readonly clear: () => void;
}

//
// Constants.
//

export const NEW_PICTURE: Picture = { isIncluded: true, scope: "screen", cropped: undefined, covers: [] };

export const NEW_REPORT: Report = { text: "", kind: "problem", picture: NEW_PICTURE, leftOut: [], address: "", stage: "writing" };

//
// Controller.
//

export const useReport = controller(function useReport(start: Report = NEW_REPORT): ReportController {
  const [report, setReport] = useState(start);
  const change = (part: Partial<Report>) => setReport(r => ({ ...r, ...part }));

  return {
    report,
    write: text => change({ text }),
    setKind: kind => change({ kind }),
    setPicture: picture => change({ picture }),
    setLeftOut: leftOut => change({ leftOut }),
    setAddress: address => change({ address }),
    send: isOnline => change({ stage: isOnline ? "sent" : "kept" }),
    clear: () => setReport(NEW_REPORT),
  };
});

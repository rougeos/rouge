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

export type ReportStage = "writing" | "sending" | "sent" | "kept";

export interface Report {
  readonly text: string;
  readonly picture: Picture;
  readonly address: string;
  readonly stage: ReportStage;
}

export interface ReportController {
  readonly report: Report;
  readonly write: (text: string) => void;
  readonly setPicture: (picture: Picture) => void;
  readonly setAddress: (address: string) => void;
  readonly send: (isOnline: boolean) => void;
  /** A new report: the old one is gone. */
  readonly clear: () => void;
}

//
// Constants.
//

export const NEW_PICTURE: Picture = { isIncluded: true, scope: "screen", cropped: undefined, covers: [] };

export const NEW_REPORT: Report = { text: "", picture: NEW_PICTURE, address: "", stage: "writing" };

const SENDING_MS = 1500;

//
// Controller.
//

export const useReport = controller(function useReport(start: Report = NEW_REPORT): ReportController {
  const [report, setReport] = useState(start);
  const change = (part: Partial<Report>) => setReport(r => ({ ...r, ...part }));

  return {
    report,
    write: text => change({ text }),
    setPicture: picture => change({ picture }),
    setAddress: address => change({ address }),
    send: isOnline => {
      change({ stage: "sending" });
      // Nothing is sent: it only takes a moment, as sending would.
      setTimeout(() => setReport(r => (r.stage === "sending" ? { ...r, stage: isOnline ? "sent" : "kept" } : r)), SENDING_MS);
    },
    clear: () => setReport(NEW_REPORT),
  };
});

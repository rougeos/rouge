// Reporting feedback from the desktop, put to the owner (T1902; the page is
// kit/docs/proposals/report-feedback.md). The first entry is the desktop with the report's window
// open over it, and all the ways in; the others show the window in each state. Nothing is sent:
// every value is made up.
import type { FC } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { Preview } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { Desktop } from "../desktop/desktop.tsx";
import { barFrame } from "../desktop/screen-corners.ts";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";
import { ReportDesk, type DeskShown } from "./reportDesk.tsx";
import { REPORT_HEIGHT, ReportWindow } from "./reportWindow.tsx";
import { NEW_PICTURE, NEW_REPORT, useReport, type Report } from "./useReport.ts";

//
// Constants.
//

const GROUP = "Prototypes/Desktop";
const OPTIONS = { group: GROUP, db: `${FILES}\n${MESSAGES}`, now: NOW, background: "sunken" as const, padding: 24 };
const STATE = { ...OPTIONS, size: "content" as const };

const WRITTEN = "The clock in the menu bar is a minute behind after the computer wakes.";

const TYPED: Report = { ...NEW_REPORT, text: WRITTEN };
const COVERED: Report = {
  ...TYPED,
  picture: { ...NEW_PICTURE, covers: [{ x: 0.72, y: 0.352, w: 0.23, h: 0.045 }, { x: 0.655, y: 0.43, w: 0.3, h: 0.09 }] },
};
const CROPPED: Report = { ...TYPED, picture: { ...NEW_PICTURE, cropped: { x: 0.03, y: 0.05, w: 0.55, h: 0.4 } } };
const NO_PICTURE: Report = { ...TYPED, picture: { ...NEW_PICTURE, isIncluded: false } };
const SENDING: Report = { ...TYPED, stage: "sending" };
const SENT: Report = { ...TYPED, stage: "sent" };
const KEPT: Report = { ...TYPED, stage: "kept" };

//
// Props.
//

interface StillProps {
  readonly start: Report;
  readonly quitApp?: string;
}

interface WayProps {
  readonly shown: DeskShown;
}

//
// Style.
//

const Source = tiwi.view`
  w-[1440px]
  h-[900px]
  overflow-hidden
`;

// The wallpaper round a window that stands by itself.
const Ground = tiwi.view`
  flex
  flex-col
  p-6
  rounded-xl
  corner-continuous
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]
`;

//
// Component.
//

const Still: FC<StillProps> = props => {
  const { start, quitApp } = props;
  const draft = useReport(start);

  return (
    <Ground role="none">
      <ReportWindow draft={draft} isOnline quitApp={quitApp} isActive height={REPORT_HEIGHT} testID="report" onClose={() => {}} />
    </Ground>
  );
};

const Way: FC<WayProps> = props => {
  const { shown } = props;

  return (
    <Preview>
      <Source>
        <ReportDesk isOnline hasNotice={shown === "notice"} initiallyShown={shown} />
      </Source>
    </Preview>
  );
};

//
// Entries.
//

export const ToTry = entry("Desktop: report feedback (to try)", () => {
  const k = useKnobs({
    network: knob<"online" | "offline">("online", ["online", "offline"]),
    appQuit: false,
  });

  return <ReportDesk isOnline={k.network === "online"} hasNotice={k.appQuit} initiallyShown="report" />;
}, { ...OPTIONS, size: "free", center: false, padding: 0 });

export const First = entry("Desktop: report feedback, just opened", () => <Still start={NEW_REPORT} />, STATE);
export const WithText = entry("Desktop: report feedback, with text", () => <Still start={TYPED} />, STATE);
export const Covered = entry("Desktop: report feedback, parts covered", () => <Still start={COVERED} />, STATE);
export const Cropped = entry("Desktop: report feedback, cropped", () => <Still start={CROPPED} />, STATE);
export const NoPicture = entry("Desktop: report feedback, without a picture", () => <Still start={NO_PICTURE} />, STATE);
export const Sending = entry("Desktop: report feedback, sending", () => <Still start={SENDING} />, STATE);
export const Sent = entry("Desktop: report feedback, sent", () => <Still start={SENT} />, STATE);
export const Kept = entry("Desktop: report feedback, no network", () => <Still start={KEPT} />, STATE);
export const FromNotice = entry("Desktop: report feedback, from a notice's Report", () => <Still start={NEW_REPORT} quitApp="Sketch" />, STATE);

export const WayMenu = entry("Desktop: report feedback, from the system menu", () => <Way shown="menu" />, { ...OPTIONS, size: [1488, 948] });
export const WayLauncher = entry("Desktop: report feedback, from the launcher", () => <Way shown="launcher" />, { ...OPTIONS, size: [1488, 948] });
export const WayNotice = entry("Desktop: report feedback, from the notice", () => <Way shown="notice" />, { ...OPTIONS, size: [1488, 948] });

// The picture that the report shows (screen-light.png and screen-dark.png beside this file) is
// drawn from this entry: snapshot-mac --only "picture's source" --scale 1.
export const PictureSource = entry("Desktop: report feedback, the picture's source", () => (
  <Source><Desktop barFrame={barFrame("r10", "black", { w: 1440, h: 28, pad: 16, firstH: 18, lastH: 18 })} testID="source" /></Source>
), { ...OPTIONS, size: [1440, 900], padding: 0, hidden: true });

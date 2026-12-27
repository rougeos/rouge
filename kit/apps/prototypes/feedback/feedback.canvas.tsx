// Reporting feedback from the desktop, put to the owner (T1902; the page is
// kit/docs/proposals/report-feedback.md). The first entry is the desktop with all the ways in and
// the report in either form; the others set the forms, the ways in and the states side by side.
// Nothing is sent: every value is made up.
import type { FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { Column, Preview, Row, SegmentedControl } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { Desktop } from "../desktop/desktop.tsx";
import { barFrame } from "../desktop/screen-corners.ts";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";
import { ReportDesk, type DeskShown, type ReportForm } from "./reportDesk.tsx";
import { ReportDialog } from "./reportDialog.tsx";
import { ReportPanel } from "./reportPanel.tsx";
import { NEW_PICTURE, NEW_REPORT, useReport, type Report } from "./useReport.ts";

//
// Constants.
//

const GROUP = "Prototypes/Desktop";
const OPTIONS = { group: GROUP, db: `${FILES}\n${MESSAGES}`, now: NOW, background: "sunken" as const, padding: 24 };

const WRITTEN = "The clock in the menu bar is a minute behind after the computer wakes.";

const TYPED: Report = { ...NEW_REPORT, text: WRITTEN };
const COVERED: Report = {
  ...TYPED,
  picture: { ...NEW_PICTURE, covers: [{ x: 0.72, y: 0.352, w: 0.23, h: 0.045 }, { x: 0.655, y: 0.43, w: 0.3, h: 0.09 }] },
};
const WINDOW_ONLY: Report = { ...TYPED, picture: { ...NEW_PICTURE, scope: "window" } };
const CROPPED: Report = { ...TYPED, picture: { ...NEW_PICTURE, cropped: { x: 0.03, y: 0.05, w: 0.55, h: 0.4 } } };
const NO_PICTURE: Report = { ...TYPED, picture: { ...NEW_PICTURE, isIncluded: false } };
const SENT: Report = { ...TYPED, stage: "sent" };
const KEPT: Report = { ...TYPED, stage: "kept" };

//
// Props.
//

interface StillProps {
  readonly start: Report;
  readonly caption: string;
  readonly hasKind?: boolean;
  readonly isDetailed?: boolean;
  readonly quitApp?: string;
}

interface DialogStillProps {
  readonly start: Report;
}

interface WayProps {
  readonly shown: DeskShown;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
`;

const Controls = tiwi(Row)`
  flex-wrap
  items-center
  gap-4
`;

const Control = tiwi(Row)`
  items-center
  gap-2
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

const Note = tiwi.text`
  w-[1440px]
  text-xs
  text-tertiary
  whitespace-normal
`;

const Source = tiwi.view`
  w-[1440px]
  h-[900px]
  overflow-hidden
`;

// The wallpaper under a form, for its material to show.
const Wallpaper = tiwi.view`
  relative
  overflow-hidden
  rounded-xl
  corner-continuous
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]
`;

const PanelGround = tiwi(Wallpaper)`
  w-[768px]
  p-6
`;

const DialogGround = tiwi(Wallpaper)`
  w-[560px]
  h-[680px]
`;

const Pair = tiwi(Row)`
  items-start
  gap-6
`;

const Stills = tiwi(Row)`
  w-[1560px]
  flex-wrap
  items-start
  gap-6
`;

const Still = tiwi(Column)`
  gap-1.5
`;

//
// Component.
//

const PanelStill: FC<StillProps> = props => {
  const { start, caption, hasKind, isDetailed, quitApp } = props;
  const draft = useReport(start);
  return (
    <Still role="none">
      <Label>{caption}</Label>
      <PanelGround role="none">
        <ReportPanel draft={draft} hasKind={hasKind} isOnline quitApp={quitApp} isInitiallyDetailed={isDetailed} testID={`still-${caption}`} onClose={() => {}} />
      </PanelGround>
    </Still>
  );
};

const DialogStill: FC<DialogStillProps> = props => {
  const { start } = props;
  const draft = useReport(start);
  return (
    <Still role="none">
      <Label>B: an ordinary dialog</Label>
      <DialogGround role="none">
        <ReportDialog draft={draft} isOnline quitApp={undefined} testID="still-dialog" onClose={() => {}} />
      </DialogGround>
    </Still>
  );
};

const Way: FC<WayProps> = props => {
  const { shown } = props;

  return (
    <Preview>
      <ReportDesk form="panel" hasKind={false} isOnline hasNotice={shown === "notice"} initiallyShown={shown} />
    </Preview>
  );
};

//
// Entries.
//

export const ToTry = entry("Desktop: report feedback (to try)", () => {
  const k = useKnobs({
    form: knob<ReportForm>("panel", ["panel", "dialog"]),
    kind: knob<"without" | "with">("without", ["without", "with"]),
    network: knob<"online" | "offline">("online", ["online", "offline"]),
    notice: knob<"none" | "quit">("none", ["none", "quit"]),
  });
  return (
    <Page>
      <ReportDesk form={k.form} hasKind={k.kind === "with"} isOnline={k.network === "online"} hasNotice={k.notice === "quit"} />
      <Controls>
        <Control>
          <Label>Form</Label>
          <SegmentedControl size="small" label="Form" options={[{ value: "panel", label: "A: panel" }, { value: "dialog", label: "B: dialog" }]} value={k.form} testID="knob-form" onChange={v => setKnobs({ form: v })} />
        </Control>
        <Control>
          <Label>Problem or idea (panel)</Label>
          <SegmentedControl size="small" label="Problem or idea" options={[{ value: "without", label: "Without" }, { value: "with", label: "With" }]} value={k.kind} testID="knob-kind" onChange={v => setKnobs({ kind: v })} />
        </Control>
        <Control>
          <Label>Network</Label>
          <SegmentedControl size="small" label="Network" options={[{ value: "online", label: "Online" }, { value: "offline", label: "Offline" }]} value={k.network} testID="knob-network" onChange={v => setKnobs({ network: v })} />
        </Control>
        <Control>
          <Label>An app quit</Label>
          <SegmentedControl size="small" label="Notice" options={[{ value: "none", label: "No" }, { value: "quit", label: "Show its notice" }]} value={k.notice} testID="knob-notice" onChange={v => setKnobs({ notice: v })} />
        </Control>
      </Controls>
      <Note>Four ways in: Control-Command-/ (press a window first, so that the screen has the keyboard); the asterisk menu at the top start; the launcher (the grid button in the dock, then type "report", "bug" or "problem"); and the notice of an app that quit. In the report: type, drag over the picture to cover, press a cover to remove it, Crop, Screen or Window, the bin to leave the picture out, the line under it to see what else goes. Command-Return sends. Nothing is really sent.</Note>
    </Page>
  );
}, { ...OPTIONS, size: [1488, 1040] });

export const Forms = entry("Desktop: report feedback, the two forms", () => (
  <Preview>
    <Pair>
      <PanelStill start={COVERED} caption="A: a panel over the desktop, two parts covered" />
      <DialogStill start={COVERED} />
    </Pair>
  </Preview>
), { ...OPTIONS, size: [1400, 740] });

export const WayMenu = entry("Desktop: report feedback, from the system menu", () => <Way shown="menu" />, { ...OPTIONS, size: [1488, 948] });
export const WayLauncher = entry("Desktop: report feedback, from the launcher", () => <Way shown="launcher" />, { ...OPTIONS, size: [1488, 948] });
export const WayNotice = entry("Desktop: report feedback, from the notice", () => <Way shown="notice" />, { ...OPTIONS, size: [1488, 948] });
export const WayOpen = entry("Desktop: report feedback, open over the desktop", () => <Way shown="report" />, { ...OPTIONS, size: [1488, 948] });

const STATES = { ...OPTIONS, size: "content" as const };

export const PictureStates = entry("Desktop: report feedback, the picture", () => (
  <Stills>
    <PanelStill start={NEW_REPORT} caption="Just opened" />
    <PanelStill start={WINDOW_ONLY} caption="Only the window in front" />
    <PanelStill start={CROPPED} caption="Cropped to a part" />
    <PanelStill start={NO_PICTURE} caption="Without a picture" />
  </Stills>
), STATES);

export const OtherStates = entry("Desktop: report feedback, what goes with it", () => (
  <Stills>
    <PanelStill start={TYPED} isDetailed caption="What goes with it, opened" />
    <PanelStill start={TYPED} hasKind caption="With the choice of a problem or an idea" />
  </Stills>
), STATES);

export const AfterStates = entry("Desktop: report feedback, after Send, and from a notice", () => (
  <Stills>
    <PanelStill start={SENT} caption="Sent" />
    <PanelStill start={KEPT} caption="No network" />
    <PanelStill start={NEW_REPORT} quitApp="Sketch" caption="Opened from the notice of an app that quit" />
  </Stills>
), STATES);

// The picture that the report shows (screen-light.png and screen-dark.png beside this file) is
// drawn from this entry: snapshot-mac --only "picture's source" --scale 1.
export const PictureSource = entry("Desktop: report feedback, the picture's source", () => (
  <Source><Desktop barFrame={barFrame("r10", "black", { w: 1440, h: 28, pad: 16, firstH: 18, lastH: 18 })} testID="source" /></Source>
), { ...OPTIONS, size: [1440, 900], padding: 0, hidden: true });

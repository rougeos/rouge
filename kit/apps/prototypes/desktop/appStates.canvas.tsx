// An app that does not answer or quit by a fault, in the menu bar until there is a dock (T662;
// kit/docs/proposals/app-states.md): the owner's design round, third iteration, after their answers
// of 2026-12-26 and 2026-12-27. "Not sure we need "not answering" in the menu bar. We can just gray out the
// menus"; "I would only do it when not answering, and only the icons, not text. Also, when an app
// quit unexpectedly, that can be a standard notification in the notification center."; "Still group the two apps
// together in the menu bar. Two icons side by side, one button with a dropdown with sections. The app
// in front also has an icon."
// One desktop that works: the bar's icons, the stuck window, the banner and the clock's column
// answer a press. The apps and what they do are made up.
import { useEffect, useRef, useState, type FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column, Row, SegmentedControl } from "@rouge-kit/components";
import { Desktop } from "./desktop.tsx";
import { DESKTOP_BAR } from "./desktop.canvas.tsx";
import { NotificationBanner } from "./notificationBanner.tsx";
import { NotificationBanners } from "./notificationBanners.tsx";
import { NotificationCenter } from "./notificationCenter.tsx";
import { IN_CENTER, type Notice, type NoticeSource } from "./notifications.ts";
import { QuickControls } from "./quickControls.tsx";
import { barFrame } from "./screen-corners.ts";
import { ScreenMask } from "./screenMask.tsx";
import { StuckAppsItem } from "./stuckAppsItem.tsx";
import { StuckWindow } from "./stuckWindow.tsx";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";

//
// Types.
//

/** The app in front: it answers, it does not, or it has been ended. */
type Front = "answers" | "stuck" | "ended";
/** An app whose window is not in front. */
type Other = "none" | "stuck" | "fault";

//
// Constants.
//

const FIXTURE = `${FILES}\n${MESSAGES}`;
const SCREEN = { w: 1440, h: 900, shownH: 720 } as const;
const COLUMN_W = 392;
const BANNER_TIME = 6000;

const FRONTS: { value: Front; label: string }[] = [
  { value: "answers", label: "Answers" },
  { value: "stuck", label: "Does Not Answer" },
  { value: "ended", label: "Not Running" },
];
const OTHERS: { value: Other; label: string }[] = [
  { value: "none", label: "Answers" },
  { value: "stuck", label: "Does Not Answer" },
  { value: "fault", label: "Quit Unexpectedly" },
];

const FAULT: Notice = {
  id: "fault",
  source: "photos",
  title: "Quit unexpectedly",
  body: "You can open it again.",
  time: "now",
  actions: [{ id: "open", label: "Open" }],
  isUnread: true,
};

const NOTES: readonly string[] = [
  "An app counts as not answering after 3 seconds without an answer. In front, its name and its menus go gray; its icon shows before the status items, and goes when the app answers again. Several apps share one button, with their icons side by side, and its menu has a section for each.",
  "Nothing in the bar says that an app is opening or taking long to open: that waits for the dock.",
];

const noop = () => undefined;

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
`;

const Controls = tiwi(Row)`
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

const Screen = tiwi.view`
  relative
  overflow-hidden
`;

const Note = tiwi.text`
  w-[1440px]
  text-xs
  text-tertiary
  whitespace-normal
`;

//
// Component.
//

const AppStates: FC = () => {
  const k = useKnobs({
    front: knob<Front>("stuck", ["answers", "stuck", "ended"]),
    other: knob<Other>("stuck", ["none", "stuck", "fault"]),
    // For a picture: what is open from the start.
    open: knob<string>("none", ["none", "item", "window", "column"]),
  });
  const [isAsking, setAsking] = useState(false);
  const [isColumnOpen, setColumnOpen] = useState(false);
  const [isBannerShown, setBannerShown] = useState(true);
  const [isDoNotDisturb, setDoNotDisturb] = useState(false);
  const bannerRef = useRef(null);
  const isStuck = k.front === "stuck";
  const isFault = k.other === "fault";
  const stuckApps: NoticeSource[] = [...(isStuck ? ["messages" as const] : []), ...(k.other === "stuck" ? ["photos" as const] : [])];
  const isOpen = isColumnOpen || k.open === "column";
  const frame = { ...barFrame("r16", "black", DESKTOP_BAR)!, ps: 16, pe: 16 };

  useEffect(() => setAsking(false), [k.front]);
  useEffect(() => setBannerShown(true), [k.other]);

  const endFront = () => {
    setAsking(false);
    setKnobs({ front: "ended", open: "none" });
  };
  // Forced to quit, opened again or its notice dismissed: there is nothing more to say of it.
  const endOther = () => setKnobs({ other: "none", open: "none" });
  const setColumn = (isWanted: boolean) => {
    setColumnOpen(isWanted);
    setBannerShown(false);
    setKnobs({ open: "none" });
  };

  return (
    <Page>
      <Controls role="none">
        <Control role="none">
          <Label>Messages, in front</Label>
          <SegmentedControl label="Messages, in front" options={FRONTS} value={k.front} size="small" testID="states-front" onChange={v => setKnobs({ front: v })} />
        </Control>
        <Control role="none">
          <Label>Photos, not in front</Label>
          <SegmentedControl label="Photos, not in front" options={OTHERS} value={k.other} size="small" testID="states-other" onChange={v => setKnobs({ other: v })} />
        </Control>
      </Controls>
      <Screen role="none" style={{ w: SCREEN.w, h: SCREEN.shownH }}>
        <ScreenMask corner="r16" w={SCREEN.w} h={SCREEN.h} shownHeight={SCREEN.shownH}>
          <Desktop
            // Ended, it is another desktop: Files comes to the front.
            key={k.front === "ended" ? "ended" : "running"}
            layout="bar-and-dock"
            barFrame={frame}
            initialFocus={k.front === "ended" ? "files" : "messages"}
            apps={k.front === "ended" ? ["files"] : ["files", "messages"]}
            hasDock={false}
            stuckApp={isStuck ? {
              id: "messages",
              overWindow: (
                <StuckWindow
                  name="Messages"
                  isAsking={isAsking || k.open === "window"}
                  testID="states-window"
                  onPress={() => setAsking(true)}
                  onWait={() => { setAsking(false); setKnobs({ open: "none" }); }}
                  onForceQuit={endFront}
                />
              ),
            } : undefined}
            statusStart={(
              <StuckAppsItem
                key={k.open}
                apps={stuckApps}
                isInitiallyOpen={k.open === "item"}
                testID="states-stuck"
                onForceQuit={app => (app === "messages" ? endFront() : endOther())}
              />
            )}
            clock={{ isOpen, isDoNotDisturb, hasControls: true, onPress: () => setColumn(!isOpen) }}
            crop={{
              width: COLUMN_W,
              isOpen,
              screenWidth: SCREEN.w,
              screenHeight: SCREEN.h,
              onDesktopPress: () => setColumn(false),
              panel: (
                <NotificationCenter
                  design="column"
                  notices={isFault ? [FAULT, ...IN_CENTER] : IN_CENTER}
                  openSources={[]}
                  isDoNotDisturb={isDoNotDisturb}
                  noticeControls="hover"
                  quickControls={<QuickControls isDoNotDisturb={isDoNotDisturb} testID="states-controls" onDoNotDisturb={setDoNotDisturb} />}
                  height={SCREEN.h - frame.h}
                  testID="states-column"
                  onEscape={() => setColumn(false)}
                  onOpen={id => (id === FAULT.id ? endOther() : undefined)}
                  onClear={id => (id === FAULT.id ? endOther() : undefined)}
                  onClearGroup={noop}
                  onClearAll={noop}
                  onToggleGroup={noop}
                  onDoNotDisturb={setDoNotDisturb}
                  onAction={id => (id === FAULT.id ? endOther() : undefined)}
                />
              ),
            }}
            testID="states-desktop"
          />
          <NotificationBanners>
            {isFault && isBannerShown && !isOpen ? (
              <NotificationBanner
                bannerKey="fault"
                notice={FAULT}
                controls="hover"
                motion="both"
                time={BANNER_TIME}
                focusRef={bannerRef}
                onExpire={() => setBannerShown(false)}
                onOpen={endOther}
                onClose={() => setBannerShown(false)}
                onAction={endOther}
              />
            ) : undefined}
          </NotificationBanners>
        </ScreenMask>
      </Screen>
      {NOTES.map(n => <Note key={n}>{n}</Note>)}
    </Page>
  );
};

// The spinner turns by itself, so the first-frame check leaves it out.
export const MenuBarAppStates = entry("Menu bar: an app that does not answer (try)", () => <AppStates />,
  { group: "Prototypes/Desktop", size: [1488, 860], padding: 24, background: "sunken", db: FIXTURE, now: NOW, moving: true });

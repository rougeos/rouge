// What the menu bar says of an app that is opening, does not answer or quit by a fault, until there
// is a dock (T662; kit/docs/proposals/app-states.md), for the owner's design round: the name of the
// app in front, the item for an app with no window, and the page's three questions, each to try.
// One desktop that works: every menu, the stuck window and the questions answer a press. The apps
// and what they do are made up.
import { useEffect, useRef, useState, type FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Dialog, Preview, Row, SegmentedControl } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import type { AppAction, AppInState } from "./app-states.ts";
import { AppStateSign } from "./appStateSign.tsx";
import { Desktop } from "./desktop.tsx";
import { DESKTOP_BAR } from "./desktop.canvas.tsx";
import { NotificationBanner } from "./notificationBanner.tsx";
import type { Notice } from "./notifications.ts";
import { barFrame } from "./screen-corners.ts";
import { ScreenMask } from "./screenMask.tsx";
import { StuckAppName, type StuckNameLook } from "./stuckAppName.tsx";
import { StuckWindow } from "./stuckWindow.tsx";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";

//
// Types.
//

/** The app in front: it answers, it does not, or it has been ended. */
type Front = "answers" | "stuck" | "ended";
type Other = "none" | "opening" | "late" | "stuck" | "ended" | "several";
type Place = "status" | "menus";
/** When Force Quit asks first. */
type Asks = "answering" | "always" | "never";
type OnPress = "asks" | "nothing";
type Fault = "bar" | "notice";

//
// Constants.
//

const FIXTURE = `${FILES}\n${MESSAGES}`;
const SCREEN = { w: 1440, h: 900, shownH: 600 } as const;

const FRONTS: { value: Front; label: string }[] = [
  { value: "answers", label: "Answers" },
  { value: "stuck", label: "Does Not Answer" },
  { value: "ended", label: "Not Running" },
];
const OTHERS: { value: Other; label: string }[] = [
  { value: "none", label: "Nothing to Say" },
  { value: "opening", label: "Opening" },
  { value: "late", label: "Taking Long" },
  { value: "stuck", label: "Not Answering" },
  { value: "ended", label: "Quit by a Fault" },
  { value: "several", label: "With Mail" },
];
const LOOKS: { value: StuckNameLook; label: string }[] = [
  { value: "words", label: "In Words" },
  { value: "mark", label: "With a Mark" },
];
const PLACES: { value: Place; label: string }[] = [
  { value: "status", label: "By the Status" },
  { value: "menus", label: "After the Menus" },
];
const ASKS: { value: Asks; label: string }[] = [
  { value: "answering", label: "While It Answers" },
  { value: "always", label: "Always" },
  { value: "never", label: "Never" },
];
const PRESSES: { value: OnPress; label: string }[] = [
  { value: "asks", label: "Asks" },
  { value: "nothing", label: "Does Nothing" },
];
const FAULTS: { value: Fault; label: string }[] = [
  { value: "bar", label: "In the Bar" },
  { value: "notice", label: "And a Notification" },
];

const NAME = "Messages";

const OTHER_APPS: Record<Other, readonly AppInState[]> = {
  none: [],
  opening: [{ id: "photos", name: "Photos", state: "opening" }],
  late: [{ id: "photos", name: "Photos", state: "late" }],
  stuck: [{ id: "photos", name: "Photos", state: "stuck" }],
  ended: [{ id: "photos", name: "Photos", state: "ended" }],
  several: [{ id: "photos", name: "Photos", state: "late" }, { id: "mail", name: "Mail", state: "ended" }],
};

const FAULT_NOTICE: Notice = {
  id: "fault",
  source: "photos",
  title: "Photos quit unexpectedly",
  body: "You can open it again.",
  time: "now",
  actions: [{ id: "open", label: "Open" }],
};

const NOTES: readonly string[] = [
  "An app in front that does not answer for 3 seconds says so by its name, and a press on the name offers Force Quit. Its menus come from the app and cannot act: with the words they go until it answers, with the mark they stay, faint.",
  "An app with no window has an item of its own once it has been opening for 1 second. It is taking long after 10. By the status (my pick), it moves nothing when it comes or goes; after the menus, it moves with each app that comes to the front.",
  "When there is a dock, its icons say this and the item goes. The name stays.",
];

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

const Screen = tiwi.view`
  relative
  overflow-hidden
`;

const Over = tiwi.view`
  absolute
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
    other: knob<Other>("late", ["none", "opening", "late", "stuck", "ended", "several"]),
    look: knob<StuckNameLook>("words", ["words", "mark"]),
    place: knob<Place>("status", ["status", "menus"]),
    asks: knob<Asks>("answering", ["answering", "always", "never"]),
    press: knob<OnPress>("asks", ["asks", "nothing"]),
    fault: knob<Fault>("bar", ["bar", "notice"]),
    // For a picture: what is open from the start.
    open: knob<string>("none", ["none", "name", "item", "window", "question"]),
  });
  const [isAskingWindow, setAskingWindow] = useState(false);
  const [isAskingQuit, setAskingQuit] = useState(false);
  const [isNoticeShown, setNoticeShown] = useState(true);
  const noticeRef = useRef(null);
  // The apps of the item the person has dealt with, until the switch says another case.
  const [dealtWith, setDealtWith] = useState<readonly string[]>([]);
  const others = OTHER_APPS[k.other].filter(app => !dealtWith.includes(app.id));
  const isStuck = k.front === "stuck";
  const isWindowAsking = isStuck && (isAskingWindow || k.open === "window");
  const isQuitAsking = k.front !== "ended" && (isAskingQuit || k.open === "question");

  useEffect(() => setAskingWindow(false), [k.front, k.press]);
  useEffect(() => setNoticeShown(true), [k.other, k.fault]);
  useEffect(() => setDealtWith([]), [k.other]);

  const end = () => {
    setAskingWindow(false);
    setAskingQuit(false);
    setKnobs({ front: "ended", open: "none" });
  };
  const forceQuit = () => {
    const isAsked = k.asks === "always" || (k.asks === "answering" && !isStuck);
    if (isAsked) {
      setAskingQuit(true);
    } else {
      end();
    }
  };
  // Whatever is chosen for an app, the bar has nothing more to say of it.
  const act = (_action: AppAction, id: string) => {
    setDealtWith([...dealtWith, id]);
    setKnobs({ open: "none", ...(others.length === 1 ? { other: "none" } : {}) });
  };
  const sign = others.length > 0 ? (
    <AppStateSign key={`${k.other}-${k.open}`} apps={others} isInitiallyOpen={k.open === "item"} testID="states-item" onAction={act} />
  ) : undefined;

  return (
    <Page>
      <Controls role="none">
        <Control role="none">
          <Label>Messages, in front</Label>
          <SegmentedControl label="Messages, in front" options={FRONTS} value={k.front} size="small" testID="states-front" onChange={v => setKnobs({ front: v })} />
        </Control>
        <Control role="none">
          <Label>Photos, no window</Label>
          <SegmentedControl label="Photos, no window" options={OTHERS} value={k.other} size="small" testID="states-other" onChange={v => setKnobs({ other: v })} />
        </Control>
      </Controls>
      <Controls role="none">
        <Control role="none">
          <Label>The name</Label>
          <SegmentedControl label="The name" options={LOOKS} value={k.look} size="small" testID="states-look" onChange={v => setKnobs({ look: v })} />
        </Control>
        <Control role="none">
          <Label>The item</Label>
          <SegmentedControl label="The item" options={PLACES} value={k.place} size="small" testID="states-place" onChange={v => setKnobs({ place: v })} />
        </Control>
      </Controls>
      <Controls role="none">
        <Control role="none">
          <Label>1. Force Quit asks first</Label>
          <SegmentedControl label="Force Quit asks first" options={ASKS} value={k.asks} size="small" testID="states-asks" onChange={v => setKnobs({ asks: v })} />
          <Button size="small" isDisabled={k.front === "ended"} testID="states-quit" onPress={forceQuit}>Force Quit Messages</Button>
        </Control>
        <Control role="none">
          <Label>2. A press on the stuck window</Label>
          <SegmentedControl label="A press on the stuck window" options={PRESSES} value={k.press} size="small" testID="states-press" onChange={v => setKnobs({ press: v })} />
        </Control>
        <Control role="none">
          <Label>3. A fault is said</Label>
          <SegmentedControl label="A fault is said" options={FAULTS} value={k.fault} size="small" testID="states-fault" onChange={v => setKnobs({ fault: v })} />
        </Control>
      </Controls>
      <Screen role="none" style={{ w: SCREEN.w, h: SCREEN.shownH }}>
        <ScreenMask corner="r16" w={SCREEN.w} h={SCREEN.h} shownHeight={SCREEN.shownH}>
          <Desktop
            // Ended, it is another desktop: Files comes to the front.
            key={k.front === "ended" ? "ended" : "running"}
            layout="bar-and-dock"
            barFrame={barFrame("r16", "black", DESKTOP_BAR)}
            initialFocus={k.front === "ended" ? "files" : "messages"}
            apps={k.front === "ended" ? ["files"] : ["files", "messages"]}
            hasDock={false}
            stuckApp={isStuck ? {
              id: "messages",
              name: <StuckAppName key={`${k.look}-${k.open}`} name={NAME} look={k.look} isInitiallyOpen={k.open === "name"} testID="states-name" onForceQuit={forceQuit} />,
              hasFaintMenus: k.look === "mark",
              overWindow: (
                <StuckWindow
                  name={NAME}
                  isAsking={isWindowAsking}
                  testID="states-window"
                  onPress={() => setAskingWindow(k.press === "asks")}
                  onWait={() => { setAskingWindow(false); setKnobs({ open: "none" }); }}
                  onForceQuit={end}
                />
              ),
            } : undefined}
            menusEnd={k.place === "menus" ? sign : undefined}
            statusStart={k.place === "status" ? sign : undefined}
            testID="states-desktop"
          />
        </ScreenMask>
        {k.other === "ended" && k.fault === "notice" && isNoticeShown ? (
          <Over role="none" style={{ abs: [SCREEN.w - 360 - 12, DESKTOP_BAR.h + 12], w: 360 }}>
            <NotificationBanner bannerKey="fault" notice={FAULT_NOTICE} controls="always" time={6000} focusRef={noticeRef} onExpire={() => setNoticeShown(false)} onOpen={() => act("open", "photos")} onClose={() => setNoticeShown(false)} onAction={() => act("open", "photos")} />
          </Over>
        ) : undefined}
        {isQuitAsking ? (
          <Over role="none" style={{ abs: [0, DESKTOP_BAR.h], w: SCREEN.w, h: SCREEN.shownH - DESKTOP_BAR.h }}>
            <Preview>
              <Dialog
                title={t`Force Quit?`}
                description={isStuck
                  ? t`${NAME} is not answering. What it has not saved is lost if you force it to quit.`
                  : t`${NAME} still answers, and it says: “Sending 3 pictures”. That work is lost if you force it to quit.`}
                confirmLabel={t`Force Quit`}
                isDestructive
                testID="states-question"
                onConfirm={end}
                onCancel={() => { setAskingQuit(false); setKnobs({ open: "none" }); }}
              />
            </Preview>
          </Over>
        ) : undefined}
      </Screen>
      {NOTES.map(n => <Note key={n}>{n}</Note>)}
    </Page>
  );
};

// The spinner turns by itself, so the first-frame check leaves it out.
export const MenuBarAppStates = entry("Menu bar: an app that does not answer (try)", () => <AppStates />,
  { group: "Prototypes/Desktop", size: [1488, 860], padding: 24, background: "sunken", db: FIXTURE, now: NOW, moving: true });

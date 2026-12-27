// The apps that keep the screen on, on the Control Center's Keep Awake tile (T868; the owner,
// 2026-12-27, of two ways: "Yeah let's go with 1."). The tile names the app, a press stops it and the
// next one allows it again; its menu has each app. Over made-up apps: the first entry shows each
// case, in the second the tile works, in the column the clock opens. The Control Center is the
// approved one (kit/design/notifications.md, section 15).
import { useState, type FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { Column, Preview, Row, SegmentedControl } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { Desktop } from "./desktop.tsx";
import { NotificationCenter } from "./notificationCenter.tsx";
import { IN_CENTER } from "./notifications.ts";
import { QuickControls, type AwakeApp, type QuickDetailKind } from "./quickControls.tsx";
import { barFrame, type BarMetrics } from "./screen-corners.ts";
import { ScreenMask } from "./screenMask.tsx";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";

//
// Types.
//

type Case = "one" | "two" | "stopped" | "none";

interface Shown {
  readonly caption: string;
  readonly apps: readonly AwakeApp[];
  readonly menu?: QuickDetailKind;
}

//
// Constants.
//

const GROUP = "Prototypes/Desktop";

const SCREEN_W = 1440;
const SCREEN_H = 900;
const COLUMN_W = 392;

/** The bar's metrics, as the desktop entries measure them (desktop.canvas.tsx). */
const BAR: BarMetrics = { w: SCREEN_W, h: 28, pad: 16, firstH: 18, lastH: 18 };

const app = (name: string, isStopped = false): AwakeApp => ({ id: `org.example.${name}`, name, isStopped });

// Made up: no real app.
const CASES: Readonly<Record<Case, { readonly label: string; readonly apps: readonly AwakeApp[] }>> = {
  one: { label: "One app", apps: [app("Cinema")] },
  two: { label: "Two apps", apps: [app("Cinema"), app("Slides")] },
  stopped: { label: "One app, stopped", apps: [app("Cinema", true)] },
  none: { label: "No app", apps: [] },
};
const CASE_ORDER: readonly Case[] = ["one", "two", "stopped", "none"];

const SHOWN: readonly Shown[] = [
  { caption: "One app keeps the screen on", apps: CASES.one.apps },
  { caption: "Two apps", apps: CASES.two.apps },
  { caption: "After a press on the tile: stopped", apps: CASES.stopped.apps },
  { caption: "The chevron's menu, one of two stopped", apps: [app("Cinema"), app("Slides", true)], menu: "awake" },
];

const noop = () => undefined;

//
// Props.
//

interface ScreenProps {
  readonly apps: readonly AwakeApp[];
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-5
`;

const Panes = tiwi(Row)`
  items-start
  gap-4
`;

const Pane = tiwi(Column)`
  gap-1
`;

// The column's black, as the Control Center's own entries draw it (controlCenter.canvas.tsx). The
// open menu reaches past it, at its end and below: the page has room for that.
const Black = tiwi(Column)`
  w-[360px]
  h-[432px]
  px-4
  pt-3
  bg-black
  rounded-xl
`;

const Controls = tiwi(Row)`
  items-center
  gap-4
`;

const ScreenBox = tiwi.view`
  relative
  overflow-hidden
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

const Cases: FC = () => (
  <Panes>
    {SHOWN.map(({ caption, apps, menu }, i) => (
      <Pane key={caption}>
        <Caption>{caption}</Caption>
        <Black appearance="dark">
          <QuickControls
            isDoNotDisturb={false}
            initialMenu={menu}
            initialAwakeApps={apps}
            testID={`ka-${i}`}
            onDoNotDisturb={noop}
          />
        </Black>
      </Pane>
    ))}
  </Panes>
);

/** The laptop's screen with the column open: the clock closes and opens it. */
const Screen: FC<ScreenProps> = props => {
  const { apps } = props;
  const [isOpen, setIsOpen] = useState(true);
  const [isDoNotDisturb, setIsDoNotDisturb] = useState(false);
  // The bar's ends as the column's own entries have them (notificationsOnBlack.canvas.tsx).
  const frame = { ...barFrame("r16", "black", BAR)!, ps: 16, pe: 16 };
  const toggle = () => setIsOpen(!isOpen);
  const close = () => setIsOpen(false);

  return (
    <ScreenBox role="none" style={{ w: SCREEN_W, h: SCREEN_H }}>
      <ScreenMask corner="r16" w={SCREEN_W} h={SCREEN_H}>
        <Desktop
          layout="bar-and-dock"
          barFrame={frame}
          clock={{ isOpen, isDoNotDisturb, hasControls: true, onPress: toggle }}
          crop={{
            width: COLUMN_W,
            isOpen,
            screenWidth: SCREEN_W,
            screenHeight: SCREEN_H,
            onDesktopPress: close,
            panel: (
              <NotificationCenter
                design="column"
                notices={IN_CENTER}
                openSources={[]}
                isDoNotDisturb={isDoNotDisturb}
                noticeControls="hover"
                quickControls={(
                  <QuickControls
                    isDoNotDisturb={isDoNotDisturb}
                    initialAwakeApps={apps}
                    testID="ka-cc"
                    onDoNotDisturb={setIsDoNotDisturb}
                  />
                )}
                height={SCREEN_H - frame.h}
                testID="ka-panel"
                onEscape={close}
                onOpen={noop}
                onClear={noop}
                onClearGroup={noop}
                onClearAll={noop}
                onToggleGroup={noop}
                onDoNotDisturb={setIsDoNotDisturb}
                onAction={noop}
              />
            ),
          }}
          testID="ka"
        />
      </ScreenMask>
    </ScreenBox>
  );
};

//
// Entries.
//

export const EachCase = entry("Control Center: screen kept on", () => (
  <Preview>
    <Cases />
  </Preview>
), { group: GROUP, size: [4 * 360 + 3 * 16 + 48 + 130, 580], padding: 24, background: "sunken" });

export const ToTry = entry("Control Center: screen kept on (to try)", () => {
  const k = useKnobs({
    apps: knob<Case>("one", CASE_ORDER),
  });

  return (
    <Page>
      <Controls>
        <SegmentedControl
          label="Apps"
          options={CASE_ORDER.map(c => ({ value: c, label: CASES[c].label }))}
          value={k.apps}
          size="small"
          testID="ka-apps"
          onChange={v => setKnobs({ apps: v })}
        />
      </Controls>
      <Screen key={k.apps} apps={CASES[k.apps].apps} />
    </Page>
  );
}, { group: GROUP, size: [SCREEN_W + 48, SCREEN_H + 24 + 20 + 48], padding: 24, background: "sunken", db: `${FILES}\n${MESSAGES}`, now: NOW });

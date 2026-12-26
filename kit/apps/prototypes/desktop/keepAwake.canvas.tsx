// The apps that keep the screen on, in the Control Center and not in the menu bar (T868, a design
// round; the owner, 2026-12-26, on a sign in the bar: "I'm not sure I'm a fan of this being always
// visible. Can we explore this as a tile in control center instead?"). Two ways, over made-up apps:
// the Keep Awake tile says which app does it, or the apps have a tile of their own that is there
// only while one asks. The first entry shows both in each case; in the second they work, in the
// column on black (notificationsOnBlack.canvas.tsx).
import { useState, type FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { Column, Row, SegmentedControl } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { Desktop } from "./desktop.tsx";
import { NotificationCenter } from "./notificationCenter.tsx";
import { IN_CENTER } from "./notifications.ts";
import { QuickControls, type AwakeApp, type AwakeLook, type QuickDetailKind } from "./quickControls.tsx";
import { barFrame, cornerRadius, type BarMetrics } from "./screen-corners.ts";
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
  readonly detail?: QuickDetailKind;
}

//
// Constants.
//

const GROUP = "Prototypes/Desktop";

const SCREEN_W = 1440;
const SCREEN_H = 900;
const COLUMN_W = 360;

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
  { caption: "What the chevron opens, one of two stopped", apps: [app("Cinema"), app("Slides", true)], detail: "awake" },
];

const LOOKS: Readonly<Record<AwakeLook, { readonly label: string; readonly title: string }>> = {
  shared: { label: "1: on Keep Awake", title: "1. The Keep Awake tile names the app" },
  own: { label: "2: a tile of its own", title: "2. A tile of its own, under the volume, only while an app asks" },
};
const LOOK_ORDER: readonly AwakeLook[] = ["shared", "own"];

const noop = () => undefined;

//
// Props.
//

interface ChoiceProps {
  readonly look: AwakeLook;
}

interface ScreenProps {
  readonly look: AwakeLook;
  readonly apps: readonly AwakeApp[];
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-5
`;

const Section = tiwi(Column)`
  gap-2
`;

const Panes = tiwi(Row)`
  items-start
  gap-4
`;

const Pane = tiwi(Column)`
  gap-1
`;

// The column's black, as the Control Center's own entries draw it (controlCenter.canvas.tsx).
const Black = tiwi(Column)`
  w-[360px]
  px-4
  pt-3
  bg-black
  rounded-xl

  ${{
    look: {
      shared: "h-[432px]",
      own: "h-[496px]",
    },
  }}
`;

const Controls = tiwi(Row)`
  items-center
  gap-4
`;

const ScreenBox = tiwi.view`
  relative
  overflow-hidden
`;

const Title = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

const Choice: FC<ChoiceProps> = props => {
  const { look } = props;

  return (
    <Section>
      <Title>{LOOKS[look].title}</Title>
      <Panes>
        {SHOWN.map(({ caption, apps, detail }, i) => (
          <Pane key={caption}>
            <Caption>{caption}</Caption>
            <Black appearance="dark" $look={look}>
              <QuickControls
                layout="pairs"
                isDoNotDisturb={false}
                initialDetail={detail}
                initialAwakeApps={apps}
                awakeLook={look}
                testID={`ka-${look}-${i}`}
                onDoNotDisturb={noop}
              />
            </Black>
          </Pane>
        ))}
      </Panes>
    </Section>
  );
};

/** The laptop's screen with the column open: the icon before the clock closes and opens it. */
const Screen: FC<ScreenProps> = props => {
  const { look, apps } = props;
  const [isOpen, setIsOpen] = useState(true);
  const [isDoNotDisturb, setIsDoNotDisturb] = useState(false);
  const frame = barFrame("r16", "black", BAR)!;
  const toggle = () => setIsOpen(!isOpen);
  const close = () => setIsOpen(false);

  return (
    <ScreenBox role="none" style={{ w: SCREEN_W, h: SCREEN_H }}>
      <ScreenMask corner="r16" w={SCREEN_W} h={SCREEN_H}>
        <Desktop
          layout="bar-and-dock"
          barFrame={frame}
          clock={{ isOpen: false, isDoNotDisturb, onPress: toggle }}
          controlCenter={{ isOpen, onPress: toggle }}
          crop={{
            width: COLUMN_W,
            isOpen,
            screenWidth: SCREEN_W,
            screenHeight: SCREEN_H,
            edgeRadius: cornerRadius("r16"),
            motion: undefined,
            isDockRecentered: false,
            onDesktopPress: close,
            panel: (
              <NotificationCenter
                design="column"
                isControlsFirst
                notices={IN_CENTER}
                openSources={[]}
                isDoNotDisturb={isDoNotDisturb}
                noticeControls="hover"
                noticeLook="under-app"
                quickControls={(
                  <QuickControls
                    layout="pairs"
                    isDoNotDisturb={isDoNotDisturb}
                    initialAwakeApps={apps}
                    awakeLook={look}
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

export const ToChoose = entry("Control Center: screen kept on (to choose)", () => (
  <Page>
    {LOOK_ORDER.map(look => <Choice key={look} look={look} />)}
  </Page>
), { group: GROUP, size: [4 * 360 + 3 * 16 + 48, 1080], padding: 24, background: "sunken" });

export const ToTry = entry("Control Center: screen kept on (to try)", () => {
  const k = useKnobs({
    apps: knob<Case>("one", CASE_ORDER),
    look: knob<AwakeLook>("shared", LOOK_ORDER),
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
        <SegmentedControl
          label="Tile"
          options={LOOK_ORDER.map(v => ({ value: v, label: LOOKS[v].label }))}
          value={k.look}
          size="small"
          testID="ka-look"
          onChange={v => setKnobs({ look: v })}
        />
      </Controls>
      <Screen key={`${k.apps}-${k.look}`} look={k.look} apps={CASES[k.apps].apps} />
    </Page>
  );
}, { group: GROUP, size: [SCREEN_W + 48, SCREEN_H + 24 + 20 + 48], padding: 24, background: "sunken", db: `${FILES}\n${MESSAGES}`, now: NOW });

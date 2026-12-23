// The menu bar's sign that an app keeps the screen on (T868), over made-up apps: a design round
// with the owner. The first entry shows what is to choose, all at once: the sign (1 or 2) and its
// menu (A or B). The second is the top of the laptop's screen, where the menu works: stopping an
// app and allowing it again change what the sign says.
import { useState, type FC, type ReactNode } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { Preview, SegmentedControl } from "@rouge-kit/components";
import { fake, Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { AwakeSign, type AwakeLook, type AwakeMenu } from "./awakeSign.tsx";
import { TopBar } from "./topBar.tsx";
import { useAwakeApps, type AwakeApp } from "./useAwakeApps.ts";
import { useBattery } from "./useBattery.ts";
import { useClock } from "./useClock.ts";
import { useFocusedApp } from "./useFocusedApp.ts";

//
// Types.
//

type Case = "one" | "three" | "someStopped" | "allStopped" | "none";

//
// Constants.
//

const GROUP = "Desktop/Menu bar";

/** Thursday, January 15, 2026, 4:40 PM in UTC, as the bar's other entries. */
const NOW = Date.UTC(2026, 0, 15, 16, 40);

const app = (name: string, isStopped = false): AwakeApp => ({ id: `org.example.${name}`, name, isStopped });

// Made up: no real app.
const CASES: Readonly<Record<Case, { readonly label: string; readonly apps: readonly AwakeApp[] }>> = {
  one: { label: "One app", apps: [app("Cinema")] },
  three: { label: "Three apps", apps: [app("Cinema"), app("Meetings"), app("Slides")] },
  someStopped: { label: "Three apps, one stopped", apps: [app("Cinema"), app("Meetings", true), app("Slides")] },
  allStopped: { label: "One app, stopped", apps: [app("Cinema", true)] },
  none: { label: "No app", apps: [] },
};

/** The cases that are enough to choose by. */
const SHOWN: readonly Case[] = ["one", "someStopped", "allStopped"];
const CASE_ORDER: readonly Case[] = ["one", "three", "someStopped", "allStopped", "none"];

const LOOKS: Readonly<Record<AwakeLook, string>> = { icon: "1: the cup alone", name: "2: the cup and the name" };
const MENUS: Readonly<Record<AwakeMenu, string>> = { checks: "A: check marks", words: "B: a line and an action" };

//
// Props.
//

interface BarProps {
  readonly apps: readonly AwakeApp[];
  readonly look: AwakeLook;
  readonly menu: AwakeMenu;
  readonly isOpen?: boolean;
  /** The sign's test id, which its menu opens from: one of its own for each bar in an entry. */
  readonly signID?: string;
  /** What is under the bar. */
  readonly children?: ReactNode;
}

interface ChoicesProps {
  readonly title: string;
  readonly look: AwakeLook;
  readonly menu: AwakeMenu;
  readonly isOpen: boolean;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-6
`;

const Section = tiwi.view`
  flex
  flex-col
  gap-2
`;

const Cells = tiwi.view`
  flex
  flex-row
  gap-20
`;

const Cell = tiwi.view`
  flex
  flex-col
  gap-1
  w-[348px]
`;

// A corner of the screen: the bar, and a strip of the wallpaper for the menu to open over.
const Corner = tiwi.view`
  flex
  flex-col
  overflow-hidden
  bg-black

  ${{
    room: {
      bar: "h-[44px]",
      checks: "h-[196px]",
      words: "h-[256px]",
    },
  }}
`;

// The top of the laptop's screen, at its width.
const ScreenTop = tiwi.view`
  flex
  flex-col
  w-[1463px]
  h-[320px]
  overflow-hidden
  bg-black
`;

// The wallpaper in its rounded area under the bar, as topBar.canvas.tsx draws it.
const Wallpaper = tiwi.view`
  grow
  rounded-t-[16px]
  corner-continuous
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]
`;

const Controls = tiwi.view`
  flex
  flex-row
  items-center
  gap-4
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

const Bar: FC<BarProps> = props => {
  const { apps: initial, look, menu, isOpen, signID, children } = props;
  const [apps, setApps] = useState(initial);

  const mark = (id: string, isStopped: boolean) => setApps(was => was.map(a => (a.id === id ? { ...a, isStopped } : a)));

  return (
    <Fakes
      fakes={[
        fake(useFocusedApp, () => ({ app: { appId: "com.rougeos.Files", title: "Files" } })),
        fake(useClock, () => ({ now: NOW, offset: 0 })),
        fake(useBattery, () => ({ battery: { level: 82, state: "discharging" } })),
        fake(useAwakeApps, () => ({ apps, stop: id => mark(id, true), allow: id => mark(id, false) })),
      ]}
    >
      <TopBar status={<AwakeSign look={look} menu={menu} isInitiallyOpen={isOpen} testID={signID} />} />
      {children}
    </Fakes>
  );
};

const Choices: FC<ChoicesProps> = props => {
  const { title, look, menu, isOpen } = props;

  return (
    <Section>
      <Title>{title}</Title>
      <Cells>
        {SHOWN.map(c => (
          <Cell key={c}>
            <Caption>{CASES[c].label}</Caption>
            <Corner role="none" $room={isOpen ? menu : "bar"}>
              <Bar apps={CASES[c].apps} look={look} menu={menu} isOpen={isOpen} signID={`awake-${look}-${isOpen ? menu : "closed"}-${c}`}>
                <Wallpaper role="none" />
              </Bar>
            </Corner>
          </Cell>
        ))}
      </Cells>
    </Section>
  );
};

//
// Entries.
//

export const ToChoose = entry("Screen kept on: what to choose", () => (
  <Preview>
    <Page>
      <Choices title="Sign 1: the cup alone" look="icon" menu="checks" isOpen={false} />
      <Choices title="Sign 2: the cup and the name" look="name" menu="checks" isOpen={false} />
      <Choices title="Menu A: a check mark for each app, and one action for all" look="icon" menu="checks" isOpen />
      <Choices title="Menu B: a line and an action for each app" look="icon" menu="words" isOpen />
    </Page>
  </Preview>
), { group: GROUP, size: [3 * 348 + 3 * 80 + 48, 800], padding: 24, background: "sunken" });

export const ToTry = entry("Screen kept on: to try", () => {
  const k = useKnobs({
    apps: knob<Case>("one", CASE_ORDER),
    look: knob<AwakeLook>("icon", ["icon", "name"]),
    menu: knob<AwakeMenu>("checks", ["checks", "words"]),
  });

  return (
    <Page>
      <Controls>
        <SegmentedControl
          label="Apps"
          options={CASE_ORDER.map(c => ({ value: c, label: CASES[c].label }))}
          value={k.apps}
          size="small"
          testID="awake-apps"
          onChange={v => setKnobs({ apps: v })}
        />
        <SegmentedControl
          label="Sign"
          options={(["icon", "name"] as const).map(v => ({ value: v, label: LOOKS[v] }))}
          value={k.look}
          size="small"
          testID="awake-look"
          onChange={v => setKnobs({ look: v })}
        />
        <SegmentedControl
          label="Menu"
          options={(["checks", "words"] as const).map(v => ({ value: v, label: MENUS[v] }))}
          value={k.menu}
          size="small"
          testID="awake-menu"
          onChange={v => setKnobs({ menu: v })}
        />
      </Controls>
      <ScreenTop role="none">
        <Bar key={k.apps} apps={CASES[k.apps].apps} look={k.look} menu={k.menu}>
          <Wallpaper role="none" />
        </Bar>
      </ScreenTop>
    </Page>
  );
}, { group: GROUP, size: [1463 + 48, 24 + 24 + 320 + 48], padding: 24, background: "sunken" });

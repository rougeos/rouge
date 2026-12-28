// The Control Center on the column's black (T203, stage two; quickControls.tsx), as the owner
// approved it on 2026-12-26: live, as it sits at the top of the column (360 pt wide, the bar's
// black, the dark treatment); a tile in each of its states; and a setting's menu open. The research
// and the reasons: kit/design/notifications.md, section 14. Every value is made up.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { wifi } from "@rouge-kit/icons";
import { Column, Preview, Row, type MenuEntry } from "@rouge-kit/components";
import { QuickControls, type QuickDetailKind } from "./quickControls.tsx";
import { QuickTile, type QuickTileState } from "@rouge-kit/shell-controls/quickTile";

//
// Constants.
//

const GROUP = "Prototypes/Desktop";

const NOTES = [
  "The Control Center, at the top of the column the clock opens, as the owner approved it on 2026-12-26 (T193, T203; D210). Its values, and the owner's words for each: kit/design/notifications.md, sections 14 and 15.",
  "A press on a tile toggles its setting. On, it is filled with the accent; off, it sits on the black's lightest fill. Its state is the line under its name.",
  "A tile with more to it has a chevron, a button of its own, that opens the setting's menu: the same menu as its item in the bar.",
  "The brightness and the volume are the system overlay turned over. A press or a drag sets the level, and the arrows move it by 5%. The round button beside the volume chooses the output.",
  "The keyboard: Tab enters the tiles once, and the arrows move among them and their chevrons. Space toggles a tile; Space or Return on a chevron opens its menu, and Escape returns to the chevron.",
  "Still open: which tiles come by default and in what order, an edit mode, and whether a long press on a tile opens its menu too.",
];

const STATES: { state: QuickTileState; label: string; status: string }[] = [
  { state: "on", label: "On", status: "Home" },
  { state: "off", label: "Off", status: "Off" },
  { state: "busy", label: "Busy", status: "Turning On…" },
  { state: "unavailable", label: "Unavailable", status: "No adapter" },
];

const DETAILS: { detail: QuickDetailKind; caption: string }[] = [
  { detail: "wifi", caption: "Wi-Fi's menu, from its chevron: turning it off, the networks with a check on the one in use, and Wi-Fi Settings; the same menu as the Wi-Fi item in the bar." },
  { detail: "output", caption: "The output device's menu, from the round button beside the volume." },
  { detail: "accessibility", caption: "Accessibility's menu: the aids most often turned on and off, each checked while on." },
];

// The tile's menu in the states entry.
const STATE_MENU: MenuEntry[] = [{ value: "settings", label: "Wi-Fi Settings…" }];

//
// Style.
//

const Layout = tiwi(Row)`
  items-start
  gap-6
`;

const Panes = tiwi(Row)`
  items-start
  gap-4
`;

const Pane = tiwi(Column)`
  gap-2
`;

const Caption = tiwi.text`
  w-[360px]
  text-xs
  text-secondary
  whitespace-normal
`;

const Notes = tiwi(Column)`
  w-[392px]
  gap-3
`;

const Note = tiwi.text`
  w-[392px]
  text-xs
  text-secondary
  whitespace-normal
`;

// The column's black, as beside the cropped desktop: the bar's black in both appearances, its
// content in the dark treatment, 16 pt in from each side.
const Black = tiwi(Column)`
  w-[360px]
  h-[540px]
  px-4
  pt-3
  bg-black
  rounded-xl
`;

const StateGrid = tiwi(Column)`
  gap-3
  p-4
  bg-black
  rounded-xl
`;

const StateRow = tiwi(Row)`
  items-center
  gap-3
`;

const StateName = tiwi.text`
  w-24
  text-xs
  text-secondary
`;

const TileBox = tiwi(Row)`
  w-[160px]
`;

//
// Component.
//

const noop = () => undefined;

const Live: FC = () => {
  const [isDoNotDisturb, setIsDoNotDisturb] = useState(false);
  return (
    <Layout>
      <Black appearance="dark" testID="cc-live">
        <QuickControls isDoNotDisturb={isDoNotDisturb} testID="cc-live-controls" onDoNotDisturb={setIsDoNotDisturb} />
      </Black>
      <Notes>
        {NOTES.map(n => <Note key={n}>{n}</Note>)}
      </Notes>
    </Layout>
  );
};

const States: FC = () => (
  <StateGrid appearance="dark">
    {STATES.map(s => (
      <StateRow key={s.state}>
        <StateName>{s.label}</StateName>
        <TileBox>
          <QuickTile
            label="Wi-Fi"
            status={s.status}
            icon={wifi}
            state={s.state}
            menuLabel="Wi-Fi Options"
            menu={STATE_MENU}
            testID={`cc-state-${s.state}`}
            onToggle={noop}
            onMenu={noop}
          />
        </TileBox>
      </StateRow>
    ))}
  </StateGrid>
);

// Shown open in a preview: neither modal nor the system's own menu, so the canvas keeps its controls.
const Details: FC = () => (
  <Preview>
    <Panes>
      {DETAILS.map(d => (
        <Pane key={d.detail}>
          <Black appearance="dark">
            <QuickControls isDoNotDisturb={false} initialMenu={d.detail} testID={`cc-detail-${d.detail}`} onDoNotDisturb={noop} />
          </Black>
          <Caption>{d.caption}</Caption>
        </Pane>
      ))}
    </Panes>
  </Preview>
);

const OPTIONS = { group: GROUP, padding: 24, background: "sunken" as const };

export const ControlCenterLive = entry("Desktop: Control Center", () => <Live />, { ...OPTIONS, size: [840, 760] });

export const ControlCenterStates = entry("Desktop: Control Center, a tile's states", () => <States />, { ...OPTIONS, size: [360, 400] });

export const ControlCenterDetails = entry("Desktop: Control Center, a menu open", () => <Details />, { ...OPTIONS, size: [1200, 660] });

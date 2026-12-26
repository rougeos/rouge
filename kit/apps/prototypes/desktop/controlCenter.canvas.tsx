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
import { QuickTile, type QuickTileState } from "./quickTile.tsx";

//
// Constants.
//

const GROUP = "Prototypes/Desktop";

const NOTES = [
  "The Control Center (T193, the owner's option 2, and T203): tiles for Bluetooth, night light, Do Not Disturb and accessibility, the brightness, and larger controls for what the menu bar also shows: Wi-Fi, the sound with its output device, the battery. From the brief: dark appearance, airplane mode, screen recording, keep awake. One button in the bar, the clock, opens the column with these controls at its top (the owner, 2026-12-21: \"Let's have a combined center + clock button\"; 2026-12-23: \"Let's try with just the time at the top, without the control center icon.\").",
  "After Android's quick settings, in our look: a tile toggles its setting in one press; on, it is filled with the accent and its ink is the accent's; off, it sits on the black's lightest fill; its name and a state line under it. A tile with more to it has a chevron at its end, its own button, that opens the setting's menu under it: the same menu as its item in the bar (the owner, 2026-12-21: \"For the Wifi/Bluetooth/etc menus, we'll just use the same dropdowns/popovers that we'll use for the status icons. This way we don't introduce different UI.\"). Turning it off, the choices with a check on what is chosen, its page in Settings. The second lines a status item's menu will have (a lock, \"Connected\") wait for a richer menu row (kit/design/status-items.md, M3). Android opens the detail with a long press; we give it a visible chevron, as a press and hold is not discoverable with a pointer (D63).",
  "The brightness and the volume are bars the column's width, 36 pt tall, drawn as the system overlay turned over (the owner, 2026-12-21: \"The inverted overlays work.\"): the pill in the accent, the icon and the level's line in black; a press or a drag sets the level where the pointer is, the arrows move it by 5%. The output device is a round button beside the volume; it opens its menu.",
  "The keyboard: Tab enters the tiles once, the arrows move among them and their chevrons, Space toggles, Return or Space on a chevron opens its menu, which works as every menu does; Escape returns to the chevron. Each tile is a toggle button for assistive technology, named with its state line (\"Wi-Fi, Home\"), and reports pressed when on.",
  "Two columns of wide tiles, layout A of three (T193). Still open: which tiles by default and in what order; an edit mode as Android's (add, remove and move tiles), proposed for Settings first rather than in the column; whether a tile's long press also opens its menu; the battery's power modes need a power-profiles service the image does not have yet.",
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
  text-tertiary
  whitespace-normal
`;

// The column's black, as beside the cropped desktop: the bar's black in both appearances, its
// content in the dark treatment, 16 pt in from each side.
const Black = tiwi(Column)`
  w-[360px]
  h-[520px]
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

export const ControlCenterDetails = entry("Desktop: Control Center, a menu open", () => <Details />, { ...OPTIONS, size: [1200, 640] });

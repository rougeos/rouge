// The Control Center on the column's black (T203, stage two; quickControls.tsx): the three layouts
// side by side, live, as they sit at the top of the column (360 pt wide, the bar's black, the dark
// treatment); a tile in each of its states in each shape; and a detail open in the column. The
// research and the reasons: kit/design/notifications.md, section 14. Every value is made up.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { bluetooth, moon, wifi } from "@rouge-kit/icons";
import { Column, Row } from "@rouge-kit/components";
import { QuickControls, type QuickControlsLayout, type QuickDetailKind } from "./quickControls.tsx";
import { QuickTile, type QuickTileShape, type QuickTileState } from "./quickTile.tsx";

//
// Constants.
//

const GROUP = "Prototypes/Desktop";

const LAYOUTS: { value: QuickControlsLayout; label: string; note: string }[] = [
  {
    value: "pairs",
    label: "A. Two columns of wide tiles (proposed)",
    note: "Every tile wide, its name and its state line read at a glance (\"Home\", \"2 devices\", \"Until 7:00 AM\"); the chevron opens the detail. Ten tiles take five rows, 312 pt; the most room, and the most to read.",
  },
  {
    value: "round",
    label: "B. Wide tiles over round toggles",
    note: "The four with a state worth reading (Wi-Fi, Bluetooth, the battery, accessibility) wide; the six plain switches round, named under the circle. 264 pt; the round ones say only on or off.",
  },
  {
    value: "sizes",
    label: "C. Tiles of two sizes",
    note: "A grid of four: wide tiles for what has a state line or a detail, squares with the icon alone for the rest (the name is read by assistive technology and in a tooltip). 256 pt, the densest; the squares must be learned by their icon.",
  },
];

const NOTES = [
  "The Control Center (T193, the owner's option 2, and T203): tiles for Bluetooth, night light, Do Not Disturb and accessibility, the brightness, and larger controls for what the menu bar also shows: Wi-Fi, the sound with its output device, the battery. From the brief: dark appearance, airplane mode, screen recording, keep awake. It opens two ways into the same column: the clock opens it on the notifications, the Control Center's item (sliders, before the clock) opens it on these controls.",
  "After Android's quick settings, in our look: a tile toggles its setting in one press; on, it is filled with the accent and its ink is the accent's; off, it sits on the black's lightest fill; its name and a state line under it. A tile with more to it has a chevron at its end, its own button, that opens the detail in place of the tiles, in the column: the setting's switch, the list to choose from, its page in Settings, and the way back. Android opens the detail with a long press; we give it a visible chevron, as a press and hold is not discoverable with a pointer (D63).",
  "The brightness and the volume are bars the column's width, 36 pt tall, filled in the accent from the start, the icon inside the fill; a press or a drag sets the level where the pointer is, the arrows move it by 5%. The output device is a round button beside the volume; it opens its list in the column.",
  "The keyboard: Tab enters the tiles once, the arrows move among them and their chevrons, Space toggles, Return or Space on a chevron opens its detail, which takes the focus on its way back; Escape or the way back returns to the tiles. Each tile is a toggle button for assistive technology, named with its state line (\"Wi-Fi, Home\"), and reports pressed when on.",
  "Still open: which layout (A proposed); which tiles by default and in what order; an edit mode as Android's (add, remove and move tiles), proposed for Settings first rather than in the column; whether a tile's long press also opens its detail; the battery's power modes need a power-profiles service the image does not have yet.",
];

const SHAPES: QuickTileShape[] = ["wide", "round", "square"];

const STATES: { state: QuickTileState; label: string; status: string }[] = [
  { state: "on", label: "On", status: "Home" },
  { state: "off", label: "Off", status: "Off" },
  { state: "busy", label: "Busy", status: "Turning On…" },
  { state: "unavailable", label: "Unavailable", status: "No adapter" },
];

const DETAILS: { detail: QuickDetailKind; caption: string }[] = [
  { detail: "wifi", caption: "Wi-Fi's detail: the switch, the networks (a lock for those with a password), the one in use checked, and Wi-Fi Settings." },
  { detail: "output", caption: "The output device's list, opened from the round button beside the volume." },
  { detail: "accessibility", caption: "Accessibility: the aids most often turned on and off, each on or off in one press." },
];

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

const WideBox = tiwi(Row)`
  w-[160px]
`;

const SquareBox = tiwi(Row)`
  w-[56px]
`;

//
// Component.
//

const noop = () => undefined;

const Layouts: FC = () => {
  const [isDoNotDisturb, setIsDoNotDisturb] = useState(false);
  return (
    <Layout>
      <Panes>
        {LAYOUTS.map(l => (
          <Pane key={l.value}>
            <Caption>{l.label}</Caption>
            <Black appearance="dark" testID={`cc-${l.value}`}>
              <QuickControls layout={l.value} sliderLook="overlay" isDoNotDisturb={isDoNotDisturb} testID={`cc-${l.value}-controls`} onDoNotDisturb={setIsDoNotDisturb} />
            </Black>
            <Caption>{l.note}</Caption>
          </Pane>
        ))}
      </Panes>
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
        {SHAPES.map(shape => {
          const tile = (
            <QuickTile
              label={shape === "round" ? "Bluetooth" : "Wi-Fi"}
              status={s.status}
              icon={shape === "round" ? bluetooth : shape === "square" ? moon : wifi}
              shape={shape}
              state={s.state}
              detailLabel={shape === "wide" ? "Wi-Fi Details" : undefined}
              testID={`cc-state-${s.state}-${shape}`}
              onToggle={noop}
              onDetail={shape === "wide" ? noop : undefined}
            />
          );
          return shape === "wide" ? <WideBox key={shape}>{tile}</WideBox> : shape === "square" ? <SquareBox key={shape}>{tile}</SquareBox> : <view key={shape}>{tile}</view>;
        })}
      </StateRow>
    ))}
  </StateGrid>
);

const Details: FC = () => (
  <Panes>
    {DETAILS.map(d => (
      <Pane key={d.detail}>
        <Black appearance="dark">
          <QuickControls layout="pairs" sliderLook="overlay" isDoNotDisturb={false} initialDetail={d.detail} testID={`cc-detail-${d.detail}`} onDoNotDisturb={noop} />
        </Black>
        <Caption>{d.caption}</Caption>
      </Pane>
    ))}
  </Panes>
);

const OPTIONS = { group: GROUP, padding: 24, background: "sunken" as const };

export const ControlCenterCompare = entry("Desktop: Control Center (compare)", () => <Layouts />, { ...OPTIONS, size: [1600, 760] });

export const ControlCenterStates = entry("Desktop: Control Center, a tile's states (compare)", () => <States />, { ...OPTIONS, size: [520, 400] });

export const ControlCenterDetails = entry("Desktop: Control Center, a detail open (compare)", () => <Details />, { ...OPTIONS, size: [1200, 640] });

// Buttons, icon buttons and groups in every variant, size and state.
import { entry, variants } from "@rouge-kit/canvas";
import { folder, plus, search, settings, trash2, star, ellipsis, panelLeft, share, calendar, copy, chevronDown, x, type FilledIcon } from "@rouge-kit/icons";
import { Button, IconButton, ButtonGroup, ToolbarGroup } from "./Button.tsx";
import { Preview, type ForcedState } from "./preview.tsx";

const states: Record<string, { forceState?: ForcedState[]; disabled?: boolean; open?: boolean }> = {
  Rest: {},
  Pressed: { forceState: ["press"] },
  Open: { open: true },
  Focus: { forceState: ["focus"] },
  Disabled: { disabled: true },
};

export const Buttons = entry("Button", () => (
  <Preview>
    {variants(
      {
        "Light": { variant: "light" as const },
        "Base": { variant: "base" as const },
        "Primary": { variant: "primary" as const },
        "Base, icon": { variant: "base" as const, icon: folder },
        "Base, pill": { variant: "base" as const, pill: true },
        "Primary, pill": { variant: "primary" as const, pill: true },
      },
      states,
      (row, col) => <Button {...row} {...col}>Save</Button>,
      { columnWidth: 96, labelWidth: 96 },
    )}
  </Preview>
), { group: "Components/Button", size: "content" });

export const ButtonSizes = entry("Button sizes", () => (
  <Preview>
    {variants(
      { Small: "small" as const, Regular: "regular" as const, Large: "large" as const },
      { Base: { variant: "base" as const }, Primary: { variant: "primary" as const }, Icon: { variant: "base" as const, icon: plus }, Pill: { variant: "base" as const, pill: true } },
      (size, col) => <Button size={size} {...col}>Continue</Button>,
      { columnWidth: 120 },
    )}
  </Preview>
), { group: "Components/Button", size: "content" });

export const IconButtons = entry("Icon button", () => (
  <Preview>
    {variants(
      {
        Light: { variant: "light" as const },
        Base: { variant: "base" as const },
        "Base, selected": { variant: "base" as const, selected: true },
        Primary: { variant: "primary" as const },
        Danger: { variant: "danger" as const, icon: trash2 },
        Round: { variant: "base" as const, round: true },
      },
      states,
      (row, col) => <IconButton icon={settings} label="Settings" {...row} {...col} />,
      { columnWidth: 72 },
    )}
  </Preview>
), { group: "Components/Icon button", size: "content" });

export const IconButtonSizes = entry("Icon button sizes", () => (
  <Preview>
    {variants(
      { Small: "small" as const, Regular: "regular" as const, Large: "large" as const },
      { Base: {}, Pressed: { forceState: ["press"] as ForcedState[] }, Primary: { variant: "primary" as const }, Round: { round: true } },
      (size, col) => <IconButton icon={plus} label="Add" size={size} {...col} />,
      { columnWidth: 72 },
    )}
  </Preview>
), { group: "Components/Icon button", size: "content" });

// The two icon button styles kept (owner, 2026-12-15): the standard button's fill at rest (the
// default, as pre-Liquid Glass macOS toolbars), and bare. Apps will show which one they need.
export const IconButtonStyles = entry("Icon button: filled and bare", () => (
  <Preview>
    {variants(
      {
        "Filled (default)": { bare: false },
        Bare: { bare: true },
      },
      { Toolbar: {}, Pressed: { forceState: ["press"] as ForcedState[] } },
      (row, col) => (
        <ToolbarGroup label="Toolbar">
          <IconButton icon={panelLeft} label="Sidebar" {...row} {...col} />
          <IconButton icon={search} label="Search" {...row} />
          <IconButton icon={share} label="Share" {...row} />
          <IconButton icon={star} label="Favorite" {...row} checked iconFilled />
          <IconButton icon={ellipsis} label="More" {...row} />
        </ToolbarGroup>
      ),
      { columnWidth: 168, labelWidth: 150 },
    )}
    <view className="flex flex-col gap-1 mt-5 w-[520px]">
      <text className="text-xs text-secondary whitespace-normal">Filled: fill-2 at rest, fill-4 pressed, as the standard button. Bare: no fill at rest, fill-3 pressed. A checked toggle (the star) is fill-4 with primary ink and its filled twin in both.</text>
    </view>
  </Preview>
), { group: "Components/Icon button", size: "content" });

// The three filled twins judged weakest (share, calendar, copy), in place: a toolbar at 14 px
// (regular) and 16 px (large), outline at rest and the twin while checked, filled and bare,
// beside two twins judged good (folder, star) for comparison. Look at it at scale 1 and 2.
const TWINS = { share, calendar, copy, folder, star } as const;
export const IconTwinsInToolbar = entry("Icon twins in a toolbar", () => (
  <Preview>
    {variants(
      {
        "14 px, filled": { size: "regular" as const, bare: false },
        "14 px, bare": { size: "regular" as const, bare: true },
        "16 px, filled": { size: "large" as const, bare: false },
        "16 px, bare": { size: "large" as const, bare: true },
      },
      { Outline: { checked: false }, "Twin (checked)": { checked: true } },
      (row, col) => (
        <ToolbarGroup label="Toolbar">
          {Object.entries(TWINS).map(([n, i]) => (
            <IconButton key={n} icon={i} label={n} {...row} checked={col.checked} iconFilled={col.checked} />
          ))}
        </ToolbarGroup>
      ),
      { columnWidth: 200, labelWidth: 110 },
    )}
  </Preview>
), { group: "Components/Icon button", size: "content" });

// Redraws of the three weak twins, to compare with the shipped ones (A). Ours, drawn on the same
// 24 grid; the shipped twins are unchanged until the owner chooses.
// - share B: the slot the arrow runs into is 6 units wide instead of 5, so the gap each side of
//   the shaft is 2 units (1.17 px at 14 px) instead of 1.5 (0.88 px, a grey smear at scale 1).
// - calendar B: the box starts at 4 instead of 2 (18 tall, 20 wide), so the rings stand 3 units
//   above it (1.75 px at 14 px) instead of 1 (0.58 px, invisible); the header gap stays 2 units.
// - copy B: the sheet behind is filled too, as an L around the front sheet with Lucide's 1.5 knock
//   gap; the 2-unit stroke it replaces is 1.17 px at 14 px, which scale 1 draws grey.
const shareArrow = share.f.slice(0, share.f.indexOf("ZM4 11") + 1);
const REDRAWN: Record<string, { a: FilledIcon; b: FilledIcon }> = {
  share: {
    a: share,
    b: { name: "share-b", o: share.o, f: `${shareArrow}M4 11H9V15A3 3 0 0 0 15 15V11H20A1 1 0 0 1 21 12V20A3 3 0 0 1 18 23H6A3 3 0 0 1 3 20V12A1 1 0 0 1 4 11Z` },
  },
  calendar: {
    a: calendar,
    b: { name: "calendar-b", o: calendar.o, f: "M5 4H19A3 3 0 0 1 22 7V8.5H2V7A3 3 0 0 1 5 4Z M2 10.5H22V19A3 3 0 0 1 19 22H5A3 3 0 0 1 2 19Z M8 1A1 1 0 0 1 9 2V5H7V2A1 1 0 0 1 8 1Z M16 1A1 1 0 0 1 17 2V5H15V2A1 1 0 0 1 16 1Z" },
  },
  copy: {
    a: copy,
    b: { name: "copy-b", o: copy.o, f: "M4 1H14A3 3 0 0 1 17 4V5.5H10A4.5 4.5 0 0 0 5.5 10V17H4A3 3 0 0 1 1 14V4A3 3 0 0 1 4 1Z M10 7H20A3 3 0 0 1 23 10V20A3 3 0 0 1 20 23H10A3 3 0 0 1 7 20V10A3 3 0 0 1 10 7Z" },
  },
};
export const IconTwinsRedrawn = entry("Icon twins: the weak three redrawn (compare)", () => (
  <Preview>
    {variants(
      {
        "14 px, A (shipped)": { size: "regular" as const, which: "a" as const },
        "14 px, B (redrawn)": { size: "regular" as const, which: "b" as const },
        "16 px, A (shipped)": { size: "large" as const, which: "a" as const },
        "16 px, B (redrawn)": { size: "large" as const, which: "b" as const },
      },
      { "Checked (the twin)": { bare: false }, "Checked, bare (the twin)": { bare: true } },
      (row, col) => (
        <ToolbarGroup label="Toolbar">
          {Object.entries(REDRAWN).map(([n, v]) => (
            <IconButton key={n} icon={v[row.which]} label={n} size={row.size} bare={col.bare} checked iconFilled />
          ))}
          <IconButton icon={folder} label="folder" size={row.size} bare={col.bare} checked iconFilled />
          <IconButton icon={star} label="star" size={row.size} bare={col.bare} />
        </ToolbarGroup>
      ),
      { columnWidth: 180, labelWidth: 150 },
    )}
    <view className="flex flex-col gap-1 mt-5 w-[560px]">
      <text className="text-xs text-secondary whitespace-normal">B, ours: share with a wider slot (2-unit gaps each side of the arrow), calendar with the box lowered so the rings stand clear above it, copy with the back sheet filled as an L clear of the front one. Folder (a twin judged good) for comparison, and an unchecked star for the outline beside them. A checked button looks the same filled or bare; the bare column shows it so. Look at scale 1 as well as 2.</text>
    </view>
  </Preview>
), { group: "Components/Icon button", size: "content" });

export const Groups = entry("Button group and toolbar group", () => (
  <Preview>
    <view className="flex flex-col gap-6">
      <ButtonGroup>
        <Button variant="light" isCancel>Cancel</Button>
        <Button>Duplicate</Button>
        <Button isDefault>Save</Button>
      </ButtonGroup>
      {/* A destructive action is never the default: Return keeps the safe choice. */}
      <ButtonGroup>
        <Button size="large">Delete</Button>
        <Button size="large" isDefault isCancel>Cancel</Button>
      </ButtonGroup>
      <ToolbarGroup label="Formatting">
        <IconButton icon={plus} label="New" />
        <IconButton icon={folder} label="Open" />
        <IconButton icon={trash2} label="Delete" variant="danger" />
        <IconButton icon={x} label="Close" />
        <Button variant="light" icon={chevronDown}>View</Button>
      </ToolbarGroup>
    </view>
  </Preview>
), { group: "Components/Button", size: "content" });

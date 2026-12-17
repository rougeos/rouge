// Buttons, icon buttons and groups in every variant, size and state.
import { entry, variants } from "@rouge-kit/canvas";
import { folder, plus, search, settings, trash2, star, ellipsis, panelLeft, share, calendar, copy, chevronDown, x } from "@rouge-kit/icons";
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

// Three filled twins redrawn for small sizes (share, calendar, copy), in place: a toolbar at 14 px
// (regular) and 16 px (large), outline at rest and the twin while checked, filled and bare,
// beside two other twins (folder, star) for comparison. Look at it at scale 1 and 2.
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

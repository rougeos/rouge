// Buttons, icon buttons and groups in every variant, size and state.
import { entry, variants } from "@rouge-kit/canvas";
import { folder, plus, search, settings, trash2, star, ellipsis, panelLeft, share, chevronDown, x } from "@rouge-kit/icons";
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
), { group: "Components/Button", size: [680, 300] });

export const ButtonSizes = entry("Button sizes", () => (
  <Preview>
    {variants(
      { Compact: "compact" as const, Regular: "regular" as const, Large: "large" as const, "Extra large": "extraLarge" as const },
      { Base: { variant: "base" as const }, Primary: { variant: "primary" as const }, Icon: { variant: "base" as const, icon: plus }, Pill: { variant: "base" as const, pill: true } },
      (size, col) => <Button size={size} {...col}>Continue</Button>,
      { columnWidth: 120 },
    )}
  </Preview>
), { group: "Components/Button", size: [640, 240] });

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
), { group: "Components/Icon button", size: [560, 300] });

export const IconButtonSizes = entry("Icon button sizes", () => (
  <Preview>
    {variants(
      { Tiny: "tiny" as const, Small: "small" as const, Regular: "regular" as const, Large: "large" as const, "Extra large": "extraLarge" as const },
      { Base: {}, Pressed: { forceState: ["press"] as ForcedState[] }, Primary: { variant: "primary" as const }, Round: { round: true } },
      (size, col) => <IconButton icon={plus} label="Add" size={size} {...col} />,
      { columnWidth: 72 },
    )}
  </Preview>
), { group: "Components/Icon button", size: [480, 260] });

// The owner's choice: with no hover, a borderless icon button gives no sign of being a control
// until it is pressed. Three resting treatments, each exactly specified.
export const IconButtonResting = entry("Icon button at rest: choose", () => (
  <Preview>
    {variants(
      {
        "A. Nothing (decided)": { rest: "none" as const },
        "B. Faint fill": { rest: "fill" as const },
        "C. Primary ink": { rest: "ink" as const },
      },
      { Toolbar: {}, Pressed: { forceState: ["press"] as ForcedState[] } },
      (row, col) => (
        <ToolbarGroup label="Toolbar">
          <IconButton icon={panelLeft} label="Sidebar" {...row} {...col} />
          <IconButton icon={search} label="Search" {...row} />
          <IconButton icon={share} label="Share" {...row} />
          <IconButton icon={star} label="Favourite" {...row} selected filled />
          <IconButton icon={ellipsis} label="More" {...row} />
        </ToolbarGroup>
      ),
      { columnWidth: 168, labelWidth: 150 },
    )}
    <view className="flex flex-col gap-1 mt-5 w-[520px]">
      <text className="text-xs text-secondary whitespace-normal">A. Nothing at rest: secondary ink (text-secondary), no fill; fill-3 and primary ink while pressed. As decided.</text>
      <text className="text-xs text-secondary whitespace-normal">B. A faint resting fill, as classic toolbars gave their buttons a shape: fill-1 (black 3%, white 5%) at rest, fill-3 pressed.</text>
      <text className="text-xs text-secondary whitespace-normal">C. Primary ink at rest instead of secondary, no fill; fill-3 pressed. The star is a selected toggle in all three (fill-2, primary ink, its filled twin).</text>
    </view>
  </Preview>
), { group: "Components/Icon button", size: [640, 320] });

export const Groups = entry("Button group and toolbar group", () => (
  <Preview>
    <view className="flex flex-col gap-6">
      <ButtonGroup>
        <Button variant="light">Cancel</Button>
        <Button>Duplicate</Button>
        <Button variant="primary" isDefault>Save</Button>
      </ButtonGroup>
      <ButtonGroup>
        <Button size="extraLarge" variant="light">Cancel</Button>
        <Button size="extraLarge" variant="primary" isDefault>Delete</Button>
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
), { group: "Components/Button", size: [480, 220] });

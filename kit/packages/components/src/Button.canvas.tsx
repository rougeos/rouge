// Buttons, icon buttons and groups in every variant, size and state.
import type { FC } from "react";
import { entry, variants } from "@rouge-kit/canvas";
import { folder, plus, search, settings, trash2, star, ellipsis, panelLeft, share, chevronDown, chevronLeft, chevronRight, x, italic, underline, strikethrough, link, list, textAlignStart, textAlignCenter, textAlignEnd } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Button, type ButtonProps } from "./button.tsx";
import { ButtonGroup } from "./buttonGroup.tsx";
import { IconButton, type IconButtonProps } from "./iconButton.tsx";
import { JoinedButtons } from "./joinedButtons.tsx";
import { ToolbarGroup } from "./toolbarGroup.tsx";
import { WindowFrame } from "./windowFrame.tsx";
import { Toolbar, ToolbarSpace, ToolbarTitle } from "./toolbar.tsx";
import type { ControlSize } from "./scale.ts";
import { Preview, type ForcedState } from "./preview.tsx";
import { Row } from "./row.tsx";
import { Column } from "./column.tsx";
import { Text } from "./text.tsx";


//
// Types.
//

/** A member by index: from the end when negative, "mid" the middle one (n / 2, rounded down). */
type JAt = number | "mid";
type JState = { press?: JAt; focus?: JAt; disabled?: JAt; on?: JAt[] };

//
// Constants.
//

const states: Record<string, { forceState?: ForcedState[]; isDisabled?: boolean; isOpen?: boolean }> = {
  Rest: {},
  Pressed: { forceState: ["press"] },
  Open: { isOpen: true },
  Focus: { forceState: ["focus"] },
  Disabled: { isDisabled: true },
};

const BUTTONS: Record<string, Partial<ButtonProps>> = {
  "Light": { variant: "light" },
  "Base": { variant: "base" },
  "Primary": { variant: "primary" },
  "Base, icon": { variant: "base", icon: folder },
  "Base, pill": { variant: "base", isPill: true },
  "Primary, pill": { variant: "primary", isPill: true },
};

const BUTTON_KINDS: Record<string, Partial<ButtonProps>> = {
  Base: { variant: "base" },
  Primary: { variant: "primary" },
  Icon: { variant: "base", icon: plus },
  Pill: { variant: "base", isPill: true },
};

const ICON_BUTTONS: Record<string, Partial<IconButtonProps>> = {
  Light: { variant: "light" },
  Base: { variant: "base" },
  "Base, selected": { variant: "base", isChecked: true },
  Primary: { variant: "primary" },
  Danger: { variant: "danger", icon: trash2 },
  Round: { variant: "base", isRound: true },
};

const ICON_BUTTON_KINDS: Record<string, Partial<IconButtonProps>> = {
  Base: {},
  Pressed: { forceState: ["press"] },
  Primary: { variant: "primary" },
  Round: { isRound: true },
};

// Two rows of states, so that each size fits the canvas's width: the separators beside a
// pressed or on member (T157), then focus and disabled.
const jpressed: Record<string, JState> = {
  Rest: {},
  "First pressed": { press: 0 },
  "Middle pressed": { press: "mid" },
  "Last pressed": { press: -1 },
  "Middle open": { on: ["mid"] },
  "Two on": { on: [0, 1] },
};
const jother: Record<string, JState> = {
  // The second member pressed: in Five it is Italic, which is on.
  "Second pressed": { press: 1 },
  "Middle focused": { focus: 1 },
  "One disabled": { disabled: 1 },
};
const jstates: Record<string, JState> = { ...jpressed, ...jother };
const idx = (k: JAt, n: number) => (k === "mid" ? Math.floor(n / 2) : k < 0 ? n + k : k);
const at = (i: number, n: number, k?: JAt) => k != null && idx(k, n) === i;
const isOnAt = (i: number, n: number, s: JState) => !!s.on?.some((k) => idx(k, n) === i);
const force = (i: number, n: number, s: JState) => [
  ...(at(i, n, s.press) ? ["press" as const] : []),
  ...(at(i, n, s.focus) ? ["focus" as const] : []),
  // One on is shown open (its popup); two on, as toggles where the members are (icons).
  ...(isOnAt(i, n, s) && (s.on!.length === 1 || n === 3) ? ["open" as const] : []),
];
const checkedAt = (i: number, n: number, s: JState) => isOnAt(i, n, s) && s.on!.length > 1 && n !== 3;

//
// Props.
//

interface JoinedSetProps {
  readonly kind: "two" | "three" | "five";
  readonly size: ControlSize;
  readonly s: JState;
  readonly id?: string;
}

//
// Style.
//

const StylesNote = tiwi.view`
  flex
  flex-col
  gap-1
  mt-5
  w-[520px]
`;

const StylesText = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

const Groups6 = tiwi.view`
  flex
  flex-col
  gap-6
`;

const SizeBlock = tiwi.view`
  flex
  flex-col
  gap-2
`;

const SizeName = tiwi.text`
  text-xs
  text-secondary
`;

const SetRows = tiwi.view`
  ${{
    spaced: "mt-3",
  }}
`;

const JNote = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
  w-[1100px]
`;

const BorderlessStage = tiwi.view`
  flex
  flex-col
  gap-8
  p-6
`;

const BorderlessHead = tiwi.view`
  w-[440px]
  shrink-0
`;

const BorderlessRow = tiwi(Row)`
  items-center
  gap-6
`;

const Names = tiwi(Column)`
  gap-0
`;

//
// Component.
//

const JoinedSet: FC<JoinedSetProps> = props => {
  const { kind, size, s, id } = props;
  if (kind === "two") {
    return (
      <JoinedButtons label="Navigation" size={size} testID={id}>
        {[chevronLeft, chevronRight].map((icon, i) => (
          <IconButton key={i} icon={icon} label={i === 0 ? "Back" : "Forward"} isChecked={checkedAt(i, 2, s)} forceState={force(i, 2, s)} isDisabled={at(i, 2, s.disabled)} testID={id && `${id}-${i}`} />
        ))}
      </JoinedButtons>
    );
  }
  if (kind === "three") {
    return (
      <JoinedButtons label="Zoom" size={size} testID={id}>
        {["Zoom Out", "Actual Size", "Zoom In"].map((t, i) => (
          <Button key={t} forceState={force(i, 3, s)} isDisabled={at(i, 3, s.disabled)} testID={id && `${id}-${i}`}>{t}</Button>
        ))}
      </JoinedButtons>
    );
  }
  const icons = [list, italic, underline, strikethrough, link];
  const labels = ["List", "Italic", "Underline", "Strikethrough", "Link"];
  return (
    <JoinedButtons label="Format" size={size} testID={id}>
      {icons.map((icon, i) => (
        <IconButton key={i} icon={icon} label={labels[i]!} isChecked={i === 1 || checkedAt(i, 5, s)} forceState={force(i, 5, s)} isDisabled={at(i, 5, s.disabled)} testID={id && `${id}-${i}`} />
      ))}
    </JoinedButtons>
  );
};


//
// Entries.
//

export const Buttons = entry("Button", () => (
  <Preview>
    {variants(
      BUTTONS,
      states,
      (row, col) => <Button variant={row.variant} icon={row.icon} isPill={row.isPill} forceState={col.forceState} isDisabled={col.isDisabled} isOpen={col.isOpen}>Save</Button>,
      { columnWidth: 96, labelWidth: 96 },
    )}
  </Preview>
), { group: "Components/Button", size: "content" });

export const ButtonSizes = entry("Button sizes", () => (
  <Preview>
    {variants(
      { Small: "small" as const, Regular: "regular" as const, Large: "large" as const },
      BUTTON_KINDS,
      (size, col) => <Button size={size} variant={col.variant} icon={col.icon} isPill={col.isPill}>Continue</Button>,
      { columnWidth: 120 },
    )}
  </Preview>
), { group: "Components/Button", size: "content" });

export const IconButtons = entry("Icon button", () => (
  <Preview>
    {variants(
      ICON_BUTTONS,
      states,
      (row, col) => <IconButton icon={row.icon ?? settings} label="Settings" variant={row.variant} isChecked={row.isChecked} isRound={row.isRound} forceState={col.forceState} isDisabled={col.isDisabled} isOpen={col.isOpen} />,
      { columnWidth: 72 },
    )}
  </Preview>
), { group: "Components/Icon button", size: "content" });

export const IconButtonSizes = entry("Icon button sizes", () => (
  <Preview>
    {variants(
      { Small: "small" as const, Regular: "regular" as const, Large: "large" as const },
      ICON_BUTTON_KINDS,
      (size, col) => <IconButton icon={plus} label="Add" size={size} forceState={col.forceState} variant={col.variant} isRound={col.isRound} />,
      { columnWidth: 72 },
    )}
  </Preview>
), { group: "Components/Icon button", size: "content" });

// The two icon button styles kept (owner, 2026-12-15): the standard button's fill at rest (the
// default, as pre-Liquid Glass macOS toolbars), and bare. Apps will show which one they need.
export const IconButtonStyles = entry("Icon button: filled and bare", () => (
  <Preview>
    {variants(
      { "Filled (default)": { isBare: false }, Bare: { isBare: true } },
      { Toolbar: {} as { forceState?: ForcedState[] }, Pressed: { forceState: ["press"] as ForcedState[] } },
      (row, col) => (
        <ToolbarGroup label="Toolbar">
          <IconButton icon={panelLeft} label="Sidebar" isBare={row.isBare} forceState={col.forceState} />
          <IconButton icon={search} label="Search" isBare={row.isBare} />
          <IconButton icon={share} label="Share" isBare={row.isBare} />
          <IconButton icon={star} label="Favorite" isBare={row.isBare} isChecked isIconFilled />
          <IconButton icon={ellipsis} label="More" isBare={row.isBare} />
        </ToolbarGroup>
      ),
      { columnWidth: 168, labelWidth: 150 },
    )}
    <StylesNote>
      <StylesText>Filled: fill-2 at rest, fill-4 pressed, as the standard button. Bare: no fill at rest, fill-3 pressed. A checked toggle (the star) is fill-4 with primary ink and its filled twin in both.</StylesText>
    </StylesNote>
  </Preview>
), { group: "Components/Icon button", size: "content" });

export const Groups = entry("Button group and toolbar group", () => (
  <Preview>
    <Groups6>
      <ButtonGroup>
        <Button variant="light" isCancel>Cancel</Button>
        <Button>Duplicate</Button>
        <Button isDefault>Save</Button>
      </ButtonGroup>
      {/* Cancel is never the default (dialog.tsx); the red button is a warning's. */}
      <ButtonGroup>
        <Button size="large" isCancel>Cancel</Button>
        <Button size="large" variant="danger">Delete</Button>
      </ButtonGroup>
      <ToolbarGroup label="Formatting">
        <IconButton icon={plus} label="New" />
        <IconButton icon={folder} label="Open" />
        <IconButton icon={trash2} label="Delete" variant="danger" />
        <IconButton icon={x} label="Close" />
        <Button variant="light" icon={chevronDown}>View</Button>
      </ToolbarGroup>
    </Groups6>
  </Preview>
), { group: "Components/Button", size: "content" });

// Buttons joined in one shape with short separators (T126): a group of two, three and five, at
// the small and regular control sizes, at rest, with a member pressed, on (its popup open, or
// two neighbours on), focused from the keyboard and disabled, and a toggle checked; then in a
// window's toolbar at its size (large) and regular. A separator beside a pressed or on member is
// not drawn (T157).
export const Joined = entry("Joined buttons", () => (
  <Preview>
    <Groups6>
      {(["small", "regular"] as const).map((size) => (
        <SizeBlock key={size}>
          <SizeName>{size === "small" ? "Small (20)" : "Regular (24)"}</SizeName>
          {[jpressed, jother].map((states, k) => (
            <SetRows key={k} $spaced={k !== 0}>
              {variants(
                { "Two (icons)": "two" as const, "Three (text)": "three" as const, "Five (icons, Italic on)": "five" as const },
                states,
                (kind, s) => <JoinedSet kind={kind} size={size} s={s} id={`j-${size}-${kind}-${Object.keys(jstates).find((k) => jstates[k] === s)!.toLowerCase().replace(/ /g, "-")}`} />,
                { columnWidth: 280, labelWidth: 150 },
              )}
            </SetRows>
          ))}
        </SizeBlock>
      ))}
      {([undefined, "regular"] as const).map((size) => (
        <WindowFrame key={size ?? "large"} title="Documents" width={760} height={70} layout="unified" toolbarSize={size} testID={`j-window-${size ?? "large"}`}
          toolbar={
            <Toolbar label="Documents">
              <JoinedButtons label="Navigation" testID={`j-tb-${size ?? "large"}`}>
                <IconButton icon={chevronLeft} label="Back" />
                <IconButton icon={chevronRight} label="Forward" isDisabled />
              </JoinedButtons>
              <ToolbarTitle title="Documents" subtitle={size ? "Regular toolbar" : "Large toolbar (default)"} />
              <ToolbarSpace />
              <JoinedButtons label="Align">
                <IconButton icon={textAlignStart} label="Align Left" isChecked />
                <IconButton icon={textAlignCenter} label="Center" />
                <IconButton icon={textAlignEnd} label="Align Right" />
              </JoinedButtons>
              <ToolbarGroup label="Actions"><IconButton icon={share} label="Share" /></ToolbarGroup>
            </Toolbar>
          }
        />
      ))}
      <JNote>For the owner to look at; an option, used where it fits (nothing existing changed). One shape, the standard button's (fill-2, the control's height and corner); each member its own button and Tab stop, its press filling its own part (the first and last take the shape's corners), the keyboard's ring inside its part. A 1 pt line-2 separator, half the control's height, between members only; its column draws the separator when both neighbours are at rest, nothing when exactly one is active (pressed, on or open), and the active fill when both are, so nothing moves and no gap shows; a pressed member's fill covers the column beside it (T157; Five: Middle pressed, Italic on beside Underline pressed; Second pressed, Italic pressed while on). A disabled member fades its ink, the shape stays whole. A member may be a toggle (Italic, Align Left): one rung up while on. Not a segmented control: nothing is selected.</JNote>
    </Groups6>
  </Preview>
), { group: "Components/Button", size: "content" });

// The borderless button's two styles, both kept (owner, 2026-12-15; D62) until apps show which is
// needed: the standard fill at rest (the default), and bare; in a toolbar and in a dialog's
// button row.
export const LightRest = entry("Borderless button: filled and bare", () => (
  <Preview><BorderlessStage>
    {([
      ["Filled (default)", "secondary ink on fill-2; fill-4 and primary ink while pressed", false],
      ["Bare", "secondary ink, no fill; fill-3 and primary ink while pressed", true],
    ] as const).map(([name, spec, bare]) => (
      <BorderlessRow key={name}>
        <BorderlessHead><Names><Text $weight="medium">{name}</Text><Text $tone="secondary">{spec}</Text></Names></BorderlessHead>
        <ToolbarGroup label={`Toolbar, ${name}`}>
          <Button variant="light" isBare={bare} icon={share}>Share</Button>
          <Button variant="light" isBare={bare} icon={plus}>New Folder</Button>
          <IconButton isBare={bare} icon={settings} label="Settings" />
        </ToolbarGroup>
        <ButtonGroup>
          <Button variant="light" isBare={bare} isCancel>Cancel</Button>
          <Button isDefault>Save</Button>
        </ButtonGroup>
        <Button variant="light" isBare={bare} forceState={["press"]}>Pressed</Button>
      </BorderlessRow>
    ))}
  </BorderlessStage></Preview>
), { group: "Components/Button", size: "content" });


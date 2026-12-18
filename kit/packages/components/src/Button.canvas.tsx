// Buttons, icon buttons and groups in every variant, size and state.
import { entry, variants } from "@rouge-kit/canvas";
import { folder, plus, search, settings, trash2, star, ellipsis, panelLeft, share, chevronDown, chevronLeft, chevronRight, x, italic, underline, strikethrough, link, list, textAlignStart, textAlignCenter, textAlignEnd } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Button } from "./button.tsx";
import { ButtonGroup } from "./buttonGroup.tsx";
import { IconButton } from "./iconButton.tsx";
import { JoinedButtons } from "./joinedButtons.tsx";
import { ToolbarGroup } from "./toolbarGroup.tsx";
import { WindowFrame } from "./windowFrame.tsx";
import { Toolbar, ToolbarSpace, ToolbarTitle } from "./toolbar.tsx";
import type { ControlSize } from "./scale.ts";
import { Preview, type ForcedState } from "./preview.tsx";
import { Row } from "./row.tsx";
import { Column } from "./column.tsx";
import { Text } from "./text.tsx";

const states: Record<string, { forceState?: ForcedState[]; isDisabled?: boolean; isOpen?: boolean }> = {
  Rest: {},
  Pressed: { forceState: ["press"] },
  Open: { isOpen: true },
  Focus: { forceState: ["focus"] },
  Disabled: { isDisabled: true },
};

export const Buttons = entry("Button", () => (
  <Preview>
    {variants(
      {
        "Light": { variant: "light" as const },
        "Base": { variant: "base" as const },
        "Primary": { variant: "primary" as const },
        "Base, icon": { variant: "base" as const, icon: folder },
        "Base, pill": { variant: "base" as const, isPill: true },
        "Primary, pill": { variant: "primary" as const, isPill: true },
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
      { Base: { variant: "base" as const }, Primary: { variant: "primary" as const }, Icon: { variant: "base" as const, icon: plus }, Pill: { variant: "base" as const, isPill: true } },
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
        "Base, selected": { variant: "base" as const, isChecked: true },
        Primary: { variant: "primary" as const },
        Danger: { variant: "danger" as const, icon: trash2 },
        Round: { variant: "base" as const, isRound: true },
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
      { Base: {}, Pressed: { forceState: ["press"] as ForcedState[] }, Primary: { variant: "primary" as const }, Round: { isRound: true } },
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
        "Filled (default)": { isBare: false },
        Bare: { isBare: true },
      },
      { Toolbar: {}, Pressed: { forceState: ["press"] as ForcedState[] } },
      (row, col) => (
        <ToolbarGroup label="Toolbar">
          <IconButton icon={panelLeft} label="Sidebar" {...row} {...col} />
          <IconButton icon={search} label="Search" {...row} />
          <IconButton icon={share} label="Share" {...row} />
          <IconButton icon={star} label="Favorite" {...row} isChecked isIconFilled />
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

// Buttons joined in one shape with short separators (T126): a group of two, three and five, at
// the small and regular control sizes, at rest, with a member pressed, on (its popup open, or
// two neighbours on), focused from the keyboard and disabled, and a toggle checked; then in a
// window's toolbar at its size (large) and regular. A separator beside a pressed or on member is
// not drawn (T157).
const JNote = tiwi.text`text-xs text-tertiary whitespace-normal`;
/** A member by index: from the end when negative, "mid" the middle one (n / 2, rounded down). */
type JAt = number | "mid";
type JState = { press?: JAt; focus?: JAt; disabled?: JAt; on?: JAt[] };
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

function JoinedSet({ kind, size, s, id }: { kind: "two" | "three" | "five"; size: ControlSize; s: JState; id?: string }) {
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
}

export const Joined = entry("Joined buttons", () => (
  <Preview>
    <view className="flex flex-col gap-6">
      {(["small", "regular"] as const).map((size) => (
        <view key={size} className="flex flex-col gap-2">
          <text className="text-xs text-secondary">{size === "small" ? "Small (20)" : "Regular (24)"}</text>
          {[jpressed, jother].map((states, k) => (
            <view key={k} className={k ? "mt-3" : undefined}>
              {variants(
                { "Two (icons)": "two" as const, "Three (text)": "three" as const, "Five (icons, Italic on)": "five" as const },
                states,
                (kind, s) => <JoinedSet kind={kind} size={size} s={s} id={`j-${size}-${kind}-${Object.keys(jstates).find((k) => jstates[k] === s)!.toLowerCase().replace(/ /g, "-")}`} />,
                { columnWidth: 280, labelWidth: 150 },
              )}
            </view>
          ))}
        </view>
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
      <JNote className="w-[1100px]">For the owner to look at; an option, used where it fits (nothing existing changed). One shape, the standard button's (fill-2, the control's height and corner); each member its own button and Tab stop, its press filling its own part (the first and last take the shape's corners), the keyboard's ring inside its part. A 1 pt line-2 separator, half the control's height, between members only; its column draws the separator when both neighbours are at rest, nothing when exactly one is active (pressed, on or open), and the active fill when both are, so nothing moves and no gap shows; a pressed member's fill covers the column beside it (T157; Five: Middle pressed, Italic on beside Underline pressed; Second pressed, Italic pressed while on). A disabled member fades its ink, the shape stays whole. A member may be a toggle (Italic, Align Left): one rung up while on. Not a segmented control: nothing is selected.</JNote>
    </view>
  </Preview>
), { group: "Components/Button", size: "content" });

const BorderlessStage = tiwi.view`flex flex-col gap-8 p-6`;
const BorderlessHead = tiwi.view`w-[440px] shrink-0`;

// The borderless button's two styles, both kept (owner, 2026-12-15; D62) until apps show which is
// needed: the standard fill at rest (the default), and bare; in a toolbar and in a dialog's
// button row.
export const LightRest = entry("Borderless button: filled and bare", () => (
  <Preview><BorderlessStage>
    {([
      ["Filled (default)", "secondary ink on fill-2; fill-4 and primary ink while pressed", false],
      ["Bare", "secondary ink, no fill; fill-3 and primary ink while pressed", true],
    ] as const).map(([name, spec, bare]) => (
      <Row key={name} className="items-center gap-6">
        <BorderlessHead><Column className="gap-0"><Text $weight="medium">{name}</Text><Text $tone="secondary">{spec}</Text></Column></BorderlessHead>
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
      </Row>
    ))}
  </BorderlessStage></Preview>
), { group: "Components/Button", size: "content" });


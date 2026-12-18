// The button family: the shared pressable behaviour, Button, IconButton, ButtonGroup,
// ToolbarGroup and JoinedButtons (components.md, sections 1 to 3; tokens.md, "Spacing").
//
// The owner's decisions shape the states (kit/design/README.md): no change on hover; a press
// changes the fill, and the ink where stated, never the size or position, instantly; keyboard
// focus shows a 2 px ring that follows the control's corners; open looks pressed; disabled fades
// to 40% and stays legible. The press fills keep the reference's pressed rung (one rung above
// its hover, which we do not show).
import { Children, createContext, Fragment, isValidElement, useContext, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import type { TrackEvent } from "@rouge-kit/react";
import type { Icon as IconData, FilledIcon } from "@rouge-kit/icons";
import { Icon, IconContext } from "./icon.tsx";
import { useForced, useInPreview, type ForcedState } from "./preview.tsx";
import { useMetrics, useControlSize, controlStyle, labelStyle, type ControlSize } from "./scale.ts";
import { useInToolbar } from "./toolbar-context.ts";

/** What every pressable control takes. */
export interface PressableProps {
  /** Runs on release inside and on Space while focused (Return is the default button's, Escape the cancel button's). */
  onPress?: () => void;
  /** Takes no input, is skipped by Tab, and fades. */
  disabled?: boolean;
  /** The window's default action: Return runs it whatever has focus (a field with a submit
   *  handler excepted). A default button takes the primary look unless given a variant. Never
   *  the default: a destructive action. */
  isDefault?: boolean;
  /** The window's cancel action: Escape runs it, unless a popup or the focused field uses Escape. */
  isCancel?: boolean;
  /** A popup this control opens is open: it looks pressed and reports expanded. */
  open?: boolean;
  /** The kind of popup this control opens. */
  popup?: "menu" | "listbox" | "dialog";
  /** The pointer pressed on the control, followed until it is released (a menu's trigger opens
   *  its menu on the press and follows the held pointer into it: menus.tsx). */
  onTrack?: (e: TrackEvent) => void;
  /** A command's shortcut, shown in its tooltip (tranche 2) and reported to assistive technology. */
  shortcut?: string;
  /** Previews only: paint as pressed, keyboard focused or open (see preview.tsx). */
  forceState?: ForcedState[];
  testID?: string;
}

/** The host props of a pressable element: role, name, states, activation, focus. */
export function pressable(p: PressableProps & { label?: string; pressed?: boolean; role?: "button" | "switch" | "checkbox" | "radio" | "tab" }, forced: ReturnType<typeof useForced>) {
  const open = !!p.open || forced.open;
  return {
    role: p.role ?? "button",
    "aria-label": p.label,
    "aria-pressed": p.pressed,
    "aria-expanded": p.popup || open ? open : undefined,
    "aria-haspopup": p.popup,
    disabled: p.disabled,
    focusable: !p.disabled,
    defaultAction: p.isDefault,
    cancelAction: p.isCancel,
    onPress: p.disabled ? undefined : p.onPress,
    onTrack: p.disabled ? undefined : p.onTrack,
    forceState: forced.forceState,
    testID: p.testID,
  } as const;
}

// ---------------------------------------------------------------- the surface (T185)

/** How a button stands on a translucent material (T185, a trial shown in "Buttons on a material:
 *  solid and raised (try)"): `today`, the translucent fills; `solid`, an opaque fill, white in
 *  light (the segmented control's selected segment, surface-1) and in dark the selected
 *  segment's fill made opaque (#6a6a6a: fill-4 over the track's fill-2 over the window tone), pressed, open and on one rung darker (light) or lighter (dark), opaque
 *  too, and the icon or label in the primary ink (as IconButtonInkContext's `primary`); `raised`, the same with the selected segment's shadow and edge (shadow-xs). It applies to
 *  the base and light buttons, icon buttons filled or bare, and joined buttons; the accent,
 *  primary and danger variants keep their look. Only that entry sets it. */
export type ButtonSurface = "today" | "solid" | "raised";
export const ButtonSurfaceContext = createContext<ButtonSurface>("today");

// ---------------------------------------------------------------- Button

export type ButtonVariant = "light" | "base" | "primary";
const ButtonFrame = tiwi.view`
  flex flex-row items-center justify-center min-w-0 corner-continuous
  focus-visible:ring-2 ring-focus-ring disabled:opacity-disabled
  ${{
    variant: {
      light: "text-secondary active:text-primary open:text-primary",
      base: "text-primary bg-fill-2 active:bg-fill-4 open:bg-fill-4",
      primary: "text-on-inverse bg-inverse active:bg-inverse/70 open:bg-inverse/70",
    },
    // The light (borderless) button at rest (owner, 2026-12-15): the standard button's fill, as
    // pre-Liquid Glass macOS gave toolbar buttons a shape; \`bare\` keeps the fill-less style.
    fill: { yes: "bg-fill-2 active:bg-fill-4 open:bg-fill-4", bare: "active:bg-fill-3 open:bg-fill-3", none: "" },
    // On a material (ButtonSurfaceContext): opaque fills, declared last so that they win, and the
    // label in the primary ink (the secondary is under 3 to 1 on the dark fill).
    solid: {
      rest: "text-primary bg-white active:bg-[#e6e6e6] open:bg-[#e6e6e6] dark:bg-[#6a6a6a] dark:active:bg-[#7b7b7b] dark:open:bg-[#7b7b7b]",
      on: "bg-[#e6e6e6] active:bg-[#d9d9d9] open:bg-[#d9d9d9] dark:bg-[#7b7b7b] dark:active:bg-[#8c8c8c] dark:open:bg-[#8c8c8c]",
      none: "",
    },
    raised: "shadow-xs",
    $defaultVariants: { variant: "base", fill: "none", solid: "none" },
  }}
`;

export interface ButtonProps extends PressableProps {
  children: ReactNode;
  variant?: ButtonVariant;
  size?: ControlSize;
  /** A pill instead of the rounded rectangle. */
  pill?: boolean;
  /** A leading icon (14 px). */
  icon?: IconData;
  /** Draw the icon's filled twin. */
  iconFilled?: boolean;
  /** The accessible name when the label is not plain text. */
  label?: string;
  /** The light variant without its resting fill (the second style, kept until apps show which
   *  one they need). */
  bare?: boolean;
}

export function Button({ children, variant, size, pill, icon, iconFilled, label, bare, ...p }: ButtonProps) {
  const forced = useForced(p.forceState);
  const joined = useContext(JoinedContext);
  const surface = useContext(ButtonSurfaceContext);
  const m = useMetrics(useControlSize(size ?? joined?.size));
  if (joined) {
    return (
      <Member $ink="text" $dim={joined.dim} style={{ ...controlStyle(m), ...corners(joined.at, m.radius) }} {...pressable({ ...p, label: label ?? (typeof children === "string" ? children : undefined) }, forced)}>
        <PressEdges at={joined.at} />
        {icon ? (
          <IconContext.Provider value={{ size: m.icon, stroke: 1.75 }}>
            {iconFilled ? <Icon icon={icon as FilledIcon} isFilled /> : <Icon icon={icon} />}
          </IconContext.Provider>
        ) : null}
        <text className="truncate" style={labelStyle(m)}>{children}</text>
      </Member>
    );
  }
  return (
    <ButtonFrame
      $variant={variant ?? (p.isDefault ? "primary" : undefined)}
      $fill={variant === "light" ? (bare ? "bare" : "yes") : "none"}
      $solid={surface !== "today" && (variant ?? (p.isDefault ? "primary" : "base")) !== "primary" ? "rest" : "none"}
      $raised={surface === "raised" && (variant ?? (p.isDefault ? "primary" : "base")) !== "primary"}
      style={controlStyle(m, { pill })} {...pressable({ ...p, label: label ?? (typeof children === "string" ? children : undefined) }, forced)}>
      {icon ? (
        <IconContext.Provider value={{ size: m.icon, stroke: 1.75 }}>
          {iconFilled ? <Icon icon={icon as FilledIcon} isFilled /> : <Icon icon={icon} />}
        </IconContext.Provider>
      ) : null}
      <text className="truncate" style={labelStyle(m)}>{children}</text>
    </ButtonFrame>
  );
}

// ---------------------------------------------------------------- IconButton

export type IconButtonVariant = "light" | "base" | "primary" | "danger";

/** The resting ink of an icon button's icon, base variant and joined members (T180, a proposal
 *  shown in "Icon buttons: the icon's ink (compare)"): `secondary`, today's, darkening to primary
 *  while pressed, open or on; `primary`, the text button's ink at every state, the fill alone
 *  marking pressed, open and on. Only that entry sets it. */
export type IconButtonInk = "secondary" | "primary";
export const IconButtonInkContext = createContext<IconButtonInk>("secondary");
const IconButtonFrame = tiwi.view`
  flex flex-row items-center justify-center shrink-0 corner-continuous
  focus-visible:ring-2 ring-focus-ring disabled:opacity-disabled open:text-primary
  ${{
    variant: {
      light: "text-tertiary active:text-secondary",
      base: "text-secondary active:text-primary",
      // The base variant in the primary ink (IconButtonInkContext).
      strong: "text-primary",
      primary: "text-on-accent bg-accent active:bg-accent-active open:bg-accent-active open:text-on-accent",
      danger: "text-danger active:bg-danger/15 open:bg-danger/15 open:text-danger",
    },
    // At rest (owner, 2026-12-15): the standard button's fill and state ladder; \`bare\` keeps
    // the fill-less style. A checked toggle is one rung up.
    fill: { yes: "bg-fill-2 active:bg-fill-4 open:bg-fill-4", bare: "active:bg-fill-3 open:bg-fill-3", none: "" },
    selected: "text-primary bg-fill-4 active:bg-fill-5 open:bg-fill-5",
    // In a toolbar of an inactive window (toolbar-context.ts).
    dim: "inactive:text-tertiary",
    // On a material (ButtonSurfaceContext): opaque fills, declared last so that they win.
    solid: {
      rest: "bg-white active:bg-[#e6e6e6] open:bg-[#e6e6e6] dark:bg-[#6a6a6a] dark:active:bg-[#7b7b7b] dark:open:bg-[#7b7b7b]",
      on: "bg-[#e6e6e6] active:bg-[#d9d9d9] open:bg-[#d9d9d9] dark:bg-[#7b7b7b] dark:active:bg-[#8c8c8c] dark:open:bg-[#8c8c8c]",
      none: "",
    },
    raised: "shadow-xs",
    $defaultVariants: { variant: "base", fill: "yes", solid: "none" },
  }}
`;

export interface IconButtonProps extends PressableProps {
  icon: IconData;
  /** Draw the icon's filled twin (as Button's `iconFilled`; for example while checked). */
  iconFilled?: boolean;
  /** Required: names the control, and is its tooltip (tranche 2). */
  label: string;
  variant?: IconButtonVariant;
  /** The control scale (scale.ts); an icon button is a square of the control height. */
  size?: ControlSize;
  /** A toggle button: on is one rung up, reported as checked (as Switch's and Checkbox's `checked`). */
  checked?: boolean;
  /** A circle instead of the rounded square. */
  round?: boolean;
  /** Without the resting fill (the second style, kept until apps show which one they need). */
  bare?: boolean;
}

export function IconButton({ icon, iconFilled, label, variant, size, checked, round, bare, ...p }: IconButtonProps) {
  const forced = useForced(p.forceState);
  const joined = useContext(JoinedContext);
  const ink = useContext(IconButtonInkContext);
  const surface = useContext(ButtonSurfaceContext);
  const m = useMetrics(useControlSize(size ?? joined?.size));
  if (joined) {
    return (
      <Member $ink={ink === "primary" || surface !== "today" ? "text" : "icon"} $dim={joined.dim} $selected={checked} style={{ w: m.height, h: m.height, ...corners(joined.at, m.radius) }} {...pressable({ ...p, label, pressed: checked }, forced)}>
        <PressEdges at={joined.at} selected={checked} />
        <IconContext.Provider value={{ size: m.icon, stroke: 1.75 }}>
          {iconFilled ? <Icon icon={icon as FilledIcon} isFilled /> : <Icon icon={icon} />}
        </IconContext.Provider>
      </Member>
    );
  }
  const fill = variant === "primary" || variant === "danger" ? "none" : bare ? "bare" : "yes";
  const dim = useInToolbar() && fill !== "none";
  return (
    <IconButtonFrame
      $variant={(ink === "primary" || surface !== "today") && (variant ?? "base") === "base" ? "strong" : variant}
      $dim={dim}
      style={{ w: m.height, h: m.height, radius: round ? m.height / 2 : m.radius }}
      $fill={fill}
      $selected={checked}
      $solid={surface === "today" || fill === "none" ? "none" : checked ? "on" : "rest"}
      $raised={surface === "raised" && fill !== "none"}
      {...pressable({ ...p, label, pressed: checked }, forced)}
    >
      <IconContext.Provider value={{ size: m.icon, stroke: 1.75 }}>
        {iconFilled ? <Icon icon={icon as FilledIcon} isFilled /> : <Icon icon={icon} />}
      </IconContext.Provider>
    </IconButtonFrame>
  );
}

// ---------------------------------------------------------------- groups

/** Buttons side by side, 8 px apart. */
export const ButtonGroup = tiwi.view`flex flex-row items-center gap-2 min-w-0`;

/** A toolbar's run of controls: 4 px apart, never shrinks. */
export function ToolbarGroup({ children, label }: { children: ReactNode; label?: string }) {
  return (
    <view className="flex flex-row items-center gap-1 shrink-0" role="toolbar" aria-label={label}>
      {children}
    </view>
  );
}

// ---------------------------------------------------------------- JoinedButtons

// Buttons joined in one shape, a short separator between neighbours, as classic macOS toolbars
// grouped Back and Forward (owner, 2026-12-18, T126: "multiple buttons are grouped together with
// small separators between them. Not always, but sometimes we'll use that"). Not a segmented
// control: nothing is selected; each member is a button of its own (a Tab stop, its own press),
// and a member may be a toggle (`checked`).
//
// The shape is the standard button's: fill-2 at rest, the control's height and corner. The
// members draw no fill at rest, so a disabled one fades its ink and the shape stays whole (as
// AppKit dims a disabled segment's content only). A member's press fills its own part, the first
// and last taking the shape's outer corners: over the shape's fill-2, fill-3 in light and fill-2
// in dark land on the standalone button's pressed fill-4 (black 15.4% against 15%, white 22.6%
// against 22%); a checked toggle the same, one rung further while pressed. The keyboard's ring is
// drawn inside the member (`ring-inset`), following its part of the shape, so it does not cover a
// neighbour. The separator: 1 pt wide, half the control's height, centred, line-2 over the shape.
// It is not drawn beside a member that is pressed (pointer or Space) or on (a toggle on, its popup
// open), as AppKit hides its dividers beside a selected segment (owner, T157: "hide separators on
// sides of a pressed or activated button (without a gap)"): hidden by ink, its 1 pt column kept,
// so nothing moves. The rule: a column between two members draws the separator when both are at
// rest, nothing when exactly one is active (pressed, on or open), and the active fill, as tall as
// the shape, when both are, so that they read as one with no gap. A member's pressed fill is
// drawn 1 pt wider than its box on each side that has a column (`PressEdge`, on its own press,
// `group-active:`), and a column goes transparent while either neighbour is pressed
// (`adjacent-active:`, at once, no view run), so the pressed fill covers it whatever the
// neighbours' on state: a column that comes after a member in the tree paints above that member's
// edge, hence the transparency. On and open come from the members' props.
const Shape = tiwi.view`
  flex flex-row items-stretch shrink-0 corner-continuous bg-fill-2
  ${{
    // On a material (ButtonSurfaceContext): the solid button's opaque fill under the members,
    // whose own translucent press fills land on the solid button's (fill-3 over white is #e6e6e6).
    solid: "bg-white dark:bg-[#6a6a6a]",
    raised: "shadow-xs",
  }}
`;
const Member = tiwi.view`
  group flex flex-row items-center justify-center shrink-0 corner-continuous
  active:bg-fill-3 dark:active:bg-fill-2 open:bg-fill-3 dark:open:bg-fill-2
  focus-visible:ring-2 ring-focus-ring ring-inset disabled:opacity-disabled
  ${{
    ink: { icon: "text-secondary active:text-primary open:text-primary", text: "text-primary" },
    selected: "text-primary bg-fill-3 dark:bg-fill-2 active:bg-fill-4 dark:active:bg-fill-3",
    dim: "inactive:text-tertiary",
    $defaultVariants: { ink: "icon" },
  }}
`;
/** A member's pressed fill over the column beside it: 1 pt outside its box, at its start or its
 *  end, as tall as the shape, shown only while the member is pressed. */
const PressEdge = tiwi.view`
  absolute top-0 bottom-0 w-px
  group-active:bg-fill-3 dark:group-active:bg-fill-2
  ${{
    side: { start: "-start-px", end: "-end-px" },
    selected: "group-active:bg-fill-4 dark:group-active:bg-fill-3",
    $defaultVariants: { side: "start" },
  }}
`;
const Joint = tiwi.view`
  w-px shrink-0 self-center bg-line-2 adjacent-active:bg-transparent
  ${{
    beside: { none: "", one: "bg-transparent", both: "bg-fill-3 dark:bg-fill-2 adjacent-active:bg-transparent" },
    $defaultVariants: { beside: "none" },
  }}
`;

/** The pressed fill's edges over the columns beside a member (none at the shape's ends). */
function PressEdges({ at, selected }: { at: JoinedAt; selected?: boolean }) {
  return (
    <>
      {at === "middle" || at === "last" ? <PressEdge role="none" $side="start" $selected={selected} /> : null}
      {at === "middle" || at === "first" ? <PressEdge role="none" $side="end" $selected={selected} /> : null}
    </>
  );
}

/** Whether a member is on, from its props: a toggle on or its popup open (in a preview, forced
 *  open too). */
function isOn(c: ReactNode, preview: boolean): boolean {
  if (!isValidElement(c)) return false;
  const p = c.props as { checked?: boolean; open?: boolean; forceState?: ForcedState[] };
  return !!p.checked || !!p.open || (preview && !!p.forceState?.includes("open"));
}

type JoinedAt = "only" | "first" | "middle" | "last";
const JoinedContext = createContext<{ at: JoinedAt; size?: ControlSize; dim: boolean } | null>(null);

/** A member's corners: the shape's outer ones only (tl, tr, br, bl: the core's corners are
 *  physical; the reading direction is not mapped, Q86). */
function corners(at: JoinedAt, r: number): { radius: number } | { corners: [number, number, number, number] } {
  if (at === "only") return { radius: r };
  if (at === "middle") return { radius: 0 };
  return { corners: at === "first" ? [r, 0, 0, r] : [0, r, r, 0] };
}

export interface JoinedButtonsProps {
  /** Buttons and icon buttons (or what renders one, a menu's trigger): each becomes a part of the
   *  shape. A member is on when its `checked` or `open` prop says so (read here, to hide the
   *  separators beside it), so an element that renders one passes those through. */
  children: ReactNode;
  /** Names the group for assistive technology. */
  label?: string;
  /** The control scale (scale.ts) for members given none; a toolbar's size in a toolbar. */
  size?: ControlSize;
  testID?: string;
}

/** Buttons joined in one shape with a short separator between neighbours (a toolbar's Back and
 *  Forward). Each is its own button and Tab stop; none is selected. */
export function JoinedButtons({ children, label, size: sizeGiven, testID }: JoinedButtonsProps) {
  const size = useControlSize(sizeGiven);
  const m = useMetrics(size);
  const dim = useInToolbar();
  const surface = useContext(ButtonSurfaceContext);
  const items = Children.toArray(children);
  const n = items.length;
  const preview = useInPreview();
  const on = items.map((c) => isOn(c, preview));
  // The column before member i, by how many of its neighbours are on; between two that are on it
  // is as tall as the shape, in their fill.
  const beside = (i: number) => (on[i - 1] && on[i] ? "both" : on[i - 1] || on[i] ? "one" : "none");
  return (
    <Shape role="group" aria-label={label} $solid={surface !== "today"} $raised={surface === "raised"} style={{ h: m.height, radius: m.radius }} testID={testID}>
      {items.map((c, i) => (
        <Fragment key={i}>
          {i > 0 ? <Joint role="none" $beside={beside(i)} style={{ h: beside(i) === "both" ? m.height : Math.round(m.height / 2) }} testID={testID && `${testID}-sep-${i}`} /> : null}
          <JoinedContext.Provider value={{ at: n === 1 ? "only" : i === 0 ? "first" : i === n - 1 ? "last" : "middle", size, dim }}>{c}</JoinedContext.Provider>
        </Fragment>
      ))}
    </Shape>
  );
}

// The button family: the shared pressable behaviour, Button, IconButton, ButtonGroup,
// ToolbarGroup and JoinedButtons (components.md, sections 1 to 3; tokens.md, "Spacing").
//
// The owner's decisions shape the states (kit/design/README.md): no change on hover; a press
// changes the fill, and the ink where stated, never the size or position, instantly; keyboard
// focus shows a 2 px ring that follows the control's corners; open looks pressed; disabled fades
// to 40% and stays legible. The press fills keep the reference's pressed rung (one rung above
// its hover, which we do not show).
import { Children, createContext, Fragment, useContext, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import type { TrackEvent } from "@rouge-kit/react";
import type { Icon as IconData, FilledIcon } from "@rouge-kit/icons";
import { Icon, IconContext } from "./Icon.tsx";
import { useForced, type ForcedState } from "./preview.tsx";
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
    $defaultVariants: { variant: "base", fill: "none" },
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
  const m = useMetrics(useControlSize(size ?? joined?.size));
  if (joined) {
    return (
      <Member $ink="text" $dim={joined.dim} style={{ ...controlStyle(m), ...corners(joined.at, m.radius) }} {...pressable({ ...p, label: label ?? (typeof children === "string" ? children : undefined) }, forced)}>
        {icon ? (
          <IconContext.Provider value={{ size: m.icon, stroke: 1.75 }}>
            {iconFilled ? <Icon icon={icon as FilledIcon} filled /> : <Icon icon={icon} />}
          </IconContext.Provider>
        ) : null}
        <text className="truncate" style={labelStyle(m)}>{children}</text>
      </Member>
    );
  }
  return (
    <ButtonFrame $variant={variant ?? (p.isDefault ? "primary" : undefined)} $fill={variant === "light" ? (bare ? "bare" : "yes") : "none"} style={controlStyle(m, { pill })} {...pressable({ ...p, label: label ?? (typeof children === "string" ? children : undefined) }, forced)}>
      {icon ? (
        <IconContext.Provider value={{ size: m.icon, stroke: 1.75 }}>
          {iconFilled ? <Icon icon={icon as FilledIcon} filled /> : <Icon icon={icon} />}
        </IconContext.Provider>
      ) : null}
      <text className="truncate" style={labelStyle(m)}>{children}</text>
    </ButtonFrame>
  );
}

// ---------------------------------------------------------------- IconButton

export type IconButtonVariant = "light" | "base" | "primary" | "danger";
const IconButtonFrame = tiwi.view`
  flex flex-row items-center justify-center shrink-0 corner-continuous
  focus-visible:ring-2 ring-focus-ring disabled:opacity-disabled open:text-primary
  ${{
    variant: {
      light: "text-tertiary active:text-secondary",
      base: "text-secondary active:text-primary",
      primary: "text-on-accent bg-accent active:bg-accent-active open:bg-accent-active open:text-on-accent",
      danger: "text-danger active:bg-danger/15 open:bg-danger/15 open:text-danger",
    },
    // At rest (owner, 2026-12-15): the standard button's fill and state ladder; \`bare\` keeps
    // the fill-less style. A checked toggle is one rung up.
    fill: { yes: "bg-fill-2 active:bg-fill-4 open:bg-fill-4", bare: "active:bg-fill-3 open:bg-fill-3", none: "" },
    selected: "text-primary bg-fill-4 active:bg-fill-5 open:bg-fill-5",
    // In a toolbar of an inactive window (toolbar-context.ts).
    dim: "inactive:text-tertiary",
    $defaultVariants: { variant: "base", fill: "yes" },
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
  const m = useMetrics(useControlSize(size ?? joined?.size));
  if (joined) {
    return (
      <Member $ink="icon" $dim={joined.dim} $selected={checked} style={{ w: m.height, h: m.height, ...corners(joined.at, m.radius) }} {...pressable({ ...p, label, pressed: checked }, forced)}>
        <IconContext.Provider value={{ size: m.icon, stroke: 1.75 }}>
          {iconFilled ? <Icon icon={icon as FilledIcon} filled /> : <Icon icon={icon} />}
        </IconContext.Provider>
      </Member>
    );
  }
  const fill = variant === "primary" || variant === "danger" ? "none" : bare ? "bare" : "yes";
  const dim = useInToolbar() && fill !== "none";
  return (
    <IconButtonFrame
      $variant={variant}
      $dim={dim}
      style={{ w: m.height, h: m.height, radius: round ? m.height / 2 : m.radius }}
      $fill={fill}
      $selected={checked}
      {...pressable({ ...p, label, pressed: checked }, forced)}
    >
      <IconContext.Provider value={{ size: m.icon, stroke: 1.75 }}>
        {iconFilled ? <Icon icon={icon as FilledIcon} filled /> : <Icon icon={icon} />}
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
// neighbour. The separator: 1 pt wide, half the control's height, centred, line-2 over the shape;
// it stays while a neighbour is pressed (ours: a separator that hides beside a pressed member
// needs the press of a sibling, which the core does not give a style; AppKit hides its dividers
// beside a selected segment, which a group of buttons does not have).
const Shape = tiwi.view`flex flex-row items-stretch shrink-0 corner-continuous bg-fill-2`;
const Member = tiwi.view`
  flex flex-row items-center justify-center shrink-0 corner-continuous
  active:bg-fill-3 dark:active:bg-fill-2 open:bg-fill-3 dark:open:bg-fill-2
  focus-visible:ring-2 ring-focus-ring ring-inset disabled:opacity-disabled
  ${{
    ink: { icon: "text-secondary active:text-primary open:text-primary", text: "text-primary" },
    selected: "text-primary bg-fill-3 dark:bg-fill-2 active:bg-fill-4 dark:active:bg-fill-3",
    dim: "inactive:text-tertiary",
    $defaultVariants: { ink: "icon" },
  }}
`;
const Joint = tiwi.view`w-px shrink-0 self-center bg-line-2`;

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
  /** Buttons and icon buttons (or what renders one, a menu's trigger): each becomes a part of the shape. */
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
  const items = Children.toArray(children);
  const n = items.length;
  return (
    <Shape role="group" aria-label={label} style={{ h: m.height, radius: m.radius }} testID={testID}>
      {items.map((c, i) => (
        <Fragment key={i}>
          {i > 0 ? <Joint role="none" style={{ h: Math.round(m.height / 2) }} testID={testID && `${testID}-sep-${i}`} /> : null}
          <JoinedContext.Provider value={{ at: n === 1 ? "only" : i === 0 ? "first" : i === n - 1 ? "last" : "middle", size, dim }}>{c}</JoinedContext.Provider>
        </Fragment>
      ))}
    </Shape>
  );
}

// The button family: the shared pressable behaviour, Button, IconButton, ButtonGroup and
// ToolbarGroup (components.md, sections 1 to 3; tokens.md, "Spacing").
//
// The owner's decisions shape the states (kit/design/README.md): no change on hover; a press
// changes the fill, and the ink where stated, never the size or position, instantly; keyboard
// focus shows a 2 px ring that follows the control's corners; open looks pressed; disabled fades
// to 40% and stays legible. The press fills keep the reference's pressed rung (one rung above
// its hover, which we do not show).
import type { ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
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
  const m = useMetrics(useControlSize(size));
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
  const m = useMetrics(useControlSize(size));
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

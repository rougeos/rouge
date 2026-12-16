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

/** What every pressable control takes. */
export interface PressableProps {
  /** Runs on release inside, on Space, and on Return while focused. */
  onPress?: () => void;
  /** Takes no input, is skipped by Tab, and fades. */
  disabled?: boolean;
  /** The window's default action: Return runs it unless the focused control uses Return. */
  isDefault?: boolean;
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
    onPress: p.disabled ? undefined : p.onPress,
    forceState: forced.forceState,
    testID: p.testID,
  } as const;
}

// ---------------------------------------------------------------- Button

export type ButtonVariant = "light" | "base" | "primary";
export type ButtonSize = "compact" | "regular" | "large" | "extraLarge";

const ButtonFrame = tiwi.view`
  flex flex-row items-center justify-center min-w-0 gap-1.5 rounded-lg corner-continuous
  focus-visible:ring-2 ring-focus-ring disabled:opacity-disabled
  ${{
    variant: {
      light: "text-secondary active:bg-fill-3 active:text-primary open:bg-fill-3 open:text-primary",
      base: "text-primary bg-fill-2 active:bg-fill-4 open:bg-fill-4",
      primary: "text-on-inverse bg-inverse active:bg-inverse/70 open:bg-inverse/70",
    },
    size: {
      compact: "h-6 px-1.5 py-0.5 text-sm",
      regular: "h-6.5 px-2 py-1 text-xs",
      large: "h-7 px-2 py-[5px] text-xs",
      extraLarge: "h-8 px-3 py-1.5 text-sm",
    },
    pill: "rounded-full px-2.5",
    $defaultVariants: { variant: "base", size: "regular" },
  }}
`;

export interface ButtonProps extends PressableProps {
  children: ReactNode;
  variant?: ButtonVariant;
  size?: ButtonSize;
  /** A pill instead of the 10 px rounded rectangle. */
  pill?: boolean;
  /** A leading icon (14 px). */
  icon?: IconData;
  /** Draw the icon's filled twin. */
  iconFilled?: boolean;
  /** The accessible name when the label is not plain text. */
  label?: string;
}

export function Button({ children, variant, size, pill, icon, iconFilled, label, ...p }: ButtonProps) {
  const forced = useForced(p.forceState);
  return (
    <ButtonFrame $variant={variant} $size={size} $pill={pill} {...pressable({ ...p, label: label ?? (typeof children === "string" ? children : undefined) }, forced)}>
      {icon ? (
        <IconContext.Provider value={{ size: 14, stroke: 1.75 }}>
          {iconFilled ? <Icon icon={icon as FilledIcon} filled /> : <Icon icon={icon} />}
        </IconContext.Provider>
      ) : null}
      <text className="truncate">{children}</text>
    </ButtonFrame>
  );
}

// ---------------------------------------------------------------- IconButton

export type IconButtonVariant = "light" | "base" | "primary" | "danger";
export type IconButtonSize = "tiny" | "small" | "regular" | "large" | "extraLarge";
/** How a borderless icon button looks at rest, with no hover (a choice put to the owner; see the canvas). */
export type IconButtonRest = "none" | "fill" | "ink";

const IconButtonFrame = tiwi.view`
  flex flex-row items-center justify-center shrink-0 rounded-lg corner-continuous
  focus-visible:ring-2 ring-focus-ring disabled:opacity-disabled
  active:bg-fill-3 open:bg-fill-3 open:text-primary
  ${{
    variant: {
      light: "text-tertiary active:text-secondary",
      base: "text-secondary active:text-primary",
      primary: "text-on-accent bg-accent active:bg-accent-active open:bg-accent-active open:text-on-accent disabled:bg-fill-4 disabled:text-secondary",
      danger: "text-danger active:bg-danger/15 open:bg-danger/15 open:text-danger",
    },
    size: {
      tiny: "size-5 p-0.75 rounded-md",
      small: "size-5.5 p-1 rounded-md",
      regular: "size-6.5 p-1.5",
      large: "size-7 p-1.5",
      extraLarge: "size-8 p-2",
    },
    rest: {
      none: "",
      fill: "bg-fill-1",
      ink: "text-primary",
    },
    selected: "text-primary bg-fill-2 active:bg-fill-4 open:bg-fill-4",
    round: "rounded-full",
    $defaultVariants: { variant: "base", size: "regular", rest: "none" },
  }}
`;

export interface IconButtonProps extends PressableProps {
  icon: IconData;
  /** Draw the icon's filled twin (for example when selected). */
  filled?: boolean;
  /** Required: names the control, and is its tooltip (tranche 2). */
  label: string;
  variant?: IconButtonVariant;
  size?: IconButtonSize;
  /** A toggle that is on: one rung up, reported as pressed. */
  selected?: boolean;
  /** A circle instead of the rounded square. */
  round?: boolean;
  /** Resting look of the light and base variants (a choice put to the owner). Default: none. */
  rest?: IconButtonRest;
}

export function IconButton({ icon, filled, label, variant, size = "regular", selected, round, rest, ...p }: IconButtonProps) {
  const forced = useForced(p.forceState);
  const px = size === "large" || size === "extraLarge" ? 16 : 14;
  const accentedRest = variant === "primary" || variant === "danger" ? "none" : rest;
  return (
    <IconButtonFrame
      $variant={variant}
      $size={size}
      $rest={selected ? "none" : accentedRest}
      $selected={selected}
      $round={round}
      {...pressable({ ...p, label, pressed: selected === undefined ? undefined : selected }, forced)}
    >
      <IconContext.Provider value={{ size: px, stroke: 1.75 }}>
        {filled ? <Icon icon={icon as FilledIcon} filled /> : <Icon icon={icon} />}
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

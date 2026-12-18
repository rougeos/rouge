// What every pressable control shares: its props, and the host props they make (role, name,
// states, activation, focus). Button, IconButton, the toggles, Select and the menus' triggers.
import type { TrackEvent } from "@rouge-kit/react";
import type { useForced, ForcedState } from "./preview.tsx";

/** What every pressable control takes. */
export interface PressableProps {
  /** Takes no input, is skipped by Tab, and fades. */
  readonly isDisabled?: boolean;
  /** The window's default action: Return runs it whatever has focus (a field with a submit
   *  handler excepted). A default button takes the primary look unless given a variant. Never
   *  the default: a destructive action. */
  readonly isDefault?: boolean;
  /** The window's cancel action: Escape runs it, unless a popup or the focused field uses Escape. */
  readonly isCancel?: boolean;
  /** A popup this control opens is open: it looks pressed and reports expanded. */
  readonly isOpen?: boolean;
  /** The kind of popup this control opens. */
  readonly popup?: "menu" | "listbox" | "dialog";
  /** A command's shortcut, shown in its tooltip (tranche 2) and reported to assistive technology. */
  readonly shortcut?: string;
  /** Previews only: paint as pressed, keyboard focused or open (see preview.tsx). */
  readonly forceState?: ForcedState[];
  readonly testID?: string;
  /** Runs on release inside and on Space while focused (Return is the default button's, Escape the cancel button's). */
  readonly onPress?: () => void;
  /** The pointer pressed on the control, followed until it is released (a menu's trigger opens
   *  its menu on the press and follows the held pointer into it: menu-hold.ts). */
  readonly onTrack?: (e: TrackEvent) => void;
}

/** What `pressable` reads: a control's pressable props, its accessible name, whether it is a
 *  toggle that is on, and its role. */
export interface PressableInput extends PressableProps {
  readonly label?: string;
  readonly isPressed?: boolean;
  readonly role?: "button" | "switch" | "checkbox" | "radio" | "tab";
}

/** The host props of a pressable element: role, name, states, activation, focus. */
export function pressable(p: PressableInput, forced: ReturnType<typeof useForced>) {
  const isOpen = !!p.isOpen || forced.open;
  return {
    role: p.role ?? "button",
    "aria-label": p.label,
    "aria-pressed": p.isPressed,
    "aria-expanded": p.popup || isOpen ? isOpen : undefined,
    "aria-haspopup": p.popup,
    disabled: p.isDisabled,
    focusable: !p.isDisabled,
    defaultAction: p.isDefault,
    cancelAction: p.isCancel,
    onPress: p.isDisabled ? undefined : p.onPress,
    onTrack: p.isDisabled ? undefined : p.onTrack,
    forceState: forced.forceState,
    testID: p.testID,
  } as const;
}

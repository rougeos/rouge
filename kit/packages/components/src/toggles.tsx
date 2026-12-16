// Switch, Checkbox, RadioGroup and SegmentedControl.
//
// The switch is the reference's (components.md, section 9). The other three are not in the
// reference (inventory.md); they are ours, drawn in the same language, with classic macOS
// behaviour:
//   - Checkbox: a 14 px box, radius 4, in a 26 px row; the label is part of the target (a click
//     on it toggles), Space toggles. Off: surface fill and a line-2 edge; on and mixed: the accent
//     with a white check or dash (stroke 3 on the 24 grid, so about 1.75 px at 14 px). Pressed:
//     off darkens one rung, on turns accent-active.
//   - RadioGroup: 14 px circles in 26 px rows. On: the accent with a 6 px white dot. Arrow keys
//     move the selection (selection follows focus, as in macOS radio groups), Tab enters at the
//     selected one.
//   - SegmentedControl: a 26 px fill-2 track with a 2 px inset; the selected segment is a raised
//     surface-1 (dark: fill-4) pill with shadow-xs, radius 8 inside the track's 10, so the corners
//     stay concentric. Arrow keys move focus between segments; Space or Return selects (macOS:
//     selection does not follow focus in a segmented control).
// Every value marked "ours" above is a proposal for the owner to judge in the canvas.
import { useState } from "react";
import { tiwi } from "@rouge-kit/style";
import { check, minus } from "@rouge-kit/icons";
import { Icon } from "./Icon.tsx";
import { pressable, type PressableProps } from "./Button.tsx";
import { useForced } from "./preview.tsx";

/** A value that is either controlled (`value` + `onChange`) or kept inside (`defaultValue`). */
function useControlled<T>(value: T | undefined, defaultValue: T, onChange?: (v: T) => void): [T, (v: T) => void] {
  const [own, setOwn] = useState(defaultValue);
  const v = value === undefined ? own : value;
  return [v, (n: T) => { if (value === undefined) setOwn(n); onChange?.(n); }];
}

interface ToggleProps extends Omit<PressableProps, "onPress" | "popup" | "open" | "isDefault"> {
  checked?: boolean;
  defaultChecked?: boolean;
  onChange?: (checked: boolean) => void;
}

// ---------------------------------------------------------------- Switch

const SwitchTrack = tiwi.view`
  w-[38px] h-5 shrink-0 rounded-full corner-continuous bg-fill-4 checked:bg-accent
  focus-visible:ring-2 ring-focus-ring disabled:opacity-disabled spring-toggle
`;
const SwitchThumb = tiwi.view`
  absolute top-0.5 left-0.5 w-[22px] h-4 rounded-full corner-continuous bg-white shadow-sm spring-toggle
  ${{ on: "left-3.5" }}
`;

export interface SwitchProps extends ToggleProps {
  /** Required: names the setting (the visible label is the caller's). */
  label: string;
}

export function Switch({ checked, defaultChecked = false, onChange, label, ...p }: SwitchProps) {
  const [on, set] = useControlled(checked, defaultChecked, onChange);
  const forced = useForced(p.forceState);
  return (
    <SwitchTrack {...pressable({ ...p, label, role: "switch", onPress: () => set(!on) }, forced)} aria-checked={on}>
      <SwitchThumb $on={on} testID={p.testID && `${p.testID}-thumb`} />
    </SwitchTrack>
  );
}

// ---------------------------------------------------------------- Checkbox

const CheckRow = tiwi.view`flex flex-row items-center gap-1.5 h-6.5 min-w-0 disabled:opacity-disabled text-xs text-primary`;
const CheckBox = tiwi.view`
  flex items-center justify-center size-3.5 shrink-0 rounded-[4px] corner-continuous
  bg-surface-1 dark:bg-fill-3 border border-line-2 text-on-accent
  active:bg-fill-3 dark:active:bg-fill-4 checked:bg-accent checked:border-accent checked:active:bg-accent-active checked:active:border-accent-active
  dark:checked:bg-accent dark:checked:active:bg-accent-active
  focus-visible:ring-2 ring-focus-ring
`;

export interface CheckboxProps extends ToggleProps {
  /** The visible label; it is part of the click target. */
  children?: string;
  /** The accessible name when there is no visible label. */
  label?: string;
  /** Neither on nor off (some of a group); a press turns it on. */
  mixed?: boolean;
}

export function Checkbox({ checked, defaultChecked = false, onChange, children, label, mixed, ...p }: CheckboxProps) {
  const [on, set] = useControlled(checked, defaultChecked, onChange);
  const forced = useForced(p.forceState);
  const filled = on || !!mixed;
  const host = pressable({ ...p, label: label ?? children, role: "checkbox", onPress: () => set(mixed ? true : !on) }, forced);
  return (
    <CheckRow {...host} forceState={undefined} aria-checked={filled}>
      <CheckBox aria-checked={filled} role="none" forceState={forced.forceState}>
        {filled ? <Icon icon={mixed ? minus : check} size={12} stroke={3} /> : null}
      </CheckBox>
      {children ? <text className="truncate">{children}</text> : null}
    </CheckRow>
  );
}

// ---------------------------------------------------------------- RadioGroup

const RadioCircle = tiwi.view`
  flex items-center justify-center size-3.5 shrink-0 rounded-full
  bg-surface-1 dark:bg-fill-3 border border-line-2
  active:bg-fill-3 dark:active:bg-fill-4 checked:bg-accent checked:border-accent checked:active:bg-accent-active checked:active:border-accent-active
  dark:checked:bg-accent dark:checked:active:bg-accent-active
  focus-visible:ring-2 ring-focus-ring
`;
const RadioDot = tiwi.view`size-1.5 rounded-full bg-white`;

export interface RadioOption<V extends string> {
  value: V;
  label: string;
  disabled?: boolean;
}

export interface RadioGroupProps<V extends string> {
  options: RadioOption<V>[];
  value?: V;
  defaultValue?: V;
  onChange?: (value: V) => void;
  /** Names the group. */
  label: string;
  disabled?: boolean;
  /** Previews only: per option value, states to force. */
  forceState?: Partial<Record<V, ("press" | "focus")[]>>;
  testID?: string;
}

export function RadioGroup<V extends string>({ options, value, defaultValue, onChange, label, disabled, forceState, testID }: RadioGroupProps<V>) {
  const [v, set] = useControlled<V | undefined>(value, defaultValue, onChange as (v: V | undefined) => void);
  return (
    <view role="radiogroup" aria-label={label} focusGroup focusFollows className="flex flex-col" testID={testID}>
      {options.map((o) => (
        <RadioRow key={o.value} option={o} on={v === o.value} disabled={disabled || o.disabled} force={forceState?.[o.value]} onPick={() => set(o.value)} />
      ))}
    </view>
  );
}

function RadioRow<V extends string>({ option, on, disabled, force, onPick }: { option: RadioOption<V>; on: boolean; disabled?: boolean; force?: ("press" | "focus")[]; onPick: () => void }) {
  const forced = useForced(force);
  return (
    <CheckRow {...pressable({ label: option.label, role: "radio", disabled, onPress: onPick, testID: `radio-${option.value}` }, forced)} forceState={undefined} aria-checked={on}>
      <RadioCircle aria-checked={on} role="none" forceState={forced.forceState}>
        {on ? <RadioDot /> : null}
      </RadioCircle>
      <text className="truncate">{option.label}</text>
    </CheckRow>
  );
}

// ---------------------------------------------------------------- SegmentedControl

// The box keeps the track at its own width in a column and centred on a row's centre line (a
// track that set its own alignment would override the row's).
const SegBox = tiwi.view`flex flex-row shrink-0`;
const SegTrack = tiwi.view`flex flex-row items-stretch h-6.5 p-0.5 gap-0.5 rounded-lg corner-continuous bg-fill-2 shrink-0 disabled:opacity-disabled ${{ equal: "flex-1" }}`;
const Segment = tiwi.view`
  flex flex-row items-center justify-center gap-1.5 px-2.5 rounded-md corner-continuous
  text-xs text-secondary active:bg-fill-2
  selected:text-primary selected:bg-surface-1 selected:shadow-xs dark:selected:bg-fill-4 selected:active:bg-surface-1 dark:selected:active:bg-fill-4
  focus-visible:ring-2 ring-focus-ring
  ${{ equal: "flex-1 min-w-0" }}
`;

export interface SegmentOption<V extends string> {
  value: V;
  /** The text, or the accessible name of an icon segment. */
  label: string;
  icon?: import("@rouge-kit/icons").Icon;
  /** Show only the icon (the label names it). */
  iconOnly?: boolean;
}

export interface SegmentedControlProps<V extends string> {
  options: SegmentOption<V>[];
  value?: V;
  defaultValue?: V;
  onChange?: (value: V) => void;
  label: string;
  disabled?: boolean;
  /** Segments share the control's width equally; the control fills its container's width. */
  equal?: boolean;
  forceState?: Partial<Record<V, ("press" | "focus")[]>>;
  testID?: string;
}

export function SegmentedControl<V extends string>({ options, value, defaultValue, onChange, label, disabled, equal, forceState, testID }: SegmentedControlProps<V>) {
  const [v, set] = useControlled<V | undefined>(value, defaultValue, onChange as (v: V | undefined) => void);
  return (
    <SegBox>
    <SegTrack $equal={equal} role="radiogroup" aria-label={label} focusGroup disabled={disabled} testID={testID}>
      {options.map((o) => (
        <SegmentItem key={o.value} option={o} on={v === o.value} disabled={disabled} equal={equal} force={forceState?.[o.value]} onPick={() => set(o.value)} />
      ))}
    </SegTrack>
    </SegBox>
  );
}

function SegmentItem<V extends string>({ option, on, disabled, equal, force, onPick }: { option: SegmentOption<V>; on: boolean; disabled?: boolean; equal?: boolean; force?: ("press" | "focus")[]; onPick: () => void }) {
  const forced = useForced(force);
  return (
    <Segment $equal={equal} {...pressable({ label: option.label, role: "radio", disabled, onPress: onPick, testID: `segment-${option.value}` }, forced)} aria-checked={on} aria-selected={on}>
      {option.icon ? <Icon icon={option.icon} size={14} /> : null}
      {option.iconOnly && option.icon ? null : <text className="truncate">{option.label}</text>}
    </Segment>
  );
}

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
//     stay concentric. Arrow keys move focus between segments; Space selects (macOS: selection
//     does not follow focus in a segmented control; Return stays the window's default button).
// Every value marked "ours" above is a proposal for the owner to judge in the canvas.
import { useState } from "react";
import { tiwi } from "@rouge-kit/style";
import { check } from "@rouge-kit/icons";
import { Icon } from "./Icon.tsx";
import { pressable, type PressableProps } from "./Button.tsx";
import { useForced } from "./preview.tsx";
import { useMetrics, useControlSize, controlStyle, labelStyle, type ControlSize } from "./scale.ts";
import { useInToolbar } from "./toolbar-context.ts";

/** A value that is either controlled (`value` + `onChange`) or kept inside (`defaultValue`). */
export function useControlled<T>(value: T | undefined, defaultValue: T, onChange?: (v: T) => void): [T, (v: T) => void] {
  const [own, setOwn] = useState(defaultValue);
  const v = value === undefined ? own : value;
  return [v, (n: T) => { if (value === undefined) setOwn(n); onChange?.(n); }];
}

interface ToggleProps extends Omit<PressableProps, "onPress" | "popup" | "open" | "isDefault" | "isCancel"> {
  checked?: boolean;
  defaultChecked?: boolean;
  onChange?: (checked: boolean) => void;
}

// ---------------------------------------------------------------- Switch

// Turning on or off, the thumb travels on the reference's curve, 250 ms of
// cubic-bezier(0.34, 1.4, 0.64, 1) (--motion-toggle, `ease-overshoot`: about 5% past its rest,
// then back), the same both ways (owner, 2026-12-18), and the track's colour fades between the
// off fill and the accent over the same 250 ms, with no bounce: the thumb may overshoot, a
// colour must not pass the accent (owner, 2026-12-16: "the accent color of the switch should
// fade"), whether by pointer or keyboard. The thumb moves by its inline-start inset, not a
// translation: the renderer moves its frame at paint without laying out again, and an inset
// follows the reading direction where a translation would not. A press shows on the thumb only, at once: it turns
// knob-pressed while the switch (its track, or the row with its label) is pressed; the track's
// colour does not change (owner, 2026-12-16; macOS measured in the test VM: only the knob
// changes). The track and the labelled row are groups (`group`), the thumb follows their press
// (`group-active:`, group_press in the core).
const SwitchTrack = tiwi.view`
  group w-[38px] h-5 shrink-0 rounded-full corner-continuous bg-fill-4 transition duration-250 ease-out
  checked:bg-accent
  focus-visible:ring-2 ring-focus-ring disabled:opacity-disabled
`;
const SwitchThumb = tiwi.view`
  absolute top-0.5 inset-s-0.5 w-[22px] h-4 rounded-full corner-continuous bg-knob group-active:bg-knob-pressed shadow-sm transition duration-250 ease-overshoot
  ${{ on: "inset-s-3.5" }}
`;

export interface SwitchProps extends ToggleProps {
  /** Names the setting; required when there is no visible label. */
  label?: string;
  /** A visible label before the switch, part of its click target (as a checkbox's). */
  children?: string;
  /** The control scale (scale.ts): with a label, the row's height and text. The switch itself
   *  keeps one size. */
  size?: ControlSize;
}

export function Switch({ checked, defaultChecked = false, onChange, label, children, size = "regular", ...p }: SwitchProps) {
  const [on, set] = useControlled(checked, defaultChecked, onChange);
  const forced = useForced(p.forceState);
  const m = useMetrics(size);
  const host = pressable({ ...p, label: label ?? children, role: "switch", onPress: () => set(!on) }, forced);
  if (!children) {
    return (
      <SwitchTrack {...host} aria-checked={on}>
        <SwitchThumb $on={on} testID={p.testID && `${p.testID}-thumb`} />
      </SwitchTrack>
    );
  }
  return (
    <CheckRow style={controlStyle(m, { pad: false })} {...host} forceState={undefined} aria-checked={on}>
      <text className="truncate flex-1" style={labelStyle(m)}>{children}</text>
      <SwitchTrack aria-checked={on} role="none" forceState={forced.forceState} testID={p.testID && `${p.testID}-track`}>
        <SwitchThumb $on={on} testID={p.testID && `${p.testID}-thumb`} />
      </SwitchTrack>
    </CheckRow>
  );
}

// ---------------------------------------------------------------- Checkbox

// The row takes the control scale's height, text and gap; the box its box size (scale.ts).
// The row is the pressable (its label is part of the target), so it is a group and the box, the
// circle or the switch's thumb inside it shows the row's press (`group-active:`, at once; a press
// on the label shows on the box as a press on the box does).
const CheckRow = tiwi.view`group flex flex-row items-center min-w-0 disabled:opacity-disabled text-primary`;
const CheckBox = tiwi.view`
  flex items-center justify-center shrink-0 rounded-box corner-continuous
  bg-surface-1 dark:bg-fill-3 border border-line-2 text-on-accent
  group-active:bg-fill-3 dark:group-active:bg-fill-4 checked:bg-accent checked:border-accent checked:group-active:bg-accent-active checked:group-active:border-accent-active
  dark:checked:bg-accent dark:checked:group-active:bg-accent-active
  focus-visible:ring-2 ring-focus-ring
`;

// The mixed state's dash: the minus glyph's line (14 of 24 units long, stroke 3, round caps) as
// a box, so its fill snaps to whole device pixels. Drawn as a stroked glyph it straddled two pixel
// rows at scale 1 (a 1.5 pt line centred on a pixel edge) and showed pale; as a box it is two
// solid rows at scale 1 and the same three at scale 2.
const Dash = tiwi.view`rounded-full corner-continuous bg-on-accent shrink-0`;
function MixedDash({ glyph }: { glyph: number }) {
  const t = (3 * glyph) / 24;
  return <Dash style={{ w: (14 * glyph) / 24 + t, h: t }} role="none" />;
}

export interface CheckboxProps extends ToggleProps {
  /** The visible label; it is part of the click target. */
  children?: string;
  /** The accessible name when there is no visible label. */
  label?: string;
  /** Neither on nor off (some of a group); a press turns it on. */
  mixed?: boolean;
  /** The control scale (scale.ts): the row's height and the label's text. */
  size?: ControlSize;
}

export function Checkbox({ checked, defaultChecked = false, onChange, children, label, mixed, size = "regular", ...p }: CheckboxProps) {
  const [on, set] = useControlled(checked, defaultChecked, onChange);
  const forced = useForced(p.forceState);
  const filled = on || !!mixed;
  const m = useMetrics(size);
  const host = pressable({ ...p, label: label ?? children, role: "checkbox", onPress: () => set(mixed ? true : !on) }, forced);
  return (
    <CheckRow style={controlStyle(m, { pad: false })} {...host} forceState={undefined} aria-checked={mixed ? "mixed" : on}>
      <CheckBox style={{ w: m.box, h: m.box }} aria-checked={filled} role="none" forceState={forced.forceState} testID={p.testID && `${p.testID}-box`}>
        {mixed ? <MixedDash glyph={m.box - 2} /> : on ? <Icon icon={check} size={m.box - 2} stroke={3} /> : null}
      </CheckBox>
      {children ? <text className="truncate" style={labelStyle(m)}>{children}</text> : null}
    </CheckRow>
  );
}

// ---------------------------------------------------------------- RadioGroup

const RadioCircle = tiwi.view`
  flex items-center justify-center shrink-0 rounded-full
  bg-surface-1 dark:bg-fill-3 border border-line-2
  group-active:bg-fill-3 dark:group-active:bg-fill-4 checked:bg-accent checked:border-accent checked:group-active:bg-accent-active checked:group-active:border-accent-active
  dark:checked:bg-accent dark:checked:group-active:bg-accent-active
  focus-visible:ring-2 ring-focus-ring
`;
// The dot scales with the circle: 3/7 of it, to the half point (6 in 14, as before).
const RadioDot = tiwi.view`rounded-full bg-on-accent`;
const dotOf = (box: number) => Math.round((box * 3) / 7 * 2) / 2;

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
  /** The control scale (scale.ts): the rows' height and the labels' text. */
  size?: ControlSize;
  /** Previews only: per option value, states to force (each as a control's `forceState`). */
  forceOptionState?: Partial<Record<V, ("press" | "focus")[]>>;
  testID?: string;
}

export function RadioGroup<V extends string>({ options, value, defaultValue, onChange, label, disabled, size = "regular", forceOptionState, testID }: RadioGroupProps<V>) {
  const [v, set] = useControlled<V | undefined>(value, defaultValue, onChange as (v: V | undefined) => void);
  return (
    <view role="radiogroup" aria-label={label} focusGroup focusFollows className="flex flex-col" testID={testID}>
      {options.map((o) => (
        <RadioRow key={o.value} option={o} on={v === o.value} disabled={disabled || o.disabled} size={size} force={forceOptionState?.[o.value]} testID={testID && `${testID}-${o.value}`} onPick={() => set(o.value)} />
      ))}
    </view>
  );
}

function RadioRow<V extends string>({ option, on, disabled, size, force, testID, onPick }: { option: RadioOption<V>; on: boolean; disabled?: boolean; size: ControlSize; force?: ("press" | "focus")[]; testID?: string; onPick: () => void }) {
  const forced = useForced(force);
  const m = useMetrics(size);
  return (
    <CheckRow style={controlStyle(m, { pad: false })} {...pressable({ label: option.label, role: "radio", disabled, onPress: onPick, testID }, forced)} forceState={undefined} aria-checked={on}>
      <RadioCircle style={{ w: m.box, h: m.box }} aria-checked={on} role="none" forceState={forced.forceState} testID={testID && `${testID}-circle`}>
        {on ? <RadioDot style={{ w: dotOf(m.box), h: dotOf(m.box) }} /> : null}
      </RadioCircle>
      <text className="truncate" style={labelStyle(m)}>{option.label}</text>
    </CheckRow>
  );
}

// ---------------------------------------------------------------- SegmentedControl

// The box keeps the track at its own width in a column and centred on a row's centre line (a
// track that set its own alignment would override the row's).
const SegBox = tiwi.view`flex flex-row shrink-0`;
const SegTrack = tiwi.view`flex flex-row items-stretch p-0.5 gap-0.5 corner-continuous bg-fill-2 shrink-0 disabled:opacity-disabled ${{ equal: "flex-1" }}`;
const Segment = tiwi.view`
  flex flex-row items-center justify-center corner-continuous
  text-secondary active:bg-fill-2
  selected:text-primary selected:bg-surface-1 selected:shadow-xs dark:selected:bg-fill-4 selected:active:bg-surface-1 dark:selected:active:bg-fill-4
  focus-visible:ring-2 ring-focus-ring ring-inset
  ${{ equal: "flex-1 min-w-0", dim: "inactive:text-tertiary selected:inactive:text-tertiary", off: "text-tertiary" }}
`;

export interface SegmentOption<V extends string> {
  value: V;
  /** The text, or the accessible name of an icon segment. */
  label: string;
  icon?: import("@rouge-kit/icons").Icon;
  /** Show only the icon (the label names it). */
  iconOnly?: boolean;
  /** This segment cannot be chosen (the rest of the control can): its ink turns tertiary, as
   *  AppKit draws a disabled segment's (the whole control disabled fades instead). */
  disabled?: boolean;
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
  /** The control scale (scale.ts). */
  size?: ControlSize;
  /** Previews only: per option value, states to force (each as a control's `forceState`). */
  forceOptionState?: Partial<Record<V, ("press" | "focus")[]>>;
  testID?: string;
}

export function SegmentedControl<V extends string>({ options, value, defaultValue, onChange, label, disabled, equal, size: sizeGiven, forceOptionState, testID }: SegmentedControlProps<V>) {
  const [v, set] = useControlled<V | undefined>(value, defaultValue, onChange as (v: V | undefined) => void);
  const size = useControlSize(sizeGiven);
  const m = useMetrics(size);
  return (
    <SegBox>
    <SegTrack style={{ h: m.height, radius: m.radius }} $equal={equal} role="radiogroup" aria-label={label} focusGroup disabled={disabled} testID={testID}>
      {options.map((o) => (
        <SegmentItem key={o.value} option={o} on={v === o.value} disabled={disabled || o.disabled} off={!disabled && !!o.disabled} equal={equal} size={size} force={forceOptionState?.[o.value]} testID={testID && `${testID}-${o.value}`} onPick={() => set(o.value)} />
      ))}
    </SegTrack>
    </SegBox>
  );
}

function SegmentItem<V extends string>({ option, on, disabled, off, equal, size, force, testID, onPick }: { option: SegmentOption<V>; on: boolean; disabled?: boolean; off?: boolean; equal?: boolean; size: ControlSize; force?: ("press" | "focus")[]; testID?: string; onPick: () => void }) {
  const forced = useForced(force);
  const dim = useInToolbar();
  const m = useMetrics(size);
  return (
    <Segment style={{ ...controlStyle(m), h: undefined, radius: m.radius - 2 }} $equal={equal} $dim={dim} $off={off} {...pressable({ label: option.label, role: "radio", disabled, onPress: onPick, testID }, forced)} aria-checked={on} aria-selected={on}>
      {option.icon ? <Icon icon={option.icon} size={m.icon} /> : null}
      {option.iconOnly && option.icon ? null : <text className="truncate" style={labelStyle(m)}>{option.label}</text>}
    </Segment>
  );
}

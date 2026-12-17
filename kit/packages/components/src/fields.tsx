// TextInput and TextArea (components.md, sections 7 and 8).
//
// Fields show focus with the same ring as every control (focus.ts), however focus arrived, as on
// classic macOS; the border does not change. An invalid field keeps its danger border under the
// ring (the ring's colour when invalid is a choice put to the owner: `invalidRing`). Text is the solid ink (fields are opaque surfaces), the placeholder tertiary, selected
// text the accent at 35%. A field with `onCancel` keeps Escape; without, Escape goes on to the
// window (a dialog's Cancel, as on macOS).
import { useState, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { x, type Icon as IconData } from "@rouge-kit/icons";
import { Icon, IconContext } from "./Icon.tsx";
import { useForced } from "./preview.tsx";
import { useMetrics, useControlSize, controlStyle, type ControlSize } from "./scale.ts";
import { strings } from "./strings.ts";
import { useInToolbar } from "./toolbar-context.ts";

const Field = tiwi.input`
  w-full min-w-0 shrink corner-continuous border
  bg-surface-2 border-line-0 text-primary-solid focus:ring-2 ring-focus-ring
  placeholder:text-placeholder selection:bg-selection
  disabled:opacity-disabled
  ${{
    variant: {
      base: "",
      light: "bg-fill-2 border-transparent focus:bg-surface-2",
    },
    invalid: "border-danger caret-danger",
    invalidRing: { accent: "", danger: "ring-danger/50" },
    // In a toolbar of an inactive window (toolbar-context.ts): the text dims to about half its
    // contrast, as measured (secondary ink); the fill stays.
    dim: "inactive:text-secondary-solid",
    $defaultVariants: { variant: "base" },
  }}
`;

export interface TextInputProps {
  /** Required: the field's accessible name (visible labels are the caller's). */
  label: string;
  value?: string;
  defaultValue?: string;
  placeholder?: string;
  onChange?: (text: string) => void;
  /** Return in the field. */
  onSubmit?: (text: string) => void;
  /** Escape in the field; it then stops there. Without it, Escape goes on (a dialog's Cancel). */
  onCancel?: () => void;
  /** `light`: a fill-2 field with no edge, turning surface-2 while focused (in toolbars). */
  variant?: "base" | "light";
  /** The control scale (scale.ts). */
  size?: ControlSize;
  invalid?: boolean;
  disabled?: boolean;
  secure?: boolean;
  autoFocus?: boolean;
  /** An icon inside the field, before the text (a search glass). */
  leading?: IconData;
  /** A control or icon inside the field, after the text. */
  trailing?: ReactNode;
  /** A clear button inside the field, after the text: shown only while there is text, pressed
   *  with the pointer only (not a Tab stop, as on macOS; Escape or Command-A and Delete clear
   *  from the keyboard). Clearing calls `onChange("")`. */
  clearable?: boolean;
  /** The clear button's announced name (strings.ts holds the English default). */
  clearLabel?: string;
  /** Escape clears the field (a search field), then `onCancel` runs; Escape stays in the field. */
  clearOnCancel?: boolean;
  /** Previews only: show the field focused. */
  forceState?: ("focus")[];
  /** Pending the owner's choice (canvas: "Text input: invalid and focused"): the ring's colour
   *  on an invalid field. Default: the accent, as on every control. */
  invalidRing?: "accent" | "danger";
  testID?: string;
}

const Slot = tiwi.view`
  absolute top-0 bottom-0 flex flex-row items-center
  ${{ side: { leading: "inset-s-2 text-tertiary", trailing: "inset-e-1" }, off: "opacity-disabled" }}
`;
// The clear accessory (ours): a fill-4 disc the size of the scale's icon with an 8 pt cross,
// in a hit area the field's height square.
const Clear = tiwi.view`flex items-center justify-center`;
const ClearDisc = tiwi.view`flex items-center justify-center rounded-full bg-fill-4 text-secondary`;

// Side padding from the scale; vertical padding centres the line in the field, inside its
// 1 pt border (borders take room in layout, as in CSS).
function fieldStyle(m: ReturnType<typeof useMetrics>, lead: boolean, trail: boolean) {
  // The text is lowered where the scale says (`lower`, scale.ts), as a label is.
  const pad = (m.height - 2 - m.line) / 2, lower = m.lower ?? 0;
  const s = controlStyle(m, { gap: false });
  return { ...s, pt: pad + lower, pb: pad - lower, pl: lead ? m.pad + m.icon + m.gap : m.pad, pr: trail ? m.height : m.pad };
}

export function TextInput({ label, value, defaultValue, placeholder, onChange, onSubmit, onCancel, variant, size: sizeGiven, invalid, invalidRing = "accent", disabled, secure, autoFocus, leading, trailing, clearable, clearLabel, clearOnCancel, forceState, testID }: TextInputProps) {
  const forced = useForced(forceState);
  const dim = useInToolbar();
  const m = useMetrics(useControlSize(sizeGiven));
  // With a clear button the field's text is known here, so the button can hide when it is empty.
  const [own, setOwn] = useState(defaultValue ?? "");
  const text = value ?? own;
  const change = (t: string) => { if (value === undefined) setOwn(t); onChange?.(t); };
  if (clearable && !trailing && text !== "" && !disabled) {
    trailing = (
      <Clear role="button" aria-label={clearLabel ?? strings.clear} focusable={false} onPress={() => change("")} style={{ w: m.height - 4, h: m.height - 4 }} testID={testID && `${testID}-clear`}>
        <ClearDisc style={{ w: m.icon, h: m.icon }}><Icon icon={x} size={8} stroke={3} /></ClearDisc>
      </Clear>
    );
  }
  const reserve = !!trailing || !!clearable;
  const field = (
    <Field
      $variant={variant}
      $dim={dim}
      $invalid={invalid}
      $invalidRing={invalid ? invalidRing : "accent"}
      style={fieldStyle(m, !!leading, reserve)}
      role="textbox"
      aria-label={label}
      aria-invalid={invalid}
      value={clearable ? text : value}
      defaultValue={clearable ? undefined : defaultValue}
      placeholder={placeholder}
      onChangeText={clearable ? change : onChange}
      onSubmit={onSubmit}
      keys={onCancel || clearOnCancel ? ["Escape"] : undefined}
      onKeyDown={(e) => { if (e.key !== "Escape") return; if (clearOnCancel && text !== "") change(""); onCancel?.(); }}
      disabled={disabled}
      secure={secure}
      autoFocus={autoFocus}
      forceState={forced.forceState}
      testID={testID}
    />
  );
  // The field is always the wrapper's first child, whatever the accessories: adding or removing a
  // wrapper when an accessory comes or goes (the clear button with the first character typed, an
  // icon an app toggles) would remount the input and drop its focus and selection.
  const icon = m.icon;
  return (
    <view className="w-full min-w-0 shrink">
      {field}
      <IconContext.Provider value={{ size: icon, stroke: 1.75 }}>
        {leading ? (
          <Slot $side="leading" $off={disabled} style={{ abs: [m.pad, 0, null, 0] }}>
            <Icon icon={leading} />
          </Slot>
        ) : null}
        {/* The slot fades with the field; a control in it should also be given `disabled`. */}
        {trailing ? <Slot $side="trailing" $off={disabled}>{trailing}</Slot> : null}
      </IconContext.Provider>
    </view>
  );
}

const Area = tiwi.input`
  w-full min-w-0 shrink corner-continuous border py-1.5
  bg-surface-2 border-line-0 text-primary-solid focus:ring-2 ring-focus-ring
  placeholder:text-placeholder selection:bg-selection disabled:opacity-disabled
  ${{ invalid: "border-danger caret-danger" }}
`;

export interface TextAreaProps extends Omit<TextInputProps, "leading" | "trailing" | "clearable" | "clearLabel" | "size" | "variant" | "secure" | "invalidRing"> {
  /** The control scale's text size (scale.ts); the area's height follows its lines. */
  size?: ControlSize;
  /** Height bounds in lines; between them it grows with its content, then scrolls. Default 3 and
   *  16; with `grow`, 1 and 5. */
  minLines?: number;
  maxLines?: number;
  /** The growing form (a message's compose field): at one line exactly as tall as a text input
   *  of the same size, with its padding, then a line taller for each line of text up to
   *  `maxLines`, where it scrolls inside. */
  grow?: boolean;
  /** Return calls `onSubmit`; Shift+Return or Option+Return starts a new line (a compose
   *  field). Without it Return starts a line and Command+Return submits. */
  returnSubmits?: boolean;
}

export function TextArea({ label, value, defaultValue, placeholder, onChange, onSubmit, onCancel, size = "regular", grow, minLines = grow ? 1 : 3, maxLines = grow ? 5 : 16, returnSubmits, invalid, disabled, autoFocus, forceState, testID }: TextAreaProps) {
  const forced = useForced(forceState);
  const m = useMetrics(size);
  const line = m.line;
  // The space around the lines, hairlines included: the box form's 6 pt above and below; the
  // growing form's makes one line as tall as a text input, its text where a text input puts it
  // (fieldStyle: the same padding inside the hairlines, lowered where the scale says).
  const around = grow ? m.height - line : 14;
  const pad = (m.height - 2 - line) / 2, lower = m.lower ?? 0;
  return (
    <Area
      $invalid={invalid}
      aria-invalid={invalid}
      multiline
      returnSubmits={returnSubmits}
      role="textbox"
      aria-label={label}
      value={value}
      defaultValue={defaultValue}
      placeholder={placeholder}
      onChangeText={onChange}
      onSubmit={onSubmit}
      keys={onCancel ? ["Escape"] : undefined}
      onKeyDown={(e) => { if (e.key === "Escape") onCancel?.(); }}
      disabled={disabled}
      autoFocus={autoFocus}
      forceState={forced.forceState}
      testID={testID}
      style={{ radius: m.radius, size: m.text, lh: m.line, pl: m.pad, pr: m.pad, pt: grow ? pad + lower : 6, pb: grow ? pad - lower : 6, min_h: minLines * line + around, max_h: maxLines * line + around }}
    />
  );
}

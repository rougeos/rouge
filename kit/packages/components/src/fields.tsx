// TextInput and TextArea (components.md, sections 7 and 8).
//
// Fields show focus by their border (line-0 to line-2; a multi-line frame to line-3), never by a
// ring. Text is the solid ink (fields are opaque surfaces), the placeholder tertiary, selected
// text the accent at 35%. Escape in a field stops at the field.
import type { ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Icon as IconData } from "@rouge-kit/icons";
import { Icon, IconContext } from "./Icon.tsx";
import { useForced } from "./preview.tsx";

const Field = tiwi.input`
  w-full min-w-0 rounded-lg corner-continuous border
  bg-surface-2 border-line-0 text-primary-solid focus:border-line-2
  placeholder:text-tertiary selection:bg-selection
  disabled:opacity-disabled
  ${{
    variant: {
      base: "",
      primary: "caret-accent",
      light: "bg-fill-2 border-transparent text-primary focus:bg-surface-2 focus:border-line-2",
    },
    invalid: "border-danger focus:border-danger caret-danger",
    size: {
      // The renderer sets a field's text about 1 pt higher in its line than a text element's
      // (measured: test/checks.mjs), so the padding puts 1 pt more above than below.
      regular: "h-6.5 px-2 text-xs pt-[4px] pb-[2px]",
      large: "h-7 px-2 text-xs pt-[5px] pb-[3px]",
      extraLarge: "h-8 px-2 text-sm pt-[6.5px] pb-[3.5px]",
    },
    lead: "pl-7",
    trail: "pr-7",
    $defaultVariants: { variant: "base", size: "regular" },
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
  /** Escape in the field (it stops there either way). */
  onCancel?: () => void;
  variant?: "base" | "primary" | "light";
  size?: "regular" | "large" | "extraLarge";
  invalid?: boolean;
  disabled?: boolean;
  secure?: boolean;
  autoFocus?: boolean;
  /** An icon inside the field, before the text (a search glass). */
  leading?: IconData;
  /** A control or icon inside the field, after the text (a clear button). */
  trailing?: ReactNode;
  /** Previews only: show the field focused. */
  forceState?: ("focus")[];
  testID?: string;
}

const Slot = tiwi.view`
  absolute top-0 bottom-0 flex flex-row items-center
  ${{ side: { leading: "left-2 text-tertiary", trailing: "right-0.75" }, off: "opacity-40" }}
`;

export function TextInput({ label, value, defaultValue, placeholder, onChange, onSubmit, onCancel, variant, size = "regular", invalid, disabled, secure, autoFocus, leading, trailing, forceState, testID }: TextInputProps) {
  const forced = useForced(forceState);
  const field = (
    <Field
      $variant={variant}
      $size={size}
      $invalid={invalid}
      $lead={!!leading}
      $trail={!!trailing}
      role="textbox"
      aria-label={label}
      aria-invalid={invalid}
      value={value}
      defaultValue={defaultValue}
      placeholder={placeholder}
      onChangeText={onChange}
      onSubmit={onSubmit}
      keys={["Escape"]}
      onKeyDown={(e) => { if (e.key === "Escape") onCancel?.(); }}
      disabled={disabled}
      secure={secure}
      autoFocus={autoFocus}
      forceState={forced.forceState}
      testID={testID}
    />
  );
  if (!leading && !trailing) return field;
  const icon = size === "extraLarge" ? 16 : 14;
  return (
    <view className="w-full min-w-0">
      {field}
      <IconContext.Provider value={{ size: icon, stroke: 1.75 }}>
        {leading ? (
          <Slot $side="leading" $off={disabled}>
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
  w-full min-w-0 rounded-lg corner-continuous border px-2 py-1.5 pr-2
  bg-surface-2 border-line-0 text-primary-solid focus:border-line-3
  placeholder:text-tertiary selection:bg-selection disabled:opacity-disabled
  ${{
    variant: { base: "", primary: "caret-accent" },
    size: { regular: "text-xs", large: "text-sm" },
    $defaultVariants: { variant: "base", size: "large" },
  }}
`;

export interface TextAreaProps extends Omit<TextInputProps, "leading" | "trailing" | "size" | "variant" | "secure" | "invalid"> {
  variant?: "base" | "primary";
  size?: "regular" | "large";
  /** Height bounds in lines; between them it grows with its content, then scrolls. Default 1 and 16. */
  minLines?: number;
  maxLines?: number;
}

export function TextArea({ label, value, defaultValue, placeholder, onChange, onSubmit, onCancel, variant, size = "large", minLines = 3, maxLines = 16, disabled, autoFocus, forceState, testID }: TextAreaProps) {
  const forced = useForced(forceState);
  const line = size === "large" ? 20 : 18;
  return (
    <Area
      $variant={variant}
      $size={size}
      multiline
      role="textbox"
      aria-label={label}
      value={value}
      defaultValue={defaultValue}
      placeholder={placeholder}
      onChangeText={onChange}
      onSubmit={onSubmit}
      keys={["Escape"]}
      onKeyDown={(e) => { if (e.key === "Escape") onCancel?.(); }}
      disabled={disabled}
      autoFocus={autoFocus}
      forceState={forced.forceState}
      testID={testID}
      style={{ min_h: minLines * line + 14, max_h: maxLines * line + 14 }}
    />
  );
}

// TextInput (components.md, section 7).
//
// Fields show focus with the same ring as every control (focus.ts), however focus arrived, as on
// classic macOS; the border does not change. A value that cannot be used turns the border and the ring
// to danger, and its reason stands under the field that has the keyboard (`error`, useFieldError.ts). Text
// is the solid ink (fields are opaque surfaces), the placeholder the second gray, selected text the accent at
// 35%. A field with `onCancel` keeps Escape; without, Escape goes on to the window (a dialog's
// Cancel, as on macOS).
//
// `row` is the value of a settings row, typed where it stands (sectionRow.tsx; T2787): no box, no
// fill and no ring in any state, its text and hint ending where a row's value ends. It takes the
// row's room after the label, at the row's height, so a click there puts the caret in it. The caret,
// the hint and, on the first focus by Tab, the whole value selected show where typing goes. A value
// that cannot be used is in the danger color.
import { useRef, useState, type FC, type ReactNode } from "react";
import { useViewSize, type HostNode, type Password } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { x, type Icon as IconData } from "@rouge-kit/icons";
import { Icon, IconContext } from "./icon.tsx";
import { useForced } from "./preview.tsx";
import { useMetrics, useControlSize, controlStyle, fieldInset, type ControlSize } from "./scale.ts";
import { useOnMaterial } from "./material-context.ts";
import { useInToolbar } from "./toolbar-context.ts";
import { FieldReason } from "./fieldReason.tsx";
import { useFieldError } from "./useFieldError.ts";
import { t, type Text } from "@rouge-kit/intl";

//
// Constants.
//

const BORDER = 1;
/** A section row's least height (sectionRow.tsx, `min-h-10`), which a `row` field fills. */
const ROW = 40;

//
// Props.
//

export interface TextInputProps {
  /** Required: the field's accessible name (visible labels are the caller's). */
  readonly label: Text;
  readonly value?: string;
  readonly defaultValue?: string;
  readonly placeholder?: Text;
  /** `light`: a fill-2 field with no edge, turning surface-2 while focused (in toolbars). `row`:
   *  bare, ending at the end of a `SectionRow`, as its child; for one line of text, without
   *  `leading`, `trailing`, `isClearable` or `isSecure` (not yet for a secret). */
  readonly variant?: "base" | "light" | "row";
  /** The control scale (scale.ts). */
  readonly size?: ControlSize;
  /** Why the value cannot be used: "Enter an address with an @." The field turns red, and the reason is
   *  drawn under it while it has the keyboard, over what is below; nothing moves. It stays as long as
   *  the app gives it: take it away in `onChange`. */
  readonly error?: Text;
  /** The red look alone, for a field whose reason the app draws itself in a place that is always there
   *  (the locked screen's password). Everything else gives `error`. */
  readonly isInvalid?: boolean;
  readonly isDisabled?: boolean;
  /** Dots in the place of the text, which `onChange` still gives. A password that the app does not
   *  need itself is asked for with `PasswordInput`, which gives it to nobody. */
  readonly isSecure?: boolean;
  /** `PasswordInput`'s: the password the field asks for. */
  readonly password?: Password;
  /** `PasswordInput`'s: the field draws its letters. */
  readonly isRevealed?: boolean;
  /** What the field does with misspelled words, with the platform's spell checker (D216):
   *  nothing (`off`), mark them (`check`, the default), or also correct a typing slip when the
   *  correction is near certain (`correct`, for a one-line field of prose such as a subject).
   *  Until the correcting rule exists, `correct` marks exactly as `check` does. A field of one
   *  token (an email address, a URL, a user name, a code) passes `off`. A secure field does
   *  nothing, whatever it is given. */
  readonly spelling?: "off" | "check" | "correct";
  /** A part of the text the field selects before it first takes the focus: a rename field shows
   *  "Book list.txt" with "Book list" selected (`{ start: 0, end: name.lastIndexOf(".") }`), so
   *  that typing replaces the name and keeps ".txt". Offsets index the string as JavaScript does
   *  (UTF-16 code units); they are clamped to the text and widened to whole characters as a
   *  person sees them (an emoji sequence, a letter with its accent). It is spent at that first
   *  focus: focus by code, Tab or `shouldAutoFocus` shows it, a click places its own caret, and
   *  nothing later sets it again (a render, a new object, a new `value`). */
  readonly initialSelection?: { readonly start: number; readonly end: number };
  /** The field takes the keyboard focus as it appears: in the window's first frame, or mounted
   *  later (once its data has loaded). Only the first field in tree order that asks takes it,
   *  and only when nothing in the window has the focus (what the same change removes does not
   *  count) and the change moves none. A field
   *  inside an `ignoresAutoFocus` container never takes it this way (the canvas's stage: an
   *  entry is a preview). In a dialog, it is the field the dialog focuses as it opens. */
  readonly shouldAutoFocus?: boolean;
  /** An icon inside the field, before the text (a search glass). */
  readonly leading?: IconData;
  /** A control or icon inside the field, after the text. */
  readonly trailing?: ReactNode;
  /** A clear button inside the field, after the text: shown only while there is text, pressed
   *  with the pointer only (not a Tab stop, as on macOS; Escape or Command-A and Delete clear
   *  from the keyboard). Clearing calls `onChange("")`. */
  readonly isClearable?: boolean;
  /** The clear button's announced name. Default: "Clear". */
  readonly clearLabel?: Text;
  /** Escape clears the field (a search field), then `onCancel` runs; Escape stays in the field. */
  readonly shouldClearOnCancel?: boolean;
  /** Show the field focused: previews, and the locked screen's, which has no keyboard (T2218). */
  readonly forceState?: ("focus")[];
  readonly testID?: string;
  readonly onChange?: (text: string) => void;
  /** Return in the field. */
  readonly onSubmit?: (text: string) => void;
  /** Escape in the field; it then stops there. Without it, Escape goes on (a dialog's Cancel). */
  readonly onCancel?: () => void;
  /** Left or Right while the field is empty, for a field that also moves between items around it
   *  (the lock screen's people, T205); with text, the keys move the caret as usual. Needs a
   *  controlled `value` or `isClearable`, so that the field knows it is empty. */
  readonly onEmptyArrow?: (key: "ArrowLeft" | "ArrowRight") => void;
}

//
// Style.
//

// The field is always the layout's first child, whatever the accessories: adding or removing a
// wrapper when an accessory comes or goes (the clear button with the first character typed, an
// icon an app toggles) would remount the input and drop its focus and selection.
const Layout = tiwi.view`
  min-w-0
  shrink

  ${{
    fill: {
      line: "w-full",
      // The room beside a row's label. The row's padding is inside the field, so that a click
      // there is the field's too.
      row: `
        flex-1
        min-w-2/5
        -my-1.5
      `,
    },
  }}
`;

const Field = tiwi.input`
  w-full
  min-w-0
  shrink
  corner-continuous
  border

  bg-surface-2
  border-line-0
  text-primary-solid
  focus:ring-2
  ring-focus-ring

  placeholder:text-secondary
  selection:bg-selection

  disabled:opacity-disabled

  ${{
    variant: {
      base: "",
      light: `
        bg-fill-2
        border-transparent
        focus:bg-surface-2
      `,
    },
    invalid: `
      border-danger
      ring-danger/50
      caret-danger
    `,
    // In a toolbar of an inactive window (toolbar-context.ts): the text dims to about half its
    // contrast, as measured (secondary ink); the fill stays. The translucent one, as the
    // placeholder's: on the search field's fill the solid twin is fainter than it.
    dim: {
      chrome: "inactive:text-secondary",
      material: "inactive:text-secondary-material",
    },
    // The light field on a window's material (material-context.ts), where its fill is see-through.
    material: "placeholder:text-secondary-material",
    $defaultVariants: { variant: "base" },
  }}
`;

// A `row` field: the text alone. A class list of its own, since a ring or a border written in the
// other's could only be taken away by one more variant, and a ring is one value.
const RowField = tiwi.input`
  w-full
  min-w-0
  outline-none

  bg-transparent
  text-primary-solid
  text-end

  placeholder:text-secondary
  selection:bg-selection

  disabled:opacity-disabled

  ${{
    // It has no edge to turn red.
    refused: `
      text-danger
      caret-danger
    `,
    // A line longer than the field rests at its start, faded at its end.
    cut: "text-start",
    faded: "edge-fade-e-6",
  }}
`;

// The placeholder's width, for a field whose width comes from its content (T189): the field
// measures its text alone, so an empty one had no width but its padding. This copy of the
// placeholder, in the field's font and padding, is as tall as nothing and never seen; the layout
// is at least as wide as it, and the field fills the layout. It stays when text is typed, so
// that the field does not jump narrower with the first character.
const PlaceholderWidth = tiwi.text`
  h-0
  overflow-hidden
  opacity-0
`;

// A `row` field's line, measured on its own: whether the field has room for it.
const Ruler = tiwi.view`
  absolute
  flex
  flex-row
  w-[4000px]
  h-0
  overflow-hidden
  opacity-0
`;

const Measure = tiwi.text`
  shrink-0
`;

const Slot = tiwi.view`
  absolute
  top-0
  bottom-0
  flex
  flex-row
  items-center

  ${{
    side: {
      leading: `
        inset-s-2
        text-secondary
      `,
      trailing: "inset-e-1",
    },
    material: "text-secondary-material",
    off: "opacity-disabled",
  }}
`;

// The clear accessory (ours): a fill-4 disc the size of the scale's icon with an 8 pt cross,
// in a hit area the field's height square.
const Clear = tiwi.view`
  flex
  items-center
  justify-center
`;

const ClearDisc = tiwi.view`
  flex
  items-center
  justify-center
  rounded-full
  bg-fill-4
  text-secondary
`;

//
// Component.
//

// The text stands the scale's side padding from the field's edge, as a button's label does, so
// its padding is that less the 1 pt border (borders take room in layout, as in CSS; T454).
// Vertical padding centres the line in the field, inside the border. The line is the size's (`line`, the
// font's own: as tall as the caret and the selection's highlight); centred, the baseline stays
// where a label's line would put it.
function fieldStyle(m: ReturnType<typeof useMetrics>, hasLeading: boolean, hasTrailing: boolean) {
  // The text is lowered where the scale says (`lower`, scale.ts), as a label is.
  const s = controlStyle(m, { gap: false });
  const side = m.pad - BORDER;
  return { ...s, lh: m.line, ...fieldInset(m), pl: hasLeading ? side + m.icon + m.gap : side, pr: hasTrailing ? m.height : side };
}

// A row's field: as tall as the row, its line centred, with no padding at its sides.
function rowStyle(m: ReturnType<typeof useMetrics>) {
  const pad = (ROW - m.line) / 2;
  return { h: ROW, size: m.text, lh: m.line, pt: pad + m.lower, pb: pad - m.lower, pl: 0, pr: 0 };
}

// The keys the field takes before its own editing: Escape for a cancel, the arrows while empty.
function keysOf(hasCancel: boolean, hasArrows: boolean): string[] | undefined {
  const keys = [...(hasCancel ? ["Escape"] : []), ...(hasArrows ? ["ArrowLeft", "ArrowRight"] : [])];
  return keys.length > 0 ? keys : undefined;
}

export const TextInput: FC<TextInputProps> = props => {
  const { label, value, defaultValue, placeholder, variant, size: sizeGiven, error, isInvalid = error !== undefined, isDisabled, isSecure, password, isRevealed, spelling = "check", initialSelection, shouldAutoFocus, leading, trailing: trailingGiven, isClearable, clearLabel, shouldClearOnCancel, forceState, testID, onChange, onSubmit, onCancel, onEmptyArrow } = props;
  const forced = useForced(forceState);
  const isRow = variant === "row";
  const isInToolbar = useInToolbar();
  const hasMaterial = useOnMaterial() && variant === "light";
  const m = useMetrics(useControlSize(sizeGiven));
  const refusal = useFieldError(error, !!forced.forceState?.includes("focus"), testID);
  // With a clear button the field's text is known here, so the button can hide when it is empty.
  const [own, setOwn] = useState(defaultValue ?? "");
  const text = value ?? own;
  const change = (next: string) => { if (value === undefined) { setOwn(next); } onChange?.(next); };
  const room = useRef<HostNode>(null);
  const line = useRef<HostNode>(null);
  const roomWidth = useViewSize(room)?.width;
  const lineWidth = useViewSize(line)?.width;
  // The renderer draws a line longer than its end-aligned field with its start cut off, and the
  // caret out of sight there, so such a line is start-aligned.
  const isCut = isRow && roomWidth !== undefined && lineWidth !== undefined && lineWidth > roomWidth;
  const [isFocused, setIsFocused] = useState(false);
  const [hasBeenFocused, setHasBeenFocused] = useState(false);
  const trailing = isClearable && !trailingGiven && text !== "" && !isDisabled ? (
    <Clear role="button" aria-label={clearLabel ?? t`Clear`} focusable={false} onPress={() => change("")} style={{ w: m.height - 4, h: m.height - 4 }} testID={testID && `${testID}-clear`}>
      <ClearDisc style={{ w: m.icon, h: m.icon }}><Icon icon={x} size={8} stroke={3} /></ClearDisc>
    </Clear>
  ) : trailingGiven;

  const style = isRow ? rowStyle(m) : fieldStyle(m, !!leading, !!trailing || !!isClearable);
  // The field's side padding and its border, without its height.
  const placeholderWidthStyle = { size: m.text, lh: m.line, pl: style.pl + BORDER, pr: style.pr + BORDER };

  const Input = isRow ? RowField : Field;

  return (
    <Layout $fill={isRow ? "row" : "line"} ref={room}>
      <Input
        $variant={isRow ? undefined : variant}
        $dim={!isInToolbar ? undefined : hasMaterial ? "material" : "chrome"}
        $material={hasMaterial}
        $invalid={isInvalid}
        $refused={isRow && isInvalid}
        $cut={isCut}
        $faded={isCut && !isFocused && !forced.forceState?.includes("focus")}
        style={style}
        role="textbox"
        aria-label={label}
        aria-description={error}
        aria-invalid={isInvalid}
        value={isClearable ? text : value}
        defaultValue={isClearable ? undefined : defaultValue}
        placeholder={placeholder}
        onChangeText={isClearable || isRow ? change : onChange}
        onSubmit={onSubmit && (next => {
          onSubmit(next);
          refusal.sayAgain();
        })}
        onFocus={() => {
          setIsFocused(true);
          setHasBeenFocused(true);
          refusal.onFocus();
        }}
        onBlur={() => {
          setIsFocused(false);
          refusal.onBlur();
        }}
        keys={keysOf(!!onCancel || !!shouldClearOnCancel, !!onEmptyArrow && text === "")}
        onKeyDown={(e) => {
          if (e.key === "ArrowLeft" || e.key === "ArrowRight") {
            onEmptyArrow?.(e.key);
            return;
          }
          if (e.key !== "Escape") {
            return;
          }
          if (shouldClearOnCancel && text !== "") {
            change("");
          }
          onCancel?.();
        }}
        disabled={isDisabled}
        secure={isSecure}
        password={password}
        revealed={isRevealed}
        spelling={spelling}
        // The first Tab into a `row` field selects its whole value, as on macOS; a click places its caret.
        initialSelection={initialSelection ?? (isRow && !hasBeenFocused && text !== "" ? { start: 0, end: text.length } : undefined)}
        autoFocus={shouldAutoFocus}
        forceState={forced.forceState}
        testID={error === undefined ? testID : refusal.anchor}
      />
      {isRow ? (
        <Ruler role="none">
          <Measure ref={line} role="none" style={{ size: m.text, lh: m.line }}>{text === "" ? placeholder : text}</Measure>
        </Ruler>
      ) : placeholder ? (
        <PlaceholderWidth style={placeholderWidthStyle} role="none">{placeholder}</PlaceholderWidth>
      ) : undefined}
      <IconContext.Provider value={{ size: m.icon, stroke: 1.75 }}>
        {leading ? (
          <Slot $side="leading" $material={hasMaterial} $off={isDisabled} style={{ abs: [m.pad, 0, null, 0] }}>
            <Icon icon={leading} />
          </Slot>
        ) : undefined}
        {/* The slot fades with the field; a control in it should also be given `isDisabled`. */}
        {trailing ? <Slot $side="trailing" $off={isDisabled}>{trailing}</Slot> : undefined}
      </IconContext.Provider>
      {error !== undefined ? <FieldReason anchor={refusal.anchor} text={error} align={isRow ? "end" : "start"} metrics={m} said={refusal.said} isShown={refusal.isShown} /> : undefined}
    </Layout>
  );
};

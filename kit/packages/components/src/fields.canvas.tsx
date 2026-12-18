// Text fields and key shortcuts.
import { entry, variants } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { search } from "@rouge-kit/icons";
import { TextInput } from "./textInput.tsx";
import { TextArea } from "./textArea.tsx";
import { Button } from "./Button.tsx";
import { Shortcut } from "./shortcut.tsx";
import { Column } from "./column.tsx";
import { Text } from "./text.tsx";
import { Preview } from "./preview.tsx";

const states: Record<string, { forceState?: "focus"[]; isDisabled?: boolean; value?: string }> = {
  Empty: {},
  Filled: { value: "Quarterly report" },
  Focus: { forceState: ["focus"], value: "Quarterly report" },
  Disabled: { isDisabled: true, value: "Quarterly report" },
};

export const TextInputs = entry("Text input", () => (
  <Preview>
    {variants(
      {
        Base: { variant: "base" as const },
        Light: { variant: "light" as const },
        Invalid: { isInvalid: true },
        "Leading icon": { leading: search },
        "Clear button": { isClearable: true },
      },
      states,
      // A visible label above, as a form gives one; the placeholder is a hint, not the label.
      (row, s) => (
        <Column className="gap-1">
          <Text $tone="secondary">Title</Text>
          <TextInput label="Title" placeholder="Untitled report" {...row} {...s} />
        </Column>
      ),
      { columnWidth: 150 },
    )}
  </Preview>
), { group: "Components/Text input", size: "content" });

export const InputSizes = entry("Text input sizes, beside buttons", () => (
  <Preview>
    {variants(
      { Small: "small" as const, Regular: "regular" as const, Large: "large" as const },
      undefined,
      (size) => (
        <view className="flex flex-row items-center gap-2 w-[360px]">
          <TextInput label="Search" placeholder="Search" size={size} leading={search} />
          <Button size={size} variant="primary">Find</Button>
        </view>
      ),
      { columnWidth: 380 },
    )}
  </Preview>
), { group: "Components/Text input", size: "content" });

// The text caret (kit/docs/caret.md). A caret needs the field's own focus: a forced focus paints
// the ring only, and `shouldAutoFocus` applies in a dialog only, so the entry asks for a click; then the
// caret blinks as it does in an app. The first entry has a field of each size and a text area, so
// the caret's height against each text size can be compared; the second draws a field magnified
// eight times, where the round ends and the caret's reach above and below the text can be seen;
// the canvas's light and dark switch shows both appearances.
const CaretStage = tiwi.view`flex flex-col items-start gap-3 p-6`;
const CaretFields = tiwi.view`flex flex-row items-end gap-4`;
const CaretField = tiwi.view`w-[180px]`;
// The field is magnified about its centre; the box is the magnified size (88 × 8 by 24 × 8, plus
// room), so the field starts at the box's leading edge and fits a 1200 pt window beside the
// sidebar, with the caret at the end of "Caret" in view.
const Magnified = tiwi.view`flex flex-row items-center justify-center w-[704px] h-[200px] overflow-hidden`;
const Magnifier = tiwi.view`w-[88px] scale-800`;

export const TextCaret = entry("Text caret", () => (
  <CaretStage>
    <Text $tone="secondary">Click a field: 2 pt wide, round ends, in the accent; from the font's ascender above the baseline to its descender below it, as AppKit draws it (13 pt text: 13 above, 3 below); solid while typing, then fading out and in once a second</Text>
    <CaretFields>
      <CaretField><TextInput label="Title" size="small" defaultValue="Small, 12 pt" /></CaretField>
      <CaretField><TextInput label="Title" defaultValue="Regular, 13 pt" /></CaretField>
      <CaretField><TextInput label="Title" size="large" defaultValue="Large, 14 pt" /></CaretField>
      <CaretField><TextArea label="Notes" defaultValue={"A text area,\nand a line below"} /></CaretField>
    </CaretFields>
  </CaretStage>
), { group: "Components/Text input", size: "content" });

export const TextCaretMagnified = entry("Text caret, magnified", () => (
  <CaretStage>
    <Text $tone="secondary">The same field at eight times its size: click it</Text>
    <Magnified><Magnifier><TextInput label="Title" defaultValue="Caret" /></Magnifier></Magnified>
  </CaretStage>
), { group: "Components/Text input", size: "content" });

export const TextAreas = entry("Text area", () => (
  <Preview>
    <view className="flex flex-row gap-4">
      <view className="w-[260px]"><TextArea label="Message" placeholder="Write a message" /></view>
      <view className="w-[260px]"><TextArea label="Message" value={"Lines of text that wrap inside the field, to show its line height and its padding against the frame."} forceState={["focus"]} /></view>
      <view className="w-[200px]"><TextArea label="Notes" placeholder="Notes" isDisabled /></view>
      <view className="w-[200px]"><TextArea label="Notes" value="Not saved: too long." isInvalid /></view>
    </view>
  </Preview>
), { group: "Components/Text area", size: "content" });

const GrowNote = tiwi.text`text-xs text-tertiary whitespace-normal w-[1160px]`;
const GROWN = ["Two lines,", "the second after Shift+Return."].join("\n");
const FULL = ["One", "Two", "Three", "Four", "Five", "Six, past the fifth: it scrolls inside"].join("\n");

export const TextAreaGrowing = entry("Text area: growing", () => (
  <Preview>
    <Column className="gap-4">
    <GrowNote>The growing form, for a compose field. Ours: AppKit has no such control, and the Messages field was not measured. One line at rest, exactly as tall as a text input of the same size; a line taller for each line of text, up to five, then it scrolls inside. Return sends; Shift+Return or Option+Return starts a new line.</GrowNote>
    <view className="flex flex-row gap-4 items-end">
      <Column className="w-[220px] gap-2"><Text $tone="secondary">Text Input, for Its Height</Text><TextInput label="Message" placeholder="Message" /></Column>
      <Column className="w-[220px] gap-2"><Text $tone="secondary">One Line, at Rest</Text><TextArea isGrowing shouldReturnSubmit label="Message" placeholder="Message" /></Column>
      <Column className="w-[220px] gap-2"><Text $tone="secondary">Two Lines, Focused</Text><TextArea isGrowing shouldReturnSubmit label="Message" value={GROWN} forceState={["focus"]} /></Column>
      <Column className="w-[220px] gap-2"><Text $tone="secondary">At Five Lines, Scrolling</Text><TextArea isGrowing shouldReturnSubmit label="Message" value={FULL} /></Column>
      <Column className="w-[220px] gap-2"><Text $tone="secondary">Small</Text><TextArea isGrowing shouldReturnSubmit size="small" label="Message" value={GROWN} /></Column>
    </view>
    <view className="flex flex-row gap-4 items-end">
      {(["small", "regular", "large"] as const).map((s) => (
        <Column key={s} className="w-[220px] gap-2">
          <Text $tone="secondary">{`Beside a Text Input, ${s[0].toUpperCase()}${s.slice(1)}`}</Text>
          <view className="flex flex-row gap-2">
            <TextInput size={s} label="Pair" placeholder="Message" />
            <TextArea isGrowing size={s} label="Pair" placeholder="Message" />
          </view>
        </Column>
      ))}
    </view>
    </Column>
  </Preview>
), { group: "Components/Text area", size: "content" });

export const Shortcuts = entry("Keyboard shortcut", () => (
  <view className="flex flex-col gap-3">
    {variants(
      { "Mod+K": "Mod+K", "Mod+Shift+P": "Mod+Shift+P", "Alt+Enter": "Alt+Enter", "Two strokes": "Mod+K Mod+S" },
      { "Caps, macOS": { form: "caps" as const, platform: "mac" as const }, "Text, macOS": { form: "text" as const, platform: "mac" as const }, "Caps, other": { form: "caps" as const, platform: "other" as const }, "Text, other": { form: "text" as const, platform: "other" as const } },
      (sc, p) => <Shortcut shortcut={sc} {...p} />,
      { columnWidth: 130, labelWidth: 110 },
    )}
    <view className="flex flex-row items-center gap-1.5 mt-2">
      <Text>Command Palette</Text>
      <Shortcut shortcut="Mod+Shift+P" platform="mac" />
    </view>
  </view>
), { group: "Components/Keyboard shortcut", size: "content" });

// Text fields and key shortcuts.
import { useEffect } from "react";
import { entry, setAutocorrectStandIn, setAutocorrectVariant, setKnobs, useKnobs, variants, type AutocorrectVariant } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { search } from "@rouge-kit/icons";
import { TextInput, type TextInputProps } from "./textInput.tsx";
import { TextArea } from "./textArea.tsx";
import { SearchField } from "./searchField.tsx";
import { Switch } from "./switch.tsx";
import { SegmentedControl } from "./segmentedControl.tsx";
import { Button } from "./button.tsx";
import { Shortcut, type ShortcutProps } from "./shortcut.tsx";
import { Column } from "./column.tsx";
import { Text } from "./text.tsx";
import { Preview } from "./preview.tsx";
import { CONTROL_SIZES, SCALE } from "./scale.ts";


//
// Constants.
//

const states: Record<string, { forceState?: "focus"[]; isDisabled?: boolean; value?: string }> = {
  Empty: {},
  Filled: { value: "Quarterly report" },
  Focus: { forceState: ["focus"], value: "Quarterly report" },
  Disabled: { isDisabled: true, value: "Quarterly report" },
};

const INPUTS: Record<string, Partial<TextInputProps>> = {
  Base: { variant: "base" },
  Light: { variant: "light" },
  Invalid: { isInvalid: true },
  "Leading icon": { leading: search },
  "Clear button": { isClearable: true },
};

const FORMS: Record<string, Pick<ShortcutProps, "form" | "platform">> = {
  "Caps, macOS": { form: "caps", platform: "mac" },
  "Text, macOS": { form: "text", platform: "mac" },
  "Caps, other": { form: "caps", platform: "other" },
  "Text, other": { form: "text", platform: "other" },
};

// The rule's forms the owner chooses between (T343): a dev setting for the whole process.
const AUTOCORRECT_VARIANTS: { value: AutocorrectVariant; label: string }[] = [
  { value: "measured", label: "As Measured" },
  { value: "common-slips", label: "Common Slips Too" },
  { value: "common-typos", label: "Common Typos Too" },
];

const GROWN = ["Two lines,", "the second after Shift+Return."].join("\n");
const FULL = ["One", "Two", "Three", "Four", "Five", "Six, past the fifth: it scrolls inside"].join("\n");
// Four lines, the third blank, for a selection over several lines.
const COMPARED = ["Click, then Command-A:", "a selection over lines", "", "and a last line"].join("\n");
// The cases of a selection over several lines (T207), each with what to do to see it.
const SELECTIONS: { readonly title: string; readonly hint: string; readonly text: string }[] = [
  { title: "Three Lines", hint: "Click the first line, Shift-click the last", text: "Click in this line, then\nShift-click in the line\nbelow, before its end" },
  { title: "A Blank Line", hint: "Command-A", text: "A first line,\n\nand a third line" },
  { title: "Within One Line", hint: "Double-click a word", text: "A word in one line" },
  { title: "Right to Left", hint: "Command-A", text: "\u05e9\u05d5\u05e8\u05d4 \u05e8\u05d0\u05e9\u05d5\u05e0\u05d4 \u05d0\u05e8\u05d5\u05db\u05d4\n\u05e9\u05e0\u05d9\u05d9\u05d4\n\u05d5\u05e9\u05dc\u05d9\u05e9\u05d9\u05ea" },
  { title: "One Paragraph That Wraps", hint: "Command-A", text: "One paragraph with no line break, long enough to wrap onto three rows" },
  { title: "Ending in a Line Break", hint: "Command-A", text: "Two lines, and a line\nbreak after the second\n" },
  { title: "Two Lines That Do Not Meet: Two Shapes", hint: "Click before \u201cend\u201d, Shift-click the end below", text: "Click before the word end\nShift-click here" },
];

//
// Style.
//

const Labeled = tiwi(Column)`
  gap-1
`;

const SizeRow = tiwi.view`
  flex
  flex-row
  items-center
  gap-2
  w-[360px]
`;

// The text caret (kit/docs/caret.md). A caret needs the field's own focus: a forced focus paints
// the ring only, and `shouldAutoFocus` applies in a dialog only, so the entry asks for a click; then the
// caret blinks as it does in an app. The first entry has a field of each size and a text area, so
// the caret's height against each text size can be compared; the second draws a field magnified
// eight times, where the round ends and the caret's reach above and below the text can be seen;
// the canvas's light and dark switch shows both appearances.
const CaretStage = tiwi.view`
  flex
  flex-col
  items-start
  gap-3
  p-6
`;

const CaretFields = tiwi.view`
  flex
  flex-row
  items-end
  gap-4
`;

const CaretField = tiwi.view`
  w-[180px]
`;

// The field is magnified about its centre; the box is the magnified size (88 × 8 by 24 × 8, plus
// room), so the field starts at the box's leading edge and fits a 1200 pt window beside the
// sidebar, with the caret at the end of "Caret" in view.
const Magnified = tiwi.view`
  flex
  flex-row
  items-center
  justify-center
  w-[704px]
  h-[200px]
  overflow-hidden
`;

const Magnifier = tiwi.view`
  w-[88px]
  scale-800
`;

const Areas = tiwi.view`
  flex
  flex-row
  gap-4
`;

const WideArea = tiwi.view`
  w-[260px]
`;

const NarrowArea = tiwi.view`
  w-[200px]
`;

const GrowNote = tiwi.text`
  text-xs
  text-tertiary
  whitespace-normal
  w-[1160px]
`;

const GrowStack = tiwi(Column)`
  gap-4
`;

const GrowRow = tiwi.view`
  flex
  flex-row
  gap-4
  items-end
`;

const GrowCell = tiwi(Column)`
  w-[220px]
  gap-2
`;

// The text area as it was before T207, for the comparison only: the same look, on the control's
// line (13 pt text on 18) instead of a field's (13 on 16). Its size comes from the entry.
const AreaBefore = tiwi.input`
  w-full
  min-w-0
  corner-continuous
  border

  bg-surface-2
  border-line-0
  text-primary-solid
  focus:ring-2
  ring-focus-ring
  selection:bg-selection
`;

const CompareRow = tiwi.view`
  flex
  flex-row
  items-start
  gap-4
`;

const CompareCell = tiwi(Column)`
  w-[240px]
  gap-2
`;

// Three cases a row.
const SelectionRow = tiwi.view`
  flex
  flex-row
  flex-wrap
  gap-4
  w-[752px]
`;

const SelectionCell = tiwi(Column)`
  w-[240px]
  gap-1
`;

const SelectionHint = tiwi.text`
  text-xs
  text-tertiary
  whitespace-normal
  mb-1
`;

// A text area at three times its size, about its centre: the corners and the joins can be seen.
const AreaMagnified = tiwi.view`
  flex
  flex-row
  items-center
  justify-center
  w-[704px]
  h-[200px]
  overflow-hidden
`;

const AreaMagnifier = tiwi.view`
  w-[200px]
  scale-300
`;

// Spelling (T317): the switch, then a row of the fields it turns on and off, then a row of the
// kinds that are never checked.
const SpellingStack = tiwi(Column)`
  gap-4
`;

// The switch with its label, as wide as a field rather than the whole entry.
const SpellingSwitch = tiwi.view`
  w-[260px]
`;

// The autocorrect entry's choice of the rule's form: three labels side by side.
const VariantChoice = tiwi.view`
  w-[440px]
`;

const SpellingRow = tiwi.view`
  flex
  flex-row
  items-start
  gap-4
`;

const SpellingCell = tiwi(Column)`
  w-[260px]
  gap-1
`;

const Pair = tiwi.view`
  flex
  flex-row
  gap-2
`;

const ShortcutStack = tiwi.view`
  flex
  flex-col
  gap-3
`;

const PaletteRow = tiwi.view`
  flex
  flex-row
  items-center
  gap-1.5
  mt-2
`;

//
// Entries.
//

export const TextInputs = entry("Text input", () => (
  <Preview>
    {variants(
      INPUTS,
      states,
      // A visible label above, as a form gives one; the placeholder is a hint, not the label.
      (row, s) => (
        <Labeled>
          <Text $tone="secondary">Title</Text>
          <TextInput label="Title" placeholder="Untitled report" variant={row.variant} isInvalid={row.isInvalid} leading={row.leading} isClearable={row.isClearable} forceState={s.forceState} isDisabled={s.isDisabled} value={s.value} />
        </Labeled>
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
        <SizeRow>
          <TextInput label="Search" placeholder="Search" size={size} spelling="off" leading={search} />
          <Button size={size} variant="primary">Find</Button>
        </SizeRow>
      ),
      { columnWidth: 380 },
    )}
  </Preview>
), { group: "Components/Text input", size: "content" });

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
    <Areas>
      <WideArea><TextArea label="Message" placeholder="Write a message" /></WideArea>
      <WideArea><TextArea label="Message" value={"Lines of text that wrap inside the field, to show its line height and its padding against the frame."} forceState={["focus"]} /></WideArea>
      <NarrowArea><TextArea label="Notes" placeholder="Notes" isDisabled /></NarrowArea>
      <NarrowArea><TextArea label="Notes" value="Not saved: too long." isInvalid /></NarrowArea>
    </Areas>
  </Preview>
), { group: "Components/Text area", size: "content" });

export const TextAreaGrowing = entry("Text area: growing", () => (
  <Preview>
    <GrowStack>
    <GrowNote>The growing form, for a compose field. Ours: AppKit has no such control, and the Messages field was not measured. One line at rest, exactly as tall as a text input of the same size; a line taller for each line of text, up to five, then it scrolls inside. Return sends; Shift+Return or Option+Return starts a new line.</GrowNote>
    <GrowRow>
      <GrowCell><Text $tone="secondary">Text Input, for Its Height</Text><TextInput label="Message" placeholder="Message" /></GrowCell>
      <GrowCell><Text $tone="secondary">One Line, at Rest</Text><TextArea isGrowing shouldReturnSubmit label="Message" placeholder="Message" /></GrowCell>
      <GrowCell><Text $tone="secondary">Two Lines, Focused</Text><TextArea isGrowing shouldReturnSubmit label="Message" value={GROWN} forceState={["focus"]} /></GrowCell>
      <GrowCell><Text $tone="secondary">At Five Lines, Scrolling</Text><TextArea isGrowing shouldReturnSubmit label="Message" value={FULL} /></GrowCell>
      <GrowCell><Text $tone="secondary">Small</Text><TextArea isGrowing shouldReturnSubmit size="small" label="Message" value={GROWN} /></GrowCell>
    </GrowRow>
    <GrowRow>
      {(["small", "regular", "large"] as const).map((s) => (
        <GrowCell key={s}>
          <Text $tone="secondary">{`Beside a Text Input, ${s[0].toUpperCase()}${s.slice(1)}`}</Text>
          <Pair>
            <TextInput size={s} label="Pair" placeholder="Message" />
            <TextArea isGrowing size={s} label="Pair" placeholder="Message" />
          </Pair>
        </GrowCell>
      ))}
    </GrowRow>
    </GrowStack>
  </Preview>
), { group: "Components/Text area", size: "content" });

// The lines a text area had before T207 and D98, for the comparison below.
const EARLIER_LINE: Record<(typeof CONTROL_SIZES)[number], number> = { small: 16, regular: 18, large: 20 };

export const TextAreaLine = entry("Text area: line height, before and now", () => (
  <Preview>
    <GrowStack>
      <GrowNote>A text field's line is now the font's own (12 pt text on 15, 13 on 16, 14 on 17), as on macOS at the same text size. The caret and each line's selection highlight are the line box, on both sides here, as macOS draws them, so the caret, the highlight and the line are one height. On the left, the line as it was (12 on 16, 13 on 18, 14 on 20). Click a field and press Command-A to see a selection over several lines: an entry cannot start with text selected (the renderer draws a field's selection only while the field has focus).</GrowNote>
      {CONTROL_SIZES.map((s) => {
        const m = SCALE.sizes[s];
        const before = EARLIER_LINE[s];
        const name = `${s[0].toUpperCase()}${s.slice(1)}`;
        return (
          <CompareRow key={s}>
            <CompareCell>
              <Text $tone="secondary">{`${name}, Before: ${m.text} on ${before}`}</Text>
              <AreaBefore multiline role="textbox" aria-label="Before" defaultValue={COMPARED} style={{ radius: m.radius, size: m.text, lh: before, pl: m.pad, pr: m.pad, pt: 6, pb: 6, min_h: 4 * before + 14, max_h: 4 * before + 14 }} />
            </CompareCell>
            <CompareCell>
              <Text $tone="secondary">{`${name}, Now: ${m.text} on ${m.line}`}</Text>
              <TextArea size={s} label="Now" defaultValue={COMPARED} minLines={4} maxLines={4} />
            </CompareCell>
          </CompareRow>
        );
      })}
    </GrowStack>
  </Preview>
), { group: "Components/Text area", size: "content" });

export const TextAreaSelection = entry("Text area: selection over several lines", () => (
  <Preview>
    <GrowStack>
      <GrowNote>A selection over several lines is one shape, as macOS draws it: every line the selection runs past the end of is highlighted to the text's edge (the left for right-to-left text), a blank line in it across the width, and the last line stops at its last selected character; only the shape's outer corners are rounded, the joins between lines are square. A selection within one line keeps its four rounded corners. A line whose line break is selected runs to the edge too, as on macOS: Select All over text that ends in a line break ends at the edge of its last line of text. Where the selected parts of two lines do not meet (the first starts to the right of where the second ends), they are two shapes, each rounded at its four corners. Each field says how to make its selection (an entry cannot start with text selected); the last field is magnified three times.</GrowNote>
      <SelectionRow>
        {SELECTIONS.map((c) => (
          <SelectionCell key={c.title}>
            <Text $tone="secondary">{c.title}</Text>
            <SelectionHint>{c.hint}</SelectionHint>
            <TextArea label={c.title} defaultValue={c.text} minLines={3} maxLines={3} />
          </SelectionCell>
        ))}
      </SelectionRow>
      <AreaMagnified><AreaMagnifier><TextArea label="Magnified" defaultValue={"Click, then Command-A:\nthe corners and the\njoins, three times larger"} minLines={3} maxLines={3} /></AreaMagnifier></AreaMagnified>
    </GrowStack>
  </Preview>
), { group: "Components/Text area", size: "content" });

export const TextSpelling = entry("Text fields: spelling", () => {
  const k = useKnobs({ isSpellingOn: true });
  const spelling = k.isSpellingOn ? undefined : "off";

  return (
    <Preview>
      <SpellingStack>
        <GrowNote>Misspelled words are marked by the platform's spell checker, once the caret has left them: on our OS by the checker in the framework (D211), on macOS by the system's. A field says what it does with spelling (D216): off, check (mark), or correct (also correct a typing slip when the correction is near certain). A text area corrects by default and a text input checks; how correcting behaves is in "Text fields: autocorrect". The switch turns spelling off for the two fields above it, and back to their defaults; a right-click on a marked word does not offer suggestions yet. Below, the kinds that never mark: a password, whatever it is given, a search field, and a field of one token (an email address), whose caller turns spelling off.</GrowNote>
        <SpellingSwitch><Switch isChecked={k.isSpellingOn} size="small" testID="spelling-switch" onChange={(isChecked) => setKnobs({ isSpellingOn: isChecked })}>Check Spelling</Switch></SpellingSwitch>
        <SpellingRow>
          <SpellingCell>
            <Text $tone="secondary">Text Area</Text>
            <TextArea label="Notes" defaultValue={"A text area marks a mispelled word once the caret has left it, and leaves the right ones alone."} spelling={spelling} minLines={3} maxLines={3} />
          </SpellingCell>
          <SpellingCell>
            <Text $tone="secondary">Text Input</Text>
            <TextInput label="Subject" defaultValue="Agenda for teh budget review" spelling={spelling} />
          </SpellingCell>
        </SpellingRow>
        <SpellingRow>
          <SpellingCell>
            <Text $tone="secondary">Password</Text>
            <TextInput label="Password" placeholder="Password" isSecure spelling="correct" />
          </SpellingCell>
          <SpellingCell>
            <Text $tone="secondary">Search Field</Text>
            <SearchField defaultValue="Recieved Invoices" />
          </SpellingCell>
          <SpellingCell>
            <Text $tone="secondary">Email Address</Text>
            <TextInput label="Email" defaultValue="Team@exmaple.com" spelling="off" />
          </SpellingCell>
        </SpellingRow>
      </SpellingStack>
    </Preview>
  );
}, { group: "Components/Text input", size: "content" });

export const TextAutocorrect = entry("Text fields: autocorrect", () => {
  const k = useKnobs({ variant: "measured" as AutocorrectVariant });

  useEffect(() => {
    setAutocorrectVariant(k.variant);
    return () => setAutocorrectVariant("measured");
  }, [k.variant]);

  useEffect(() => {
    setAutocorrectStandIn(true);
    return () => setAutocorrectStandIn(false);
  }, []);

  return (
    <Preview>
      <SpellingStack>
        <GrowNote>Type in both: a slip, then a space or a punctuation mark (try "becasue ", "whcih ", "abotu ", "peopel "). The text area on the left corrects, as a text area does by default (D216, T343): a slip is corrected when its word ends, only when one correction is near certain. Backspace right after gives back what was typed, and that word is then left alone in that place; Undo takes the correction back too. The one on the right is set to check: it only marks. A word the dictionary knows and a name are left alone. Which misspellings common in print are corrected is for you to choose, with the control: as measured leaves them all ("teh", "thier", "untill", "goverment" stay); common slips also corrects those that swap two letters or double or undouble one ("teh", "thier", "beleive", "untill", "adress", "begining", but not "goverment"); common typos corrects any of them whose word is among the thousand most frequent ("goverment" too), and with them some words people type on purpose ("wifi" becomes "wife", "util" becomes "until"). None corrects "recieve" or "wich". On our OS the rule asks the framework's checker which words it accepts; on this Mac the dictionary is stood in for by the English word list, which refuses some real words a dictionary knows, so it may correct a little more than our OS would. Outside this entry nothing is corrected on a Mac today: the system's own correction there is not built yet (D216 names it).</GrowNote>
        <VariantChoice><SegmentedControl label="Corrects" options={AUTOCORRECT_VARIANTS} value={k.variant} size="small" testID="autocorrect-variant" onChange={(v) => setKnobs({ variant: v })} /></VariantChoice>
        <SpellingRow>
          <SpellingCell>
            <Text $tone="secondary">Corrects</Text>
            <TextArea label="Corrects" placeholder="Type a slip and a space" minLines={4} maxLines={4} />
          </SpellingCell>
          <SpellingCell>
            <Text $tone="secondary">Checks Only</Text>
            <TextArea label="Checks only" placeholder="Type a slip and a space" spelling="check" minLines={4} maxLines={4} />
          </SpellingCell>
        </SpellingRow>
      </SpellingStack>
    </Preview>
  );
}, { group: "Components/Text area", size: "content" });

export const Shortcuts = entry("Keyboard shortcut", () => (
  <ShortcutStack>
    {variants(
      { "Mod+K": "Mod+K", "Mod+Shift+P": "Mod+Shift+P", "Alt+Enter": "Alt+Enter", "Two strokes": "Mod+K Mod+S" },
      FORMS,
      (sc, p) => <Shortcut shortcut={sc} form={p.form} platform={p.platform} />,
      { columnWidth: 130, labelWidth: 110 },
    )}
    <PaletteRow>
      <Text>Command Palette</Text>
      <Shortcut shortcut="Mod+Shift+P" platform="mac" />
    </PaletteRow>
  </ShortcutStack>
), { group: "Components/Keyboard shortcut", size: "content" });

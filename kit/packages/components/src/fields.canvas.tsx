// Text fields and key shortcuts.
import { useEffect, useState } from "react";
import { entry, setAutocorrectStandIn, setKnobs, useKnobs, variants } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { search } from "@rouge-kit/icons";
import { usePassword } from "@rouge-kit/react";
import { TextInput, type TextInputProps } from "./textInput.tsx";
import { PasswordInput } from "./passwordInput.tsx";
import { TextArea } from "./textArea.tsx";
import { SearchField } from "./searchField.tsx";
import { Switch } from "./switch.tsx";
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
  Refused: { error: "Name already in use." },
  "Leading icon": { leading: search },
  "Clear button": { isClearable: true },
};

const FORMS: Record<string, Pick<ShortcutProps, "form" | "platform">> = {
  "Caps, macOS": { form: "caps", platform: "mac" },
  "Text, macOS": { form: "text", platform: "mac" },
  "Caps, other": { form: "caps", platform: "other" },
  "Text, other": { form: "text", platform: "other" },
};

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

// Rename fields that open with the name selected (T639): Files' rename, an emoji sequence and a
// letter with its accent, each ending where the extension starts.
const RENAMES: { readonly title: string; readonly name: string }[] = [
  { title: "A Name", name: "Book list.txt" },
  { title: "An Emoji Sequence", name: "\u{1F469}\u200D\u{1F469}\u200D\u{1F467} trip.txt" },
  { title: "An Accent", name: "Cafe\u0301 menu.txt" },
];

//
// Style.
//

const Labeled = tiwi(Column)`
  gap-1
`;

const PasswordForm = tiwi(Column)`
  items-start
  gap-2
  w-[220px]
`;

const SizeRow = tiwi.view`
  flex
  flex-row
  items-center
  gap-2
  w-[360px]
`;

// The text caret (kit/docs/caret.md). A caret needs the field's own focus: a forced focus paints
// the ring only, and an entry is not a window that opens (`shouldAutoFocus` takes the focus only
// when nothing in the window has it), so the entry asks for a click; then the caret blinks as it
// does in an app. The first entry has a field of each size and a text area, so the caret's height
// against each text size can be compared; the second draws a field magnified eight times, where the
// round ends and the caret's reach above and below the text can be seen; the canvas's light and
// dark switch shows both appearances.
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
  text-secondary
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
  text-secondary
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

// The autocorrect entry's note: short lines that wrap inside the stage.
const AutocorrectNote = tiwi(Column)`
  w-[640px]
  gap-1
`;

const NoteLine = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

// The initial selection entry's button, which makes its fields anew.
const StartAgain = tiwi.view`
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
          <TextInput label="Title" placeholder="Untitled report" variant={row.variant} error={row.error} leading={row.leading} isClearable={row.isClearable} forceState={s.forceState} isDisabled={s.isDisabled} value={s.value} />
        </Labeled>
      ),
      { columnWidth: 150 },
    )}
  </Preview>
), { group: "Components/Text input", size: "content" });

export const PasswordInputs = entry("Password input", () => {
  const next = usePassword();
  const again = usePassword({ repeats: next });
  const other = usePassword();
  return (
    <Preview>
      <PasswordForm>
        <Text $tone="secondary">New Password</Text>
        <PasswordInput label="New Password" password={next} />
        <Text $tone="secondary">Repeat New Password</Text>
        <PasswordInput label="Repeat New Password" password={again} error={!again.isEmpty && !again.isSame ? "These passwords are not the same." : undefined} />
        <Text $tone="secondary">{next.isEmpty ? "Nothing typed" : again.isSame ? "The same twice" : "Not the same yet"}</Text>
        <Button isDisabled={next.isEmpty} onPress={() => { next.clear(); again.clear(); next.focus(); }}>Clear Both</Button>
        <Text $tone="secondary">Disabled</Text>
        <PasswordInput label="Disabled" placeholder="Password" password={other} isDisabled />
      </PasswordForm>
    </Preview>
  );
}, { group: "Components/Text input", size: "content" });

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
      <CaretField><TextInput label="Title" size="large" defaultValue="Large, 13 pt" /></CaretField>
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
      <NarrowArea><TextArea label="Notes" value="Not saved: too long." error="Shorter, please: 12 letters at most." /></NarrowArea>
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
      <GrowNote>A selection over several lines is one shape, as macOS draws it: every line the selection runs past the end of is highlighted to the text's edge (the left for right-to-left text), a blank line in it across the width, and the last line stops at its last selected character. Every corner is square, as you asked ("Let's not round text selection."): the shape's outer ends, the joins between lines, a selection within one line, and selectable text that is not a field. A line whose line break is selected runs to the edge too, as on macOS: Select All over text that ends in a line break ends at the edge of its last line of text. Where the selected parts of two lines do not meet (the first starts to the right of where the second ends), they are two shapes, each with four square corners. Each field says how to make its selection (an entry cannot start with text selected); the last field is magnified three times.</GrowNote>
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
  useEffect(() => {
    setAutocorrectStandIn(true);
    return () => setAutocorrectStandIn(false);
  }, []);

  return (
    <Preview>
      <SpellingStack>
        <AutocorrectNote>
          <NoteLine>Type a slip, then a space, in both: becasue, whcih, teh.</NoteLine>
          <NoteLine>The left one corrects (a text area's default, D216), only when one fix is near certain; Backspace or Undo right after gives back what you typed. The right one only marks.</NoteLine>
          <NoteLine>A misspelling common in print is corrected when two letters are swapped or one is doubled by mistake (teh → the, untill → until).</NoteLine>
          <NoteLine>Any other word people use stays as typed (wifi, perf), and so does a slip with two likely fixes.</NoteLine>
          <NoteLine>On this Mac the English word list stands in for the dictionary, so it may correct a little more than our OS.</NoteLine>
          <NoteLine>Outside this entry nothing is corrected on a Mac yet: the system's own correction is not built (D216).</NoteLine>
        </AutocorrectNote>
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

export const TextInitialSelection = entry("Text input: initial selection", () => {
  const [round, setRound] = useState(0);

  return (
    <Preview>
      <SpellingStack>
        <AutocorrectNote>
          <NoteLine>Each field opens with its name selected and the extension left out, as a rename does (initialSelection).</NoteLine>
          <NoteLine>Press Tab to move into the first field, then type: the name is replaced and the extension kept. Tab again for the next.</NoteLine>
          <NoteLine>A click puts the caret where you click instead; the selection is only for the first focus, by Tab, by code, or a field that takes the focus as it opens.</NoteLine>
          <NoteLine>An entry cannot open with a field focused, so the first one is reached with Tab here. Start Again makes the fields anew.</NoteLine>
        </AutocorrectNote>
        <StartAgain><Button size="small" testID="initial-selection-again" onPress={() => setRound(n => n + 1)}>Start Again</Button></StartAgain>
        <SpellingRow key={round}>
          {RENAMES.map((r) => (
            <SpellingCell key={r.title}>
              <Text $tone="secondary">{r.title}</Text>
              <TextInput label={r.title} defaultValue={r.name} initialSelection={{ start: 0, end: r.name.lastIndexOf(".") }} spelling="off" />
            </SpellingCell>
          ))}
        </SpellingRow>
      </SpellingStack>
    </Preview>
  );
}, { group: "Components/Text input", size: "content" });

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

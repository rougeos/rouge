// The one focus treatment (focus.ts) on every focusable component, each forced focused, for
// test/checks.mjs to measure the drawn ring (colour, width, offset) on all of them; and the choice
// of ring colour for an invalid field.
import { entry } from "@rouge-kit/canvas";
import { Preview } from "./preview.tsx";
import { tiwi } from "@rouge-kit/style";
import * as icons from "@rouge-kit/icons";
import { Column, Row, Text } from "./layout.tsx";
import { Button, IconButton } from "./Button.tsx";
import { Switch, Checkbox, RadioGroup, SegmentedControl } from "./toggles.tsx";
import { TextInput, TextArea } from "./fields.tsx";

const Stage = tiwi.view`flex flex-col gap-6 p-6`;
const Cell = tiwi.view`flex flex-col items-start gap-2`;
const Wide = tiwi.view`w-[200px]`;

export const FocusRing = entry("Focus ring", () => (
  <Preview><Stage>
    <Row $gap="6" $align="start">
      <Cell><Text $tone="secondary">Button</Text><Button forceState={["focus"]}>Save</Button></Cell>
      <Cell><Text $tone="secondary">Primary</Text><Button variant="primary" forceState={["focus"]}>Save</Button></Cell>
      <Cell><Text $tone="secondary">Icon button</Text><IconButton icon={icons.settings} label="Settings" forceState={["focus"]} /></Cell>
      <Cell><Text $tone="secondary">Switch</Text><Switch label="Wi-Fi" defaultChecked forceState={["focus"]} /></Cell>
      <Cell><Text $tone="secondary">Checkbox</Text><Checkbox label="Remember" defaultChecked forceState={["focus"]}>Remember</Checkbox></Cell>
    </Row>
    <Row $gap="6" $align="start">
      <Cell><Text $tone="secondary">Radio</Text><RadioGroup label="Size" defaultValue="a" forceOptionState={{ a: ["focus"] }} options={[{ value: "a", label: "Small" }]} /></Cell>
      <Cell><Text $tone="secondary">Segmented control</Text><SegmentedControl label="View" defaultValue="a" forceOptionState={{ a: ["focus"] }} options={[{ value: "a", label: "List" }]} /></Cell>
    </Row>
    <Row $gap="6" $align="start">
      <Cell><Text $tone="secondary">Text input</Text><Wide><TextInput label="Name" value="Quarterly report" forceState={["focus"]} /></Wide></Cell>
      <Cell><Text $tone="secondary">Text area</Text><Wide><TextArea label="Notes" value="Two lines of text in the area." minLines={2} forceState={["focus"]} /></Wide></Cell>
    </Row>
  </Stage></Preview>
), { group: "Components/Focus", size: "content" });

// Invalid and focused: the danger border stays under the ring either way; the choice is the ring.
export const InvalidFocus = entry("Text input: invalid and focused", () => (
  <Preview><Stage>
    <Row $gap="6" $align="start">
      {([
        ["A · accent ring (as every control)", "accent"],
        ["B · danger ring (danger at 50%)", "danger"],
      ] as const).map(([name, ring]) => (
        <Column key={ring} $gap="2">
          <Text $weight="medium">{name}</Text>
          <Wide><TextInput label={`Title, ${ring} ring`} value="Quarterly report" invalid invalidRing={ring} forceState={["focus"]} /></Wide>
          <Wide><TextInput label={`Title, ${ring} ring, not focused`} value="Quarterly report" invalid invalidRing={ring} /></Wide>
        </Column>
      ))}
    </Row>
  </Stage></Preview>
), { group: "Components/Focus", size: "content" });

// Focus ring: compare. The same 2 pt ring on a button and a field shape, in three colours; contrast
// against white (light) and the window (dark) in each label. The first is the token (the owner's
// choice); the other two were tried for contrast and found too strong.
// Style templates are compiled from their literal text, so each candidate is a template of its own
// (a class handed over at run time would have no effect).
const RingToken = tiwi.view`flex flex-row items-center h-6.5 px-2 rounded-lg corner-continuous bg-fill-2 ring-2 ring-focus-ring`;
const RingStronger = tiwi.view`flex flex-row items-center h-6.5 px-2 rounded-lg corner-continuous bg-fill-2 ring-2 ring-[#b47a00] dark:ring-[#f0b100]`;
const RingStrongest = tiwi.view`flex flex-row items-center h-6.5 px-2 rounded-lg corner-continuous bg-fill-2 ring-2 ring-[#956c00] dark:ring-[#ffd666]`;
const FieldToken = tiwi.view`flex flex-row items-center w-40 h-6.5 px-2 rounded-lg corner-continuous bg-surface-2 ring-2 ring-focus-ring`;
const FieldStronger = tiwi.view`flex flex-row items-center w-40 h-6.5 px-2 rounded-lg corner-continuous bg-surface-2 ring-2 ring-[#b47a00] dark:ring-[#f0b100]`;
const FieldStrongest = tiwi.view`flex flex-row items-center w-40 h-6.5 px-2 rounded-lg corner-continuous bg-surface-2 ring-2 ring-[#956c00] dark:ring-[#ffd666]`;
const RING_CHOICES = [
  ["Accent at 50% (the token)", "1.4:1 light, 2.5:1 dark", RingToken, FieldToken],
  ["Stronger · accent darkened (#b47a00; dark: the light accent #f0b100)", "3.7:1 light, about 9:1 dark", RingStronger, FieldStronger],
  ["Strongest · accent-active (#956c00; dark: a paler yellow #ffd666)", "4.8:1 light, about 12:1 dark", RingStrongest, FieldStrongest],
] as const;
export const RingChoice = entry("Focus ring: compare", () => (
  <Preview><Stage>
    {RING_CHOICES.map(([name, contrast, Button, Field]) => (
      <Row key={name} $gap="6">
        <Column $gap="0"><Text $weight="medium">{name}</Text><Text $tone="secondary">{contrast}</Text></Column>
        <Button><Text>Save</Text></Button>
        <Field><Text $tone="secondary">Name</Text></Field>
      </Row>
    ))}
  </Stage></Preview>
), { group: "Components/Focus", size: "content" });

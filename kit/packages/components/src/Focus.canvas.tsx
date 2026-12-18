// The one focus treatment (focus.ts) on every focusable component, each forced focused, for
// test/checks.mjs to measure the drawn ring (colour, width, offset) on all of them; and the choice
// of ring colour for an invalid field.
import { entry } from "@rouge-kit/canvas";
import { Preview } from "./preview.tsx";
import { tiwi } from "@rouge-kit/style";
import * as icons from "@rouge-kit/icons";
import { Row } from "./row.tsx";
import { Column } from "./column.tsx";
import { Text } from "./text.tsx";
import { Button } from "./button.tsx";
import { IconButton } from "./iconButton.tsx";
import { Switch } from "./switch.tsx";
import { Checkbox } from "./checkbox.tsx";
import { RadioGroup } from "./radioGroup.tsx";
import { SegmentedControl } from "./segmentedControl.tsx";
import { TextInput } from "./textInput.tsx";
import { TextArea } from "./textArea.tsx";


//
// Style.
//

const Stage = tiwi.view`
  flex
  flex-col
  gap-6
  p-6
`;

const Cell = tiwi.view`
  flex
  flex-col
  items-start
  gap-2
`;

const Wide = tiwi.view`
  w-[200px]
`;

const Line = tiwi(Row)`
  items-start
  gap-6
`;

const Choice = tiwi(Column)`
  gap-2
`;

//
// Entries.
//

export const FocusRing = entry("Focus ring", () => (
  <Preview><Stage>
    <Line>
      <Cell><Text $tone="secondary">Button</Text><Button forceState={["focus"]}>Save</Button></Cell>
      <Cell><Text $tone="secondary">Primary</Text><Button variant="primary" forceState={["focus"]}>Save</Button></Cell>
      <Cell><Text $tone="secondary">Icon button</Text><IconButton icon={icons.settings} label="Settings" forceState={["focus"]} /></Cell>
      <Cell><Text $tone="secondary">Switch</Text><Switch label="Wi-Fi" isInitiallyChecked forceState={["focus"]} /></Cell>
      <Cell><Text $tone="secondary">Checkbox</Text><Checkbox label="Remember" isInitiallyChecked forceState={["focus"]}>Remember</Checkbox></Cell>
    </Line>
    <Line>
      <Cell><Text $tone="secondary">Radio</Text><RadioGroup label="Size" defaultValue="a" forceOptionState={{ a: ["focus"] }} options={[{ value: "a", label: "Small" }]} /></Cell>
      <Cell><Text $tone="secondary">Segmented control</Text><SegmentedControl label="View" defaultValue="a" forceOptionState={{ a: ["focus"] }} options={[{ value: "a", label: "List" }]} /></Cell>
    </Line>
    <Line>
      <Cell><Text $tone="secondary">Text input</Text><Wide><TextInput label="Name" value="Quarterly report" forceState={["focus"]} /></Wide></Cell>
      <Cell><Text $tone="secondary">Text area</Text><Wide><TextArea label="Notes" value="Two lines of text in the area." minLines={2} forceState={["focus"]} /></Wide></Cell>
    </Line>
  </Stage></Preview>
), { group: "Foundations/Focus", size: "content" });

// Invalid and focused: the danger border stays under the ring either way; the choice is the ring.
export const InvalidFocus = entry("Text input: invalid and focused (compare)", () => (
  <Preview><Stage>
    <Line>
      {([
        ["A · accent ring (as every control)", "accent"],
        ["B · danger ring (danger at 50%)", "danger"],
      ] as const).map(([name, ring]) => (
        <Choice key={ring}>
          <Text $weight="medium">{name}</Text>
          <Wide><TextInput label={`Title, ${ring} ring`} value="Quarterly report" isInvalid invalidRing={ring} forceState={["focus"]} /></Wide>
          <Wide><TextInput label={`Title, ${ring} ring, not focused`} value="Quarterly report" isInvalid invalidRing={ring} /></Wide>
        </Choice>
      ))}
    </Line>
  </Stage></Preview>
), { group: "Components/Text input", size: "content" });

// Control sizes: the scale in use (scale.ts, `SCALE`, the owner's choice of 2026-12-16, kept in
// T035; D62), every row-height control at the three sizes, one row per size, so heights and text
// line up.
// test/checks.mjs measures each control against its scale's table.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import * as icons from "@rouge-kit/icons";
import { Row } from "./row.tsx";
import { Column } from "./column.tsx";
import { Text } from "./text.tsx";
import { Button } from "./button.tsx";
import { IconButton } from "./iconButton.tsx";
import { Checkbox } from "./checkbox.tsx";
import { RadioGroup } from "./radioGroup.tsx";
import { SegmentedControl } from "./segmentedControl.tsx";
import { Switch } from "./switch.tsx";
import { TextInput } from "./textInput.tsx";
import { Select } from "./select.tsx";
import { CONTROL_SIZES, SCALE } from "./scale.ts";


//
// Constants.
//

const SIZES = [{ value: "small", label: "Small" }, { value: "medium", label: "Medium" }, { value: "large", label: "Large" }];
const NOTE = "Every control here is the real component reading the scale table (scale.ts). The switch keeps one size (38 by 20) at every size; its row follows the size. Checkbox and radio boxes follow the text (12 pt beside 12 pt text, 14 beside 13, 16 beside 14, 10 beside 11), smaller than macOS 27 draws them (14, 16 and 18 pt); the check mark and the radio's dot scale with the box.";

//
// Style.
//

const Stage = tiwi.view`
  flex
  flex-col
  gap-8
  p-6
`;

const Field = tiwi.view`
  w-36
`;

const Name = tiwi.view`
  w-[300px]
  shrink-0
`;

const Rows = tiwi(Column)`
  gap-2
`;

const Heading = tiwi(Column)`
  gap-0
`;

const SizeRow = tiwi(Row)`
  items-center
  gap-2
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
  w-[900px]
`;

//
// Component.
//

/** The scale's three rows: every row-height control at each size. */
const ScaleRows: FC = () => {
  const scale = SCALE;
  return (
      <Rows>
        <Heading>
          <Text $weight="semibold">{scale.name}</Text>
          <Text $tone="secondary">{scale.source}</Text>
        </Heading>
        {CONTROL_SIZES.map((size) => {
          const m = scale.sizes[size];
          const id = (what: string) => `size-${size}-${what}`;
          return (
            <SizeRow key={size}>
              <Name>
                <Heading>
                  <Text $weight="medium">{size}</Text>
                  <Text $tone="secondary">{`${m.height} high, r ${m.radius}, ${m.text}/${m.line}, pad ${m.pad}, icon ${m.icon}, box ${m.box}`}</Text>
                </Heading>
              </Name>
              <Button size={size} testID={id("button")}>Button</Button>
              <Button size={size} isDefault testID={id("default")}>Default</Button>
              <Button size={size} icon={icons.share} testID={id("icon-label")}>Share</Button>
              <IconButton size={size} icon={icons.settings} label="Settings" testID={id("icon")} />
              <Field><TextInput size={size} label={`Search, ${size}`} placeholder="Search" spelling="off" leading={icons.search} testID={id("field")} /></Field>
              <SegmentedControl size={size} label={`View, ${size}`} defaultValue="list" options={[{ value: "list", label: "List" }, { value: "grid", label: "Grid" }]} testID={id("segments")} />
              <Checkbox size={size} isInitiallyChecked testID={id("checkbox")}>Check</Checkbox>
              <Select size={size} label={`Size, ${size}`} options={SIZES} defaultValue="medium" width={112} testID={id("select")} />
              <RadioGroup size={size} label={`Option, ${size}`} defaultValue="a" options={[{ value: "a", label: "Radio" }]} testID={id("radio")} />
              <Switch size={size} isInitiallyChecked testID={id("switch")}>Switch</Switch>
            </SizeRow>
          );
        })}
      </Rows>
  );
};


//
// Entries.
//

export const ControlSizes = entry("Control sizes", () => (
  <Stage>
    <ScaleRows />
    <Note>{NOTE}</Note>
  </Stage>
), { group: "Foundations/Layout", size: "content" });

// Control sizes: the scale in use (scale.ts, `SCALE`: B, the owner's choice of 2026-12-16), every
// row-height control at the three sizes, one row per size, so heights and text line up; and the
// candidate scales side by side ("Control sizes: compare"), kept while the choice may change.
// test/checks.mjs measures each control against its scale's table.
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import * as icons from "@rouge-kit/icons";
import { Column, Row, Text } from "./layout.tsx";
import { Button, IconButton } from "./Button.tsx";
import { Checkbox, RadioGroup, SegmentedControl, Switch } from "./toggles.tsx";
import { TextInput } from "./fields.tsx";
import { Select } from "./menus.tsx";
import { CANDIDATES, CONTROL_SIZES, SCALE, ScaleContext, type Scale } from "./scale.ts";

const SIZES = [{ value: "small", label: "Small" }, { value: "medium", label: "Medium" }, { value: "large", label: "Large" }];
const Stage = tiwi.view`flex flex-col gap-8 p-6`;
const Field = tiwi.view`w-36`;
const Name = tiwi.view`w-[300px] shrink-0`;

type Key = keyof typeof CANDIDATES;
const inUse = (Object.keys(CANDIDATES) as Key[]).find((k) => CANDIDATES[k] === SCALE)!;

/** One scale's three rows: every row-height control at each size. */
function ScaleRows({ k, scale }: { k: Key; scale: Scale }) {
  return (
    <ScaleContext.Provider value={scale}>
      <Column $gap="2">
        <Column $gap="0">
          <Text $weight="semibold">{`${scale.name}${scale === SCALE ? " (in use)" : ""}`}</Text>
          <Text $tone="secondary">{scale.source}</Text>
        </Column>
        {CONTROL_SIZES.map((size) => {
          const m = scale.sizes[size];
          const id = (what: string) => `size-${k}-${size}-${what}`;
          return (
            <Row key={size} $gap="2">
              <Name>
                <Column $gap="0">
                  <Text $weight="medium">{size}</Text>
                  <Text $tone="tertiary">{`${m.height} high, r ${m.radius}, ${m.text}/${m.line}, pad ${m.pad}, icon ${m.icon}, box ${m.box}`}</Text>
                </Column>
              </Name>
              <Button size={size} testID={id("button")}>Button</Button>
              <Button size={size} isDefault testID={id("default")}>Default</Button>
              <Button size={size} icon={icons.share} testID={id("icon-label")}>Share</Button>
              <IconButton size={size} icon={icons.settings} label="Settings" testID={id("icon")} />
              <Field><TextInput size={size} label={`Search, ${k} ${size}`} placeholder="Search" leading={icons.search} testID={id("field")} /></Field>
              <SegmentedControl size={size} label={`View, ${k} ${size}`} defaultValue="list" options={[{ value: "list", label: "List" }, { value: "grid", label: "Grid" }]} testID={id("segments")} />
              <Checkbox size={size} defaultChecked testID={id("checkbox")}>Check</Checkbox>
              <Select size={size} label={`Size, ${k} ${size}`} options={SIZES} defaultValue="medium" width={112} testID={id("select")} />
              <RadioGroup size={size} label={`Option, ${k} ${size}`} defaultValue="a" options={[{ value: "a", label: "Radio" }]} testID={id("radio")} />
              <Switch size={size} defaultChecked testID={id("switch")}>Switch</Switch>
            </Row>
          );
        })}
      </Column>
    </ScaleContext.Provider>
  );
}

const NOTE = "Every control here is the real component reading the scale table (scale.ts). The switch keeps one size (38 by 20) at every size; its row follows the size. Checkbox and radio boxes follow the text (12 pt beside 12 pt text, 14 beside 13, 16 beside 14, 10 beside 11), smaller than macOS 27 draws them (14, 16 and 18 pt); the check mark and the radio's dot scale with the box.";

export const ControlSizes = entry("Control sizes", () => (
  <Stage>
    <ScaleRows k={inUse} scale={SCALE} />
    <text className="text-xs text-tertiary whitespace-normal w-[900px]">{NOTE}</text>
  </Stage>
), { group: "Components/Control sizes", size: "content" });

export const ControlSizesCompare = entry("Control sizes: compare", () => (
  <Stage>
    {(Object.keys(CANDIDATES) as Key[]).map((k) => <ScaleRows key={k} k={k} scale={CANDIDATES[k]} />)}
    <text className="text-xs text-tertiary whitespace-normal w-[900px]">{`The candidate scales side by side; ${CANDIDATES[inUse].name} is in use. Switching is one line: SCALE in scale.ts. ${NOTE}`}</text>
  </Stage>
), { group: "Components/Control sizes", size: "content" });

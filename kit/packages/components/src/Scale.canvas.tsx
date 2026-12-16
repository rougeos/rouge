// Control sizes: the candidate scales (scale.ts) side by side, each as one row per size with every
// row-height control, so heights and text line up; test/checks.mjs measures each control against
// its candidate's table. The owner picks one; `SCALE` in scale.ts is then that one line.
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import * as icons from "@rouge-kit/icons";
import { Column, Row, Text } from "./layout.tsx";
import { Button, IconButton } from "./Button.tsx";
import { Checkbox, RadioGroup, SegmentedControl, Switch } from "./toggles.tsx";
import { TextInput } from "./fields.tsx";
import { CANDIDATES, CONTROL_SIZES, SCALE, ScaleContext, controlStyle, type ControlMetrics } from "./scale.ts";
import { Icon } from "./Icon.tsx";

const Stage = tiwi.view`flex flex-col gap-8 p-6`;
const Field = tiwi.view`w-36`;
const Name = tiwi.view`w-[300px] shrink-0`;

// A stand-in for the select's trigger (the select itself comes with the overlays): the base
// button's fill and radius from the table, the value, and an up-down chevron at the trailing side.
const Trigger = tiwi.view`flex flex-row items-center justify-between w-28 corner-continuous bg-fill-2 text-primary`;
function SelectStandIn({ m, testID }: { m: ControlMetrics; testID: string }) {
  return (
    <Trigger style={controlStyle(m)} role="button" aria-label="Select (stand-in)" testID={testID}>
      <text className="truncate">Medium</text>
      <view className="text-secondary"><Icon icon={icons.chevronsUpDown} size={m.icon} /></view>
    </Trigger>
  );
}

export const ControlSizes = entry("Control sizes", () => (
  <Stage>
    {(Object.keys(CANDIDATES) as (keyof typeof CANDIDATES)[]).map((key) => {
      const scale = CANDIDATES[key];
      return (
        <ScaleContext.Provider key={key} value={scale}>
          <Column $gap="2">
            <Column $gap="0">
              <Text $weight="semibold">{`${scale.name}${scale === SCALE ? " (in effect)" : ""}`}</Text>
              <Text $tone="secondary">{scale.source}</Text>
            </Column>
            {CONTROL_SIZES.map((size) => {
              const m = scale.sizes[size];
              const id = (what: string) => `size-${key}-${size}-${what}`;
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
                  <IconButton size={size} icon={icons.settings} label="Settings" rest="fill" testID={id("icon")} />
                  <Field><TextInput size={size} label={`Search, ${key} ${size}`} placeholder="Search" leading={icons.search} testID={id("field")} /></Field>
                  <SegmentedControl size={size} label={`View, ${key} ${size}`} defaultValue="list" options={[{ value: "list", label: "List" }, { value: "grid", label: "Grid" }]} testID={id("segments")} />
                  <Checkbox size={size} defaultChecked testID={id("checkbox")}>Check</Checkbox>
                  <SelectStandIn m={m} testID={id("select")} />
                  <RadioGroup size={size} label={`Option, ${key} ${size}`} defaultValue="a" options={[{ value: "a", label: "Radio" }]} testID={id("radio")} />
                  <Switch size={size} defaultChecked testID={id("switch")}>Switch</Switch>
                </Row>
              );
            })}
          </Column>
        </ScaleContext.Provider>
      );
    })}
    <Text $tone="tertiary">Every control here is the real component reading the scale table (scale.ts), except the select trigger, a stand-in until the select exists. The switch keeps one size (38 by 20), as AppKit's did at every size before macOS 26; its row follows the size.</Text>
  </Stage>
), { group: "Components/Control sizes", size: "content" });

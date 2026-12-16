// Choices the review put to the owner, each exactly specified:
//   A. The ink of marks on the accent (a check, a radio dot, an accented icon button's glyph).
//   B. How the light text button looks at rest, with no hover.
//   C. The text of the small control size, 12 or 13 pt.
import { entry } from "@rouge-kit/canvas";
import { Preview } from "./preview.tsx";
import { tiwi } from "@rouge-kit/style";
import * as icons from "@rouge-kit/icons";
import { Column, Row, Text } from "./layout.tsx";
import { Icon } from "./Icon.tsx";
import { Button, IconButton } from "./Button.tsx";
import { Checkbox, RadioGroup, SegmentedControl } from "./toggles.tsx";
import { TextInput } from "./fields.tsx";
import { CANDIDATES, ScaleContext, type Scale } from "./scale.ts";

const Stage = tiwi.view`flex flex-col gap-8 p-6`;
const Head = tiwi.view`w-[440px] shrink-0`;

// ---------------------------------------------------------------- A: marks on the accent

const Box = tiwi.view`flex items-center justify-center size-3.5 rounded-box corner-continuous bg-accent`;
const Dot = tiwi.view`flex items-center justify-center size-3.5 rounded-full bg-accent`;
const Square = tiwi.view`flex items-center justify-center size-6.5 rounded-lg corner-continuous bg-accent`;
const DotMark = tiwi.view`size-1.5 rounded-full`;
const MARKS = [
  ["White (today)", "white on the accent: 1.9:1 light, 2.9:1 dark", "text-white", "bg-white"],
  ["Dark ink", "#1a1a1a on the accent: 9.1:1 light, 5.9:1 dark", "text-[#1a1a1a]", "bg-[#1a1a1a]"],
  ["Automatic", "the ink of the two with the higher contrast on the configured accent: dark on this yellow, white on a dark accent", "text-[#1a1a1a]", "bg-[#1a1a1a]"],
] as const;

export const Marks = entry("Marks on the accent: choose", () => (
  <Preview><Stage>
    {MARKS.map(([name, spec, ink, fill]) => (
      <Row key={name} $gap="6">
        <Head><Column $gap="0"><Text $weight="medium">{name}</Text><Text $tone="secondary">{spec}</Text></Column></Head>
        <Box className={ink}><Icon icon={icons.check} size={12} stroke={3} /></Box>
        <Box className={ink}><Icon icon={icons.minus} size={12} stroke={3} /></Box>
        <Dot><DotMark className={fill} /></Dot>
        <Square className={ink}><Icon icon={icons.plus} size={14} stroke={1.75} /></Square>
      </Row>
    ))}
    <Text $tone="tertiary">Automatic is a rule, not a colour: with the default yellow it draws as dark ink.</Text>
  </Stage></Preview>
), { group: "Components/Choices", size: "content" });

// ---------------------------------------------------------------- B: the light button at rest

export const LightRest = entry("Light button at rest: choose", () => (
  <Preview><Stage>
    {([
      ["1 · Nothing at rest (today)", "secondary ink, no fill; fill-3 and primary ink while pressed", "none"],
      ["2 · A faint resting fill", "secondary ink on fill-1, as classic toolbars gave their buttons a shape", "fill"],
      ["3 · Primary ink", "primary ink, no fill", "ink"],
    ] as const).map(([name, spec, rest]) => (
      <Row key={rest} $gap="6">
        <Head><Column $gap="0"><Text $weight="medium">{name}</Text><Text $tone="secondary">{spec}</Text></Column></Head>
        <Button variant="light" rest={rest}>Cancel</Button>
        <Button variant="light" rest={rest} icon={icons.share}>Share</Button>
        <Button variant="light" rest={rest} forceState={["press"]}>Pressed</Button>
        <IconButton variant="light" rest={rest} icon={icons.settings} label="Settings" />
      </Row>
    ))}
  </Stage></Preview>
), { group: "Components/Choices", size: "content" });

// ---------------------------------------------------------------- C: small text

const smallAt = (text: number, line: number): Scale => ({
  ...CANDIDATES.A,
  name: `${text} / ${line}`,
  sizes: { ...CANDIDATES.A.sizes, small: { ...CANDIDATES.A.sizes.small, text, line } },
});

export const SmallText = entry("Small control text: choose", () => (
  <Preview><Stage>
    {([
      ["13 / 18 (today)", "the default text, as the regular size", smallAt(13, 18)],
      ["12 / 16", "one step down, as classic AppKit's small size (11 pt there)", smallAt(12, 16)],
    ] as const).map(([name, spec, scale]) => (
      <ScaleContext.Provider key={name} value={scale}>
        <Row $gap="2">
          <Head><Column $gap="0"><Text $weight="medium">{name}</Text><Text $tone="secondary">{spec}</Text></Column></Head>
          <Button size="small">Button</Button>
          <Button size="small" isDefault>Default</Button>
          <view className="w-32"><TextInput size="small" label={`Search, ${name}`} placeholder="Search" leading={icons.search} /></view>
          <SegmentedControl size="small" label={`View, ${name}`} defaultValue="list" options={[{ value: "list", label: "List" }, { value: "grid", label: "Grid" }]} />
          <Checkbox size="small" defaultChecked>Check</Checkbox>
          <RadioGroup size="small" label={`Option, ${name}`} defaultValue="a" options={[{ value: "a", label: "Radio" }]} />
        </Row>
      </ScaleContext.Provider>
    ))}
  </Stage></Preview>
), { group: "Components/Choices", size: "content" });

// Choices the review put to the owner, each exactly specified:
//   A. The ink of marks on the accent (a check, a radio dot, an accented icon button's glyph).
//   B. The borderless button's two kept styles, filled and bare.
// (The small control text, 12 against 13 pt, is compared in the Control sizes entry.)
import { entry } from "@rouge-kit/canvas";
import { Preview } from "./preview.tsx";
import { tiwi } from "@rouge-kit/style";
import * as icons from "@rouge-kit/icons";
import { Column, Row, Text } from "./layout.tsx";
import { Icon } from "./Icon.tsx";
import { Button, IconButton, ButtonGroup, ToolbarGroup } from "./Button.tsx";

const Stage = tiwi.view`flex flex-col gap-8 p-6`;
const Head = tiwi.view`w-[440px] shrink-0`;
const Spec = tiwi.text`text-secondary whitespace-normal`;

// ---------------------------------------------------------------- A: marks on the accent

// Each ink is a literal variant of the templates (classes handed over at run time are not compiled).
const Box = tiwi.view`flex items-center justify-center size-3.5 rounded-box corner-continuous bg-accent ${{ ink: { white: "text-white", dark: "text-[#1a1a1a]" } }}`;
const Dot = tiwi.view`flex items-center justify-center size-3.5 rounded-full bg-accent`;
const Square = tiwi.view`flex items-center justify-center size-6.5 rounded-lg corner-continuous bg-accent ${{ ink: { white: "text-white", dark: "text-[#1a1a1a]" } }}`;
const DotMark = tiwi.view`size-1.5 rounded-full ${{ ink: { white: "bg-white", dark: "bg-[#1a1a1a]" } }}`;
const MARKS = [
  ["White (today)", "white on the accent: 1.9:1 light, 2.9:1 dark", "white"],
  ["Dark ink", "#1a1a1a on the accent: 9.1:1 light, 5.9:1 dark", "dark"],
  ["Automatic", "the ink of the two with the higher contrast on the configured accent: dark on this yellow, white on a dark accent", "dark"],
] as const;

export const Marks = entry("Marks on the accent: choose", () => (
  <Preview><Stage>
    {MARKS.map(([name, spec, ink]) => (
      <Row key={name} $gap="6">
        <Head><Column $gap="0"><Text $weight="medium">{name}</Text><Spec>{spec}</Spec></Column></Head>
        <Box $ink={ink}><Icon icon={icons.check} size={12} stroke={3} /></Box>
        <Box $ink={ink}><Icon icon={icons.minus} size={12} stroke={3} /></Box>
        <Dot><DotMark $ink={ink} /></Dot>
        <Square $ink={ink}><Icon icon={icons.plus} size={14} stroke={1.75} /></Square>
      </Row>
    ))}
    <Text $tone="tertiary">Automatic is a rule, not a colour: with the default yellow it draws as dark ink.</Text>
  </Stage></Preview>
), { group: "Components/Choices", size: "content" });

// ---------------------------------------------------------------- B: borderless buttons, both styles

// Kept both (owner, 2026-12-15), decided later: the borderless button with the standard fill at
// rest (the default), and bare; in a toolbar and in a dialog's button row.
export const LightRest = entry("Borderless button: filled and bare", () => (
  <Preview><Stage>
    {([
      ["Filled (default)", "secondary ink on fill-2; fill-4 and primary ink while pressed", false],
      ["Bare", "secondary ink, no fill; fill-3 and primary ink while pressed", true],
    ] as const).map(([name, spec, bare]) => (
      <Row key={name} $gap="6">
        <Head><Column $gap="0"><Text $weight="medium">{name}</Text><Text $tone="secondary">{spec}</Text></Column></Head>
        <ToolbarGroup label={`Toolbar, ${name}`}>
          <Button variant="light" bare={bare} icon={icons.share}>Share</Button>
          <Button variant="light" bare={bare} icon={icons.plus}>New Folder</Button>
          <IconButton bare={bare} icon={icons.settings} label="Settings" />
        </ToolbarGroup>
        <ButtonGroup>
          <Button variant="light" bare={bare} isCancel>Cancel</Button>
          <Button isDefault>Save</Button>
        </ButtonGroup>
        <Button variant="light" bare={bare} forceState={["press"]}>Pressed</Button>
      </Row>
    ))}
  </Stage></Preview>
), { group: "Components/Button", size: "content" });


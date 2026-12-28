// A choice put to the owner, exactly specified: the ink of marks on the accent (a check, a radio
// dot, an accented icon button's glyph). Still open (D62).
import { entry } from "@rouge-kit/canvas";
import { Preview } from "./preview.tsx";
import { tiwi } from "@rouge-kit/style";
import * as icons from "@rouge-kit/icons";
import { Row } from "./row.tsx";
import { Column } from "./column.tsx";
import { Text } from "./text.tsx";
import { Icon } from "./icon.tsx";
import { IconButton } from "./iconButton.tsx";


//
// Constants.
//

// A: marks on the accent.
const MARKS = [
  ["White (today)", "white on the accent: 1.9:1 light, 2.9:1 dark", "white"],
  ["Dark ink", "#1a1a1a on the accent: 9.1:1 light, 5.9:1 dark", "dark"],
  ["Automatic", "the ink of the two with the higher contrast on the configured accent: dark on this yellow, white on a dark accent", "dark"],
] as const;

//
// Style.
//

const Stage = tiwi.view`
  flex
  flex-col
  gap-8
  p-6
`;

const Head = tiwi.view`
  w-[440px]
  shrink-0
`;

const Spec = tiwi.text`
  text-secondary
  whitespace-normal
`;

const MarkRow = tiwi(Row)`
  items-center
  gap-6
`;

const Names = tiwi(Column)`
  gap-0
`;

// Each ink is a literal variant of the templates (classes handed over at run time are not compiled).
const Box = tiwi.view`
  flex
  items-center
  justify-center
  size-3.5
  rounded-box
  corner-continuous
  bg-accent

  ${{
    ink: {
      white: "text-white",
      dark: "text-[#1a1a1a]",
    },
  }}
`;

const Dot = tiwi.view`
  flex
  items-center
  justify-center
  size-3.5
  rounded-full
  bg-accent
`;

const Square = tiwi.view`
  flex
  items-center
  justify-center
  size-6.5
  rounded-lg
  corner-continuous
  bg-accent

  ${{
    ink: {
      white: "text-white",
      dark: "text-[#1a1a1a]",
    },
  }}
`;

const DotMark = tiwi.view`
  size-1.5
  rounded-full

  ${{
    ink: {
      white: "bg-white",
      dark: "bg-[#1a1a1a]",
    },
  }}
`;

//
// Entries.
//

export const Marks = entry("Marks on the accent (compare)", () => (
  <Preview><Stage>
    {MARKS.map(([name, spec, ink]) => (
      <MarkRow key={name}>
        <Head><Names><Text $weight="medium">{name}</Text><Spec>{spec}</Spec></Names></Head>
        <Box $ink={ink}><Icon icon={icons.check} size={12} stroke={3} /></Box>
        <Box $ink={ink}><Icon icon={icons.minus} size={12} stroke={3} /></Box>
        <Dot><DotMark $ink={ink} /></Dot>
        <Square $ink={ink}><Icon icon={icons.plus} size={14} stroke={1.75} /></Square>
      </MarkRow>
    ))}
    <Text $tone="secondary">Automatic is a rule, not a color: with the default yellow it draws as dark ink.</Text>
  </Stage></Preview>
), { group: "Foundations/Color", size: "content" });

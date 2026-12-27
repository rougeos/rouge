// The design tokens (kit/design/tokens.md, theme.css) as entries. Switch light and dark with the
// stage's Appearance control (or D) to see both values of every colour.
import type { FC, ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

type SwatchColor =
  | "surface-1"
  | "surface-2"
  | "surface-3"
  | "window-content"
  | "material"
  | "fill-1"
  | "fill-2"
  | "fill-3"
  | "fill-4"
  | "line-0"
  | "line-1"
  | "line-2"
  | "line-3"
  | "accent"
  | "accent-active"
  | "focus-ring"
  | "selection"
  | "inverse"
  | "on-inverse"
  | "on-accent"
  | "positive"
  | "danger"
  | "warning"
  | "status-violet"
  | "notice-fill"
  | "notice-line"
  | "notice-text"
  | "scrim";

type InkTone =
  | "primary"
  | "secondary"
  | "tertiary"
  | "disabled"
  | "primary-solid"
  | "secondary-solid"
  | "tertiary-solid";

type SpaceWidth =
  | "0.5"
  | "1"
  | "1.5"
  | "2"
  | "3"
  | "4"
  | "5"
  | "6"
  | "8"
  | "10"
  | "12"
  | "16"
  | "24";

type LiftLook = "xs" | "sm" | "menu" | "lg" | "window" | "dialog" | "floating";

//
// Constants.
//

const SPACES = [["0.5", "w-0.5"], ["1", "w-1"], ["1.5", "w-1.5"], ["2", "w-2"], ["3", "w-3"], ["4", "w-4"], ["5", "w-5"], ["6", "w-6"], ["8", "w-8"], ["10", "w-10"], ["12", "w-12"], ["16", "w-16"], ["24", "w-24"]] as const;

//
// Props.
//

interface SwatchProps {
  readonly name: string;
  readonly note?: string;
  readonly color: SwatchColor;
}

interface RowProps {
  readonly title: string;
  readonly children: ReactNode;
}

interface InkProps {
  readonly name: string;
  readonly tone: InkTone;
  readonly isSolid?: boolean;
}

interface SpaceBarProps {
  readonly label: string;
  readonly width: SpaceWidth;
}

interface LiftProps {
  readonly name: string;
  readonly look: LiftLook;
}

//
// Style.
//

// Classes are written out in full: the style compiler resolves them at build time.

const SwatchBox = tiwi.view`
  flex
  flex-col
  gap-1.5
  w-28
`;

const SwatchFrame = tiwi.view`
  h-14
  rounded-lg
  border
  border-line-1
  bg-surface-1
`;

const SwatchFill = tiwi.view`
  ${{
    color: {
      "surface-1": "bg-surface-1",
      "surface-2": "bg-surface-2",
      "surface-3": "bg-surface-3",
      "window-content": "bg-window-content",
      material: "bg-material",
      "fill-1": "bg-fill-1",
      "fill-2": "bg-fill-2",
      "fill-3": "bg-fill-3",
      "fill-4": "bg-fill-4",
      "line-0": "bg-line-0",
      "line-1": "bg-line-1",
      "line-2": "bg-line-2",
      "line-3": "bg-line-3",
      "accent": "bg-accent",
      "accent-active": "bg-accent-active",
      "focus-ring": "bg-focus-ring",
      "selection": "bg-selection",
      "inverse": "bg-inverse",
      "on-inverse": "bg-on-inverse",
      "on-accent": "bg-on-accent",
      "positive": "bg-positive",
      "danger": "bg-danger",
      "warning": "bg-warning",
      "status-violet": "bg-status-violet",
      "notice-fill": "bg-notice-fill",
      "notice-line": "bg-notice-line",
      "notice-text": "bg-notice-text",
      "scrim": "bg-scrim",
    },
  }}
`;

const Name = tiwi.text`
  text-xs
  text-primary
`;

const Note = tiwi.text`
  text-xs
  text-tertiary
`;

const RowBox = tiwi.view`
  flex
  flex-col
  gap-2
`;

const RowTitle = tiwi.text`
  text-xs
  font-medium
  text-secondary
`;

const Wrap = tiwi.view`
  flex
  flex-row
  flex-wrap
  gap-4
`;

const Sections = tiwi.view`
  flex
  flex-col
  gap-6
`;

const InkRow = tiwi.view`
  flex
  flex-row
  items-center
  gap-4
  h-8
`;

const InkName = tiwi.text`
  text-xs
  text-tertiary
  w-36
`;

const InkText = tiwi.text`
  text-sm

  ${{
    tone: {
      "primary": "text-primary",
      "secondary": "text-secondary",
      "tertiary": "text-tertiary",
      "disabled": "text-disabled",
      "primary-solid": "text-primary-solid",
      "secondary-solid": "text-secondary-solid",
      "tertiary-solid": "text-tertiary-solid",
    },
  }}
`;

const Ladders = tiwi.view`
  flex
  flex-row
  gap-8
`;

const Ladder = tiwi.view`
  flex
  flex-col
  p-4
  rounded-xl

  ${{
    surface: {
      translucent: "bg-surface-1",
      solid: `
        bg-surface-2
        border
        border-line-0
      `,
    },
  }}
`;

const LadderTitle = tiwi.text`
  text-xs
  font-medium
  mb-2

  ${{
    tone: {
      translucent: "text-secondary",
      solid: "text-secondary-solid",
    },
  }}
`;

const Specimens = tiwi.view`
  flex
  flex-col
  gap-5
`;

const SpecimenBlock = tiwi.view`
  flex
  flex-col
  gap-1
`;

const CodeBlock = tiwi.view`
  flex
  flex-col
  gap-1
  p-3
  rounded-lg
  bg-surface-3
`;

const Caption = tiwi.text`
  text-xs
  text-tertiary
`;

const Display = tiwi.text`
  text-xl
  font-semibold
  text-primary
`;

const Body = tiwi.text`
  text-sm
  text-primary
`;

const Small = tiwi.text`
  text-xs
  text-secondary
`;

const Code = tiwi.text`
  font-mono
  text-code-sm
  text-primary
`;

const Spaces = tiwi.view`
  flex
  flex-col
  gap-1.5
`;

const SpacesNote = tiwi.text`
  text-xs
  text-tertiary
  mt-2
`;

const SpaceRow = tiwi.view`
  flex
  flex-row
  items-center
  gap-3
  h-4
`;

const SpaceLabel = tiwi.text`
  text-xs
  text-secondary
  w-24
`;

const Space = tiwi.view`
  h-3
  bg-accent

  ${{
    width: {
      "0.5": "w-0.5",
      "1": "w-1",
      "1.5": "w-1.5",
      "2": "w-2",
      "3": "w-3",
      "4": "w-4",
      "5": "w-5",
      "6": "w-6",
      "8": "w-8",
      "10": "w-10",
      "12": "w-12",
      "16": "w-16",
      "24": "w-24",
    },
  }}
`;

const Shelf = tiwi.view`
  flex
  flex-col
  gap-4
`;

const Lifts = tiwi.view`
  flex
  flex-row
  flex-wrap
  gap-8
`;

const LiftBox = tiwi.view`
  flex
  flex-col
  items-center
  gap-3
  w-36
`;

const Lifted = tiwi.view`
  h-20
  w-32
  bg-surface-1

  ${{
    look: {
      xs: `
        rounded-xl
        shadow-xs
      `,
      sm: `
        rounded-xl
        shadow-sm
      `,
      menu: `
        rounded-xl
        shadow-menu
        border-hairline
        border-line-1
      `,
      lg: `
        rounded-xl
        shadow-lg
      `,
      window: `
        rounded-xl
        shadow-window
      `,
      dialog: `
        rounded-4xl
        shadow-dialog
      `,
      floating: `
        rounded-2xl
        shadow-dialog
        border-hairline
        border-line-2
      `,
    },
  }}
`;

const LiftName = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

const Swatch: FC<SwatchProps> = props => {
  const { name, note, color } = props;
  return (
    <SwatchBox>
      <SwatchFrame style={{ clip: true }}>
        <SwatchFill $color={color} style={{ w: "full", h: "full" }} />
      </SwatchFrame>
      <Name>{name}</Name>
      {note ? <Note>{note}</Note> : null}
    </SwatchBox>
  );
};

const Row: FC<RowProps> = props => {
  const { title, children } = props;
  return (
    <RowBox>
      <RowTitle>{title}</RowTitle>
      <Wrap>{children}</Wrap>
    </RowBox>
  );
};

const Ink: FC<InkProps> = props => {
  const { name, tone, isSolid } = props;
  return (
    <InkRow>
      <InkName>{name}</InkName>
      <InkText $tone={tone}>{isSolid ? "The quick brown fox, on an opaque surface" : "The quick brown fox jumps over the lazy dog"}</InkText>
    </InkRow>
  );
};

const SpaceBar: FC<SpaceBarProps> = props => {
  const { label, width } = props;
  return (
    <SpaceRow>
      <SpaceLabel>{label}</SpaceLabel>
      <Space $width={width} />
    </SpaceRow>
  );
};

const Lift: FC<LiftProps> = props => {
  const { name, look } = props;
  return (
    <LiftBox>
      <Lifted $look={look} />
      <LiftName>{name}</LiftName>
    </LiftBox>
  );
};

//
// Entries.
//

export const Colours = entry("Colors", () => (
  <Sections>
    <Row title="Surfaces">
      <Swatch name="surface-1" note="content" color="surface-1" />
      <Swatch name="surface-2" note="fields, dialogs" color="surface-2" />
      <Swatch name="surface-3" note="wells" color="surface-3" />
      <Swatch name="window-content" note="a window's content" color="window-content" />
      <Swatch name="material" note="menus, bars, 80% (dark 76%)" color="material" />
    </Row>
    <Row title="Fills: rest, hover, pressed, pressed-selected">
      <Swatch name="fill-1" color="fill-1" />
      <Swatch name="fill-2" color="fill-2" />
      <Swatch name="fill-3" color="fill-3" />
      <Swatch name="fill-4" color="fill-4" />
    </Row>
    <Row title="Lines">
      <Swatch name="line-0" note="separators" color="line-0" />
      <Swatch name="line-1" note="hairlines" color="line-1" />
      <Swatch name="line-2" note="emphasis" color="line-2" />
      <Swatch name="line-3" note="strongest" color="line-3" />
    </Row>
    <Row title="Accent, inverse">
      <Swatch name="accent" color="accent" />
      <Swatch name="accent-active" color="accent-active" />
      <Swatch name="focus-ring" color="focus-ring" />
      <Swatch name="selection" color="selection" />
      <Swatch name="inverse" color="inverse" />
      <Swatch name="on-inverse" color="on-inverse" />
      <Swatch name="on-accent" color="on-accent" />
    </Row>
    <Row title="Status, notice, scrim">
      <Swatch name="positive" color="positive" />
      <Swatch name="danger" color="danger" />
      <Swatch name="warning" color="warning" />
      <Swatch name="status-violet" color="status-violet" />
      <Swatch name="notice-fill" color="notice-fill" />
      <Swatch name="notice-line" color="notice-line" />
      <Swatch name="notice-text" color="notice-text" />
      <Swatch name="scrim" color="scrim" />
    </Row>
  </Sections>
), { group: "Foundations/Color", size: "1280x800", padding: 32 });

export const TextLadder = entry("Text colors", () => (
  <Ladders>
    <Ladder $surface="translucent">
      <LadderTitle $tone="translucent">Translucent, over any surface</LadderTitle>
      <Ink name="primary" tone="primary" />
      <Ink name="secondary" tone="secondary" />
      <Ink name="tertiary" tone="tertiary" />
      <Ink name="disabled" tone="disabled" />
    </Ladder>
    <Ladder $surface="solid">
      <LadderTitle $tone="solid">Solid twins, on opaque surfaces</LadderTitle>
      <Ink name="primary-solid" tone="primary-solid" isSolid />
      <Ink name="secondary-solid" tone="secondary-solid" isSolid />
      <Ink name="tertiary-solid" tone="tertiary-solid" isSolid />
    </Ladder>
  </Ladders>
), { group: "Foundations/Color", background: "sunken" });

export const Specimen = entry("Specimen: Inter and Fira Code", () => (
  <Specimens>
    <SpecimenBlock>
      <Caption>Interface · Inter</Caption>
      <Display>Sphinx of black quartz, judge my vow</Display>
      <Body>ABCDEFGHIJKLMNOPQRSTUVWXYZ abcdefghijklmnopqrstuvwxyz 0123456789</Body>
      <Body>àéîõü ß Æ Ø Œ « » “ ” ‘ ’ – — … € £ ¥ ©</Body>
      <Small>Il1| O0 rn m — 13 px, 16 px lines: the workhorse size of every control.</Small>
    </SpecimenBlock>
    <CodeBlock>
      <Caption>Code · Fira Code, ligatures off</Caption>
      <Code>{"=> -> <= >= != !== === :: <> </ /> || && ++ -- ** ..."}</Code>
      <Code>{"fn main() { let x = a != b && c >= d; }"}</Code>
      <Code>{"0O Il1| {} [] () ~ @ # $ % ^ & * _ + = \\ ; : ' \" , . ? /"}</Code>
    </CodeBlock>
  </Specimens>
), { group: "Foundations/Type", size: "800x600", padding: 32 });

export const Spacing = entry("Spacing", () => (
  <Spaces>
    <SpaceBar label="0.5 · 2 px" width="0.5" />
    <SpaceBar label="1 · 4 px" width="1" />
    <SpaceBar label="1.5 · 6 px" width="1.5" />
    <SpaceBar label="2 · 8 px" width="2" />
    <SpaceBar label="3 · 12 px" width="3" />
    <SpaceBar label="4 · 16 px" width="4" />
    <SpaceBar label="5 · 20 px" width="5" />
    <SpaceBar label="6 · 24 px" width="6" />
    <SpaceBar label="8 · 32 px" width="8" />
    <SpaceBar label="10 · 40 px" width="10" />
    <SpaceBar label="12 · 48 px" width="12" />
    <SpaceBar label="16 · 64 px" width="16" />
    <SpaceBar label="24 · 96 px" width="24" />
    <SpacesNote>{`${SPACES.length} steps of the 4 px unit, quarter steps where optics need them`}</SpacesNote>
  </Spaces>
), { group: "Foundations/Layout", size: "popup", background: "window", center: false });

export const Shadows = entry("Shadows", () => (
  <Shelf>
    <Lifts>
      <Lift name="shadow-xs · tooltip" look="xs" />
      <Lift name="shadow-sm · thumb" look="sm" />
      <Lift name="shadow-menu · menus" look="menu" />
      <Lift name="shadow-lg" look="lg" />
      <Lift name="shadow-window" look="window" />
      <Lift name="shadow-dialog" look="dialog" />
      <Lift name="floating (hairline)" look="floating" />
    </Lifts>
    <Caption>Two-part shadows draw their larger part only; shadow-floating's inset hairline is drawn as a 0.5 px border here.</Caption>
  </Shelf>
), { group: "Foundations/Shadows", size: "800x600", background: "sunken", padding: 40 });

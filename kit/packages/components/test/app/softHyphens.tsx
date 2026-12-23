// Soft hyphens (test/soft_hyphens.py; T958): German and Finnish words with a soft hyphen (U+00AD)
// where a line may end, each beside the lines it must take, written out one text a line with a
// hyphen of their own. The check asks for the same picture of the two.
//   sh-CASE       the marked text in a box 220 pt wide.
//   sh-CASE-want  its lines as they must be.
//   sh-line, sh-line-bare  "Wiederherstellungs" at its own width, with a hyphen and without.
//   sh-tight, sh-loose     that word, marked, in boxes of the widths SH_TIGHT and SH_LOOSE.
//   sh-wide, sh-wide-want  a marked text with room for all of it, and the text without marks.
//   sh-width-box           a marked text in a box that the button sh-width makes wide and narrow.
//   sh-clamp, sh-clamp-want  a marked text cut at its third line, and that line as text cut with "…".
//   sh-area, sh-area-want  a text area holding the marked text, and one with a hyphen written in it.
//   sh-read, sh-into       a text that can be selected, and a field to paste it into.
// SH_ONLY=marked or plain draws one word alone, for the fonts it makes the renderer open.
import { useState, type FC, type ReactNode } from "react";
import { Button, TextArea, TextInput } from "@rouge-kit/components";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const H = "\u2010";
const mark = (text: string) => text.replaceAll("|", "\u00AD");

interface Case {
  readonly id: string;
  readonly text: string;
  readonly want: readonly string[];
  readonly align?: "end" | "center";
}

const CASES: readonly Case[] = [
  { id: "one", text: "Keine Wiederherstellungs|punkte", want: ["Keine", `Wiederherstellungs${H}`, "punkte"] },
  { id: "every", text: "Keine Wie|der|her|stel|lungs|punk|te", want: [`Keine Wiederherstel${H}`, "lungspunkte"] },
  { id: "end", text: "Keine Wiederherstellungs|punkte", want: ["Keine", `Wiederherstellungs${H}`, "punkte"], align: "end" },
  { id: "center", text: "Keine Wiederherstellungs|punkte", want: ["Keine", `Wiederherstellungs${H}`, "punkte"], align: "center" },
  { id: "finnish", text: "Käyttöjärjestelmä|päivitykset", want: [`Käyttöjärjestelmä${H}`, "päivitykset"] },
  // Two marks in a row draw one hyphen, and one at the text's end none.
  { id: "two", text: "Keine Wiederherstellungs||punkte|", want: ["Keine", `Wiederherstellungs${H}`, "punkte"] },
  // The line ends at the space after the mark, not at the mark.
  { id: "space", text: "Alle Wiederherstellung| jetzt", want: ["Alle Wiederherstellung", "jetzt"] },
];
const TIGHT = Number(process.env.SH_TIGHT ?? 200);
const LOOSE = Number(process.env.SH_LOOSE ?? 210);
const MORE = "und noch viel mehr davon";
const WORD = "Wiederherstellungs|punkte";

//
// Props.
//

interface PageProps {
  readonly children: ReactNode;
}

//
// Style.
//

const Sheet = tiwi.view`
  flex
  flex-row
  gap-4
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Column = tiwi.view`
  flex
  flex-col
  gap-3
  shrink-0
`;

const Box = tiwi.view`
  flex
  flex-col
  w-[220px]
`;

const Own = tiwi.view`
  flex
  flex-row
`;

const Title = tiwi.text`
  whitespace-normal
  text-xl
  font-semibold
  text-primary
  ${{
    align: {
      end: `text-right`,
      center: `text-center`,
    },
  }}
`;

const Clamped = tiwi(Title)`
  line-clamp-3
`;

const Cut = tiwi.text`
  truncate
  text-xl
  font-semibold
  text-primary
`;

// Room for a field's focus ring, which its picture has too.
const AreaBox = tiwi.view`
  flex
  flex-col
  p-2
  w-[166px]
`;

const Read = tiwi(Title)`
  select-text
`;

//
// Component.
//

const Page: FC<PageProps> = props => {
  const { children } = props;

  return <Sheet>{children}</Sheet>;
};

const App: FC = () => {
  const [isWide, setIsWide] = useState(false);

  if (process.env.SH_ONLY) {
    return (
      <Page>
        <Box>
          <Title testID="sh-only">{process.env.SH_ONLY === "marked" ? mark(CASES[0]!.text) : CASES[0]!.text.replaceAll("|", "")}</Title>
        </Box>
      </Page>
    );
  }
  return (
    <Page>
      <Column>
        {CASES.map(c => (
          <Box key={c.id} testID={`sh-${c.id}-box`}>
            <Title testID={`sh-${c.id}`} $align={c.align}>{mark(c.text)}</Title>
          </Box>
        ))}
        <AreaBox testID="sh-area-box"><TextArea label="Marked" defaultValue={mark(CASES[0]!.text)} spelling="off" testID="sh-area" /></AreaBox>
      </Column>
      <Column>
        {CASES.map(c => (
          <Box key={c.id} testID={`sh-${c.id}-want-box`}>
            {c.want.map(line => <Title key={line} $align={c.align}>{line}</Title>)}
          </Box>
        ))}
        <AreaBox testID="sh-area-want-box"><TextArea label="Written" defaultValue={CASES[0]!.text.replace("|", H)} spelling="off" testID="sh-area-want" /></AreaBox>
      </Column>
      <Column>
        <Own><Title testID="sh-line">{`Wiederherstellungs${H}`}</Title></Own>
        <Own><Title testID="sh-line-bare">Wiederherstellungs</Title></Own>
        <Own testID="sh-wide-box"><Title testID="sh-wide">{mark(CASES[1]!.text)}</Title></Own>
        <Own testID="sh-wide-want-box"><Title>{CASES[1]!.text.replaceAll("|", "")}</Title></Own>
        <Box testID="sh-tight-box" style={{ w: TIGHT }}><Title testID="sh-tight">{mark(WORD)}</Title></Box>
        <Box testID="sh-tight-want-box" style={{ w: TIGHT }}><Title>Wiederherstellungs</Title><Title>punkte</Title></Box>
        <Box testID="sh-loose-box" style={{ w: LOOSE }}><Title testID="sh-loose">{mark(WORD)}</Title></Box>
        <Box testID="sh-loose-want-box" style={{ w: LOOSE }}><Title>{`Wiederherstellungs${H}`}</Title><Title>punkte</Title></Box>
        <Box testID="sh-read-box"><Read testID="sh-read">{mark(CASES[0]!.text)}</Read></Box>
        <Box><TextInput label="Into" defaultValue="" testID="sh-into" onChange={text => console.error(`sh-into: ${JSON.stringify(text)}`)} /></Box>
        <Box testID="sh-clamp-box"><Clamped testID="sh-clamp">{mark(`${CASES[0]!.text} ${MORE}`)}</Clamped></Box>
        <Box testID="sh-clamp-want-box">
          <Title>Keine</Title>
          <Title>{`Wiederherstellungs${H}`}</Title>
          <Cut>{`punkte ${MORE}`}</Cut>
        </Box>
        <Box testID="sh-width-box" style={{ w: isWide ? 320 : 220 }}><Title>{mark(CASES[0]!.text)}</Title></Box>
        <Box testID="sh-width-want-box" style={{ w: 320 }}><Title>{CASES[0]!.text.replaceAll("|", "")}</Title></Box>
        <Button testID="sh-width" onPress={() => setIsWide(is => !is)}>Width</Button>
        <Title testID="sh-named" aria-label={mark("Be|nannt")}>x</Title>
      </Column>
    </Page>
  );
};

render(<App />);

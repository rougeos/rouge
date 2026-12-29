// Balanced and pretty lines (test/wrap_style.py; T1602): texts that ask for `text-balance` or
// `text-pretty`, each beside the lines it must take, written out one text a line. The check asks
// for the same picture of the two.
//   ws-CASE-box       the text in its box.
//   ws-CASE-want-box  its lines as they must be.
//   ws-tip, ws-tip-want    a box that takes its text's width, up to 288 pt.
//   ws-greedy-box, ws-balanced-box, ws-pretty-box  one text in the three ways, in boxes that the
//                     button ws-wider makes 5 pt wider, from 100.
import { useState, type FC } from "react";
import { Button } from "@rouge-kit/components";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const mark = (text: string) => text.replaceAll("|", "\u00AD");

interface Case {
  readonly id: string;
  readonly way?: "balance" | "pretty" | "back";
  readonly width: number;
  readonly text: string;
  readonly want: readonly string[];
  readonly align?: "center" | "end";
  readonly clamp?: 2 | 3;
}

const CHOOSE = "Choose a conversation from the list, or start a new one.";
const LONG = "The connection to the server was lost while the file was being copied. What was already copied stays where it is, and the rest is copied when the server can be reached again.";
const HEBREW = "אפשר לבחור שיחה מהרשימה או להתחיל שיחה חדשה";

const CASES: readonly Case[] = [
  { id: "plain", width: 300, text: CHOOSE, want: ["Choose a conversation from the list, or start a", "new one."] },
  { id: "balanced", way: "balance", width: 300, text: CHOOSE, want: ["Choose a conversation from", "the list, or start a new one."] },
  { id: "center", way: "balance", width: 300, text: CHOOSE, want: ["Choose a conversation from", "the list, or start a new one."], align: "center" },
  { id: "end", way: "balance", width: 300, text: CHOOSE, want: ["Choose a conversation from", "the list, or start a new one."], align: "end" },
  { id: "pretty", way: "pretty", width: 300, text: CHOOSE, want: ["Choose a conversation from the list, or", "start a new one."] },
  { id: "back", way: "back", width: 300, text: CHOOSE, want: ["Choose a conversation from the list, or start a", "new one."] },
];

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
`;

const Words = tiwi.text`
  whitespace-normal
  text-sm
  text-primary
  ${{
    way: {
      balance: `text-balance`,
      pretty: `text-pretty`,
      back: `text-balance text-wrap`,
    },
    align: {
      center: `text-center`,
      end: `text-right`,
    },
    clamp: {
      2: `line-clamp-2`,
      3: `line-clamp-3`,
    },
  }}
`;

const Tip = tiwi.view`
  flex
  flex-row
  max-w-72
  px-2
  py-1
  bg-surface-3
`;

//
// Component.
//

const App: FC = () => {
  const [width, setWidth] = useState(100);

  return (
    <Sheet>
      <Column>
        {CASES.map(c => (
          <Box key={c.id} testID={`ws-${c.id}-box`} style={{ w: c.width }}>
            <Words $way={c.way} $align={c.align} $clamp={c.clamp} testID={`ws-${c.id}`}>{mark(c.text)}</Words>
          </Box>
        ))}
      </Column>
      <Column>
        {CASES.map(c => (
          <Box key={c.id} testID={`ws-${c.id}-want-box`} style={{ w: c.width }}>
            {c.want.map((line, i) => <Words key={i} $align={c.align}>{line}</Words>)}
          </Box>
        ))}
      </Column>
      <Column>
        <Button testID="ws-wider" onPress={() => setWidth(w => w + 5)}>Wider</Button>
        <Box testID="ws-greedy-box" style={{ w: width }}><Words>{LONG}</Words></Box>
        <Box testID="ws-balanced-box" style={{ w: width }}><Words $way="balance">{LONG}</Words></Box>
        <Box testID="ws-pretty-box" style={{ w: width }}><Words $way="pretty">{LONG}</Words></Box>
        <Box testID="ws-hebrew-box" style={{ w: width }}><Words $way="balance">{HEBREW}</Words></Box>
      </Column>
      <Column>
        <Box className="flex-row"><Tip testID="ws-tip"><Words $way="balance">{CHOOSE}</Words></Tip></Box>
        <Box className="flex-row"><Tip testID="ws-tip-want"><Box><Words>Choose a conversation from</Words><Words>the list, or start a new one.</Words></Box></Tip></Box>
      </Column>
    </Sheet>
  );
};

render(<App />);

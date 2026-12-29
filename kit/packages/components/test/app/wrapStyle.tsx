// Balanced and pretty lines (test/wrap_style.py; T1602). Each case is a text that asks for
// `text-balance` or `text-pretty`, and what it must look like: its lines written out one text a line,
// or the same text without the class. Both are drawn off screen, so the check runs on a Mac too.
// Then one text is drawn in each way in boxes from 100 to 420 pt wide, 4 pt apart.
// What was drawn goes to WRAP_STYLE_OUT. The window shows the balanced text in a box (ws-box) that
// the button ws-wider makes 4 pt wider, beside its lines (ws-want-box). It also shows the text as a
// tooltip (ws-tip-tip) and as why a field is refused (ws-field-error), beside its lines (ws-small-want).
import { createHash } from "node:crypto";
import { renameSync, writeFileSync } from "node:fs";
import { useEffect, useState, type FC, type ReactNode } from "react";
import { Button, Preview, TextInput, Tooltip } from "@rouge-kit/components";
import { render, renderPicture, type Picture } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const OUT = process.env.WRAP_STYLE_OUT ?? "";
const H = "\u2010";
const mark = (text: string) => text.replaceAll("|", "\u00AD");
const SCALE = 2;
// The height of a line of `text-sm`.
const LINE = 17;

type Way = "balance" | "pretty" | "back";

const CHOOSE = "Choose a conversation from the list, or start a new one.";
const CHOSEN = ["Choose a conversation from", "the list, or start a new one."];
const LONG =
  "The connection to the server was lost while the file was being copied. What was already copied stays where it is, and the rest is copied when the server can be reached again. Nothing has to be started a second time, and nothing that was there before is written over.";
const HEBREW = "אפשר לבחור שיחה מהרשימה או להתחיל שיחה חדשה עכשיו";
const MARKED = "Keine Wieder|her|stel|lungs|punk|te auf diesem Rechner";

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  items-start
  w-full
  h-full
  bg-white
`;

const Sheet = tiwi.view`
  flex
  flex-col
  items-start
  gap-4
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Box = tiwi.view`
  flex
  flex-col
  shrink-0
`;

const Around = tiwi.view`
  flex
  flex-row
  px-2
  py-1
  bg-black/10
`;

const Small = tiwi.text`
  text-xs
  text-black
`;

const Words = tiwi.text`
  whitespace-normal
  text-sm
  text-black

  ${{
    way: {
      balance: `text-balance`,
      pretty: `text-pretty`,
      back: `
        text-balance
        text-wrap
      `,
    },
    align: {
      center: `text-center`,
      end: `text-right`,
    },
    clamp: {
      two: `line-clamp-2`,
      three: `line-clamp-3`,
    },
  }}
`;

//
// Cases.
//

interface Case {
  readonly text: string;
  readonly way: Way | undefined;
  /** Its lines, or `same`: as the text is without the class. */
  readonly want: readonly string[] | "same";
  readonly width?: number;
  readonly align?: "center" | "end";
  readonly clamp?: "two" | "three";
}

const CASES: Readonly<Record<string, Case>> = {
  "unasked": { text: CHOOSE, way: undefined, want: ["Choose a conversation from the list, or start a new", "one."], width: 350 },
  "balanced": { text: CHOOSE, way: "balance", want: CHOSEN },
  "balanced.center": { text: CHOOSE, way: "balance", want: CHOSEN, align: "center" },
  "balanced.end": { text: CHOOSE, way: "balance", want: CHOSEN, align: "end" },
  "balanced.soft-hyphen": { text: mark(MARKED), way: "balance", want: [`Keine Wiederherstellungs${H}`, "punkte auf diesem Rechner"] },
  "balanced.right-to-left": { text: HEBREW, way: "balance", want: ["אפשר לבחור שיחה מהרשימה", "או להתחיל שיחה חדשה עכשיו"] },
  "balanced.paragraphs": { text: `${CHOOSE}\n${CHOOSE}`, way: "balance", want: [...CHOSEN, ...CHOSEN] },
  "balanced.not-cut": { text: CHOOSE, way: "balance", want: CHOSEN, clamp: "three" },
  "balanced.cut": { text: LONG, way: "balance", want: "same", clamp: "two" },
  "balanced.seven-lines": { text: LONG, way: "balance", want: "same" },
  "pretty": { text: CHOOSE, way: "pretty", want: ["Choose a conversation from the list, or start a", "new one."], width: 350 },
  "pretty.right-to-left": { text: HEBREW, way: "pretty", want: ["אפשר לבחור שיחה מהרשימה או להתחיל שיחה", "חדשה עכשיו"], width: 325 },
  "pretty.cut": { text: LONG, way: "pretty", want: "same", clamp: "two" },
  "taken-back": { text: CHOOSE, way: "back", want: "same", width: 350 },
};

const drawn = (c: Case) => <Words $way={c.way} $align={c.align} $clamp={c.clamp}>{c.text}</Words>;

const wanted = (c: Case) =>
  c.want === "same" ? (
    <Words $align={c.align} $clamp={c.clamp}>{c.text}</Words>
  ) : (
    c.want.map((line, i) => <Words key={i} $align={c.align}>{line}</Words>)
  );

const boxed = (width: number, children: ReactNode) => (
  <Page>
    <Box style={{ w: width }}>{children}</Box>
  </Page>
);

/** A box around a text that is as wide as the text asks for. */
const AROUND = {
  got: (
    <Page>
      <Around><Words className="max-w-68" $way="balance">{CHOOSE}</Words></Around>
    </Page>
  ),
  want: (
    <Page>
      <Around><Box>{CHOSEN.map(line => <Words key={line}>{line}</Words>)}</Box></Around>
    </Page>
  ),
};

/** What was drawn: its pixels' sum, how far right and down the ink goes, and how far right its last
 *  line goes, in points. */
const read = (p: Picture) => {
  const px = new Uint32Array(p.pixels.buffer.slice(p.pixels.byteOffset, p.pixels.byteOffset + p.pixels.byteLength));
  let right = 0;
  let bottom = 0;
  let last = 0;
  let line = 0;
  px.forEach((v, i) => {
    if (v !== 0xffffffff) {
      const x = (i % p.width) + 1;
      bottom = Math.floor(i / p.width) + 1;
      right = Math.max(right, x);
      last = Math.floor(bottom / (LINE * SCALE)) === line ? Math.max(last, x) : x;
      line = Math.floor(bottom / (LINE * SCALE));
    }
  });
  return { sum: createHash("sha1").update(p.pixels).digest("hex").slice(0, 12), right: right / SCALE, bottom: bottom / SCALE, last: last / SCALE };
};

//
// Component.
//

const App: FC = () => {
  const [width, setWidth] = useState(240);

  useEffect(() => {
    const draw = async () => {
      const picture = (page: ReactNode) => renderPicture(page, { width: 440, height: 420, scale: SCALE });
      const keep = async (page: ReactNode) => {
        const p = await picture(page);
        return { ...read(p), width: p.width, pixels: Buffer.from(p.pixels).toString("base64") };
      };
      const cases: Record<string, object> = { "balanced.box-around": { got: await keep(AROUND.got), want: await keep(AROUND.want) } };
      for (const [name, c] of Object.entries(CASES)) {
        const w = c.width ?? 300;
        cases[name] = { got: await keep(boxed(w, drawn(c))), want: await keep(boxed(w, wanted(c))) };
      }
      const widths = [];
      for (let w = 100; w <= 420; w += 4) {
        const one = async (way: Way | undefined) => read(await picture(boxed(w, <Words $way={way}>{CHOOSE}</Words>)));
        widths.push({ width: w, unasked: await one(undefined), balance: await one("balance"), pretty: await one("pretty") });
      }
      writeFileSync(`${OUT}.part`, JSON.stringify({ cases, widths }));
      renameSync(`${OUT}.part`, OUT);
    };
    void draw();
  }, []);

  return (
    <Sheet>
      <Button testID="ws-wider" onPress={() => setWidth(w => w + 4)}>Wider</Button>
      <Box testID="ws-box" style={{ w: width }}><Words $way="balance">{CHOOSE}</Words></Box>
      <Box testID="ws-want-box" style={{ w: width }}>{CHOSEN.map(line => <Words key={line}>{line}</Words>)}</Box>
      <Box testID="ws-small-want">{CHOSEN.map(line => <Small key={line}>{line}</Small>)}</Box>
      <Tooltip label={CHOOSE} side="end" testID="ws-tip" isInitiallyOpen><Button>Tip</Button></Tooltip>
      <Preview><TextInput label="Refused" value="Refused" error={CHOOSE} forceState={["focus"]} testID="ws-field" /></Preview>
    </Sheet>
  );
};

render(<App />);

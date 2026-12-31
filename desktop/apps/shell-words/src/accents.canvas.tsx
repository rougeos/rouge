// The accent menu on the canvas (T2699): a field to try both ways in, and the menu over pretend texts.
// Nothing of the compositor is here: where it stands and when it is seen are its part.
import { useState, type FC, type ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column, Preview, Row, SegmentedControl } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import type { KeyDownEvent } from "@rouge-kit/react";
import { AccentBar } from "./accentBar.tsx";
import { ACCENTS, FRENCH_A, FRENCH_E, POLISH_E, SPANISH_N, VIETNAMESE_A } from "./accentSamples.ts";
import { ACCENT_KEYS, chosen, typed, type Typing } from "./accentTyping.ts";

//
// Constants.
//

const START: Typing = { text: "See you at the caf", held: undefined, marked: undefined };
/** The field shows the end of its text, as one that scrolls would: a letter that repeats fills it fast. */
const SHOWN = 40;
const KEYS = ["*", "Enter", "Escape", "Backspace", "ArrowLeft", "ArrowRight"];

//
// Props.
//

interface LineProps {
  /** What stands before the letter that was just typed. */
  readonly before: string;
  readonly letter: string;
  readonly accents: readonly string[] | undefined;
  readonly marked?: number;
  /** The accent key that waits for its letter. */
  readonly accentKey?: string;
  /** There is no room above the line. */
  readonly isBelow?: boolean;
  readonly areNumbersBeside?: boolean;
  readonly isContrastHigh?: boolean;
  readonly onMark?: (index: number) => void;
  readonly onPick?: (index: number) => void;
}

interface PageProps {
  readonly children: ReactNode;
}

//
// Style.
//

const Page = tiwi(Column)`
  w-[660px]
  gap-14
  px-8
  pt-14
  pb-8
  bg-surface-1
`;

const Trying = tiwi(Column)`
  w-[440px]
  gap-fields
  p-page
  bg-surface-1
`;

const Choice = tiwi(Row)`
  items-center
  justify-between
`;

const Plain = tiwi.text`
  text-sm
  text-primary
`;

// The letter's place: the bar stands above or below it, from a little before it.
const Place = tiwi.view`
  relative
  w-0
  h-5
`;

const Beside = tiwi.view`
  absolute
  flex
  -start-2.5

  ${{
    way: {
      above: "bottom-full mb-1",
      below: "top-full mt-1",
    },
  }}
`;

const Caret = tiwi.view`
  w-px
  h-4
  bg-accent
`;

// Room over its line for the bar.
const Room = tiwi.view`
  flex
  flex-col
  pt-8
`;

const Waiting = tiwi.text`
  text-sm
  text-primary
  bg-selection
`;

const Field = tiwi(Row)`
  items-center
  h-8
  px-2
  rounded-md
  border
  border-line-2
  focus:border-accent
`;

const Hint = tiwi.text`
  whitespace-normal
  text-xs
  text-secondary
`;

const Heard = tiwi.text`
  text-sm
  text-primary
`;

//
// Component.
//

const Line: FC<LineProps> = props => {
  const { before, letter, accents, marked, accentKey, isBelow, areNumbersBeside, isContrastHigh, onMark, onPick } = props;

  return (
    <Row role="none" className="items-center">
      <Plain>{before}</Plain>
      <Place role="none">
        {accents ? (
          <Beside role="none" $way={isBelow ? "below" : "above"}>
            <AccentBar letter={letter} accents={accents} marked={marked} areNumbersBeside={areNumbersBeside}
              isContrastHigh={isContrastHigh} testID="accent-bar" onMark={index => onMark?.(index)} onPick={index => onPick?.(index)} />
          </Beside>
        ) : null}
      </Place>
      <Plain>{letter}</Plain>
      {accentKey ? <Waiting>{ACCENT_KEYS[accentKey]!.shown}</Waiting> : null}
      <Caret role="none" />
    </Row>
  );
};

const Trial: FC = () => {
  const [typing, setTyping] = useState(START);
  const [numbers, setNumbers] = useState("under");
  const [onHold, setOnHold] = useState("menu");
  const { text, held, marked, accentKey } = typing;
  const onKeyDown = (event: KeyDownEvent) => setTyping(now => typed(now, event.key, event.repeat, onHold === "menu"));

  function onHoldChange(value: string) {
    setOnHold(value);
    setTyping(now => chosen(now, undefined));
  }

  return (
    <Trying role="none">
      <Choice role="none">
        <Plain>Numbers</Plain>
        <SegmentedControl label="Numbers" value={numbers} testID="accent-numbers" onChange={setNumbers}
          options={[{ value: "under", label: "Under" }, { value: "beside", label: "Beside" }]} />
      </Choice>
      <Choice role="none">
        <Plain>A held letter</Plain>
        <SegmentedControl label="A held letter" value={onHold} testID="accent-hold" onChange={onHoldChange}
          options={[{ value: "menu", label: "Opens the menu" }, { value: "repeat", label: "Repeats" }]} />
      </Choice>
      <Hint>Click the field and hold e, then type a number. For the accent key, type ' ` ^ " or ~ and then a letter.</Hint>
      <Room role="none">
        <Field role="textbox" aria-label="A pretend text" aria-activedescendant={held !== undefined && marked !== undefined ? `accent-bar-${marked + 1}` : undefined}
          focusable autoFocus keys={KEYS} onKeyDown={onKeyDown} testID="accent-field">
          <Line before={text.slice(-SHOWN, -1)} letter={text.slice(-1)} accents={held === undefined ? undefined : ACCENTS[held]} marked={marked} accentKey={accentKey}
            areNumbersBeside={numbers === "beside"}
            onMark={index => setTyping(now => ({ ...now, marked: index }))} onPick={index => setTyping(now => chosen(now, index))} />
        </Field>
      </Room>
    </Trying>
  );
};

//
// Entries.
//

const show = (title: string, shown: () => ReactNode) => entry(`Accents: ${title}`, () => <Preview>{shown()}</Preview>, { group: "Desktop/Typing", size: "content" });

export const Try = show("try both ways", () => <Trial />);

export const Letters = show("e, a, o, n, s, c and a capital", () => (
  <Page role="none">
    <Line before="See you at the caf" letter="e" accents={ACCENTS.e} marked={1} />
    <Line before="Voil" letter="a" accents={ACCENTS.a} />
    <Line before="An h" letter="o" accents={ACCENTS.o} marked={1} />
    <Line before="Ma" letter="n" accents={ACCENTS.n} />
    <Line before="Stra" letter="s" accents={ACCENTS.s} />
    <Line before="Fran" letter="c" accents={ACCENTS.c} />
    <Line before="Caf" letter="E" accents={ACCENTS.E} />
  </Page>
));

export const Languages = show("a language's own first", () => (
  <Page role="none">
    <Line before="French: caf" letter="e" accents={FRENCH_E} />
    <Line before="Polish: si" letter="e" accents={POLISH_E} />
    <Line before="Spanish: ma" letter="n" accents={SPANISH_N} />
    <Line before="French: d" letter="a" accents={FRENCH_A} />
  </Page>
));

export const ManyChoices = show("more than nine", () => (
  <Page role="none">
    <Line before="Vietnamese: b" letter="a" accents={VIETNAMESE_A} />
    <Line before="The eleventh, by the arrows: b" letter="a" accents={VIETNAMESE_A} marked={10} />
    <Line before="No room above, so below: b" letter="a" accents={VIETNAMESE_A} isBelow />
    <Column role="none" className="h-8" />
  </Page>
));

export const Contrast = show("increased contrast", () => (
  <Page role="none">
    <Line before="See you at the caf" letter="e" accents={ACCENTS.e} marked={1} isContrastHigh />
    <Line before="Ma" letter="n" accents={ACCENTS.n} isContrastHigh />
  </Page>
));

export const Spoken = show("what a screen reader hears", () => (
  <Page role="none">
    <Line before="See you at the caf" letter="e" accents={FRENCH_E} marked={0} />
    <Column role="none" className="gap-1">
      <Heard>"Accents of e, list box"</Heard>
      <Heard>"é, 1 of 7", "è, 2 of 7", "ê, 3 of 7" …</Heard>
    </Column>
  </Page>
));

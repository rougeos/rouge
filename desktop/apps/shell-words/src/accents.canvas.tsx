// The accent menu on the canvas (T2699): over a pretend text, and one to hold a letter in. Nothing of the
// compositor is here: where it stands and when it is seen are its part.
import { useState, type FC, type ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column, Preview, Row } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import type { KeyDownEvent } from "@rouge-kit/react";
import { AccentBar } from "./accentBar.tsx";
import { ACCENTS, FRENCH_A, FRENCH_E, POLISH_E, SPANISH_N, VIETNAMESE_A } from "./accentSamples.ts";

//
// Types.
//

interface Typing {
  readonly text: string;
  /** The letter whose accents are offered: the last of the text. */
  readonly held: string | undefined;
  readonly marked: number | undefined;
  /** The keys whose repeats do nothing now: those that opened and answered a bar that has closed. */
  readonly spent?: readonly string[];
}

//
// Constants.
//

const START: Typing = { text: "See you at the caf", held: undefined, marked: undefined };
const KEYS = ["*", "Enter", "Escape", "Backspace", "ArrowLeft", "ArrowRight"];

//
// Functions.
//

function chosen(typing: Typing, index: number | undefined, by?: string): Typing {
  const accent = typing.held === undefined || index === undefined ? undefined : ACCENTS[typing.held]?.[index];
  const text = accent === undefined ? typing.text : typing.text.slice(0, -1) + accent;
  const spent = typing.held === undefined ? undefined : [typing.held, by ?? typing.held];
  return { text, held: undefined, marked: undefined, spent };
}

/** What one key does, as the real menu would: a held letter opens it, and going on typing keeps the plain one. */
function typed(typing: Typing, key: string, isRepeat: boolean): Typing {
  // A letter still down after its bar closed (a number was typed, or Escape) does not open it again.
  if (isRepeat && typing.spent?.includes(key)) {
    return typing;
  }
  const accents = typing.held === undefined ? undefined : ACCENTS[typing.held];
  if (accents) {
    const count = accents.length;
    if (isRepeat && key.toLowerCase() === typing.held?.toLowerCase()) {
      return typing;
    }
    if (key === "ArrowRight" || key === "ArrowLeft") {
      const step = key === "ArrowRight" ? 1 : -1;
      const from = typing.marked ?? (step > 0 ? -1 : count);
      return { ...typing, marked: (from + step + count) % count };
    }
    if (key === "Enter") {
      return chosen(typing, typing.marked, key);
    }
    if (key === "Escape") {
      return chosen(typing, undefined, key);
    }
    const index = key === "0" ? 9 : Number(key) - 1;
    if (/^[0-9]$/.test(key) && index < count) {
      return chosen(typing, index, key);
    }
  }
  if (isRepeat && ACCENTS[key]) {
    return { ...typing, held: key, marked: undefined };
  }
  if (key === "Backspace") {
    return { text: typing.text.slice(0, -1), held: undefined, marked: undefined };
  }
  if (key.length !== 1) {
    return typing;
  }
  return { text: typing.text + key, held: undefined, marked: undefined };
}

//
// Props.
//

interface LineProps {
  /** What stands before the letter that was just typed. */
  readonly before: string;
  readonly letter: string;
  readonly accents: readonly string[] | undefined;
  readonly marked?: number;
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
  gap-20
  px-8
  pt-20
  pb-8
  bg-surface-1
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
  -start-3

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
  const { before, letter, accents, marked, isBelow, areNumbersBeside, isContrastHigh, onMark, onPick } = props;

  return (
    <Row role="none" className="items-center">
      <Plain>{before}</Plain>
      <Place role="none">
        {accents ? (
          <Beside role="none" $way={isBelow ? "below" : "above"}>
            <AccentBar letter={letter} accents={accents} marked={marked} areNumbersBeside={areNumbersBeside} isContrastHigh={isContrastHigh}
              testID="accent-bar" onMark={index => onMark?.(index)} onPick={index => onPick?.(index)} />
          </Beside>
        ) : null}
      </Place>
      <Plain>{letter}</Plain>
      <Caret role="none" />
    </Row>
  );
};

const Trial: FC = () => {
  const [typing, setTyping] = useState(START);
  const { text, held, marked } = typing;
  const onKeyDown = (event: KeyDownEvent) => setTyping(now => typed(now, event.key, event.repeat));

  return (
    <Page role="none">
      <Field role="textbox" aria-label="A pretend text" aria-activedescendant={held !== undefined && marked !== undefined ? `accent-bar-${marked + 1}` : undefined}
        focusable autoFocus keys={KEYS} onKeyDown={onKeyDown} testID="accent-field">
        <Line before={text.slice(0, -1)} letter={text.slice(-1)} accents={held === undefined ? undefined : ACCENTS[held]} marked={marked}
          onMark={index => setTyping(now => ({ ...now, marked: index }))} onPick={index => setTyping(now => chosen(now, index))} />
      </Field>
      <Hint>Click the field, then hold a, c, e, i, n, o, s, u, y or E. Then a number, a click, or the arrows and Return. Escape keeps the plain letter.</Hint>
    </Page>
  );
};

//
// Entries.
//

const show = (title: string, shown: () => ReactNode) => entry(`Accents: ${title}`, () => <Preview>{shown()}</Preview>, { group: "Desktop/Typing", size: "content" });

export const Try = show("hold a letter", () => <Trial />);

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

export const NumbersBeside = show("the other way, numbers beside", () => (
  <Page role="none">
    <Line before="See you at the caf" letter="e" accents={ACCENTS.e} marked={1} areNumbersBeside />
    <Line before="Ma" letter="n" accents={ACCENTS.n} areNumbersBeside />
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

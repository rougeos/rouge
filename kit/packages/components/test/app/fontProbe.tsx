// The font probe (tests/tools/font-probe/probe.py; T251): one line in each script that our own
// fonts (Inter, Fira Code) lack, at the three weights of the design (400, 500, 600), each beside a
// Latin label. The probe names the face each line is drawn in by drawing the same app again with
// one candidate face as the interface font and comparing the lines' ink. The lines are in
// tests/tools/font-probe/lines.json, which the probe reads too.
//   fp-<key>-<weight>  a line: words without spaces, so that every character is drawn by the
//                      fallback (a space would be drawn by Inter, and by the candidate when the
//                      candidate is the interface font).
//   fp-mixed-<weight>  Latin and Hebrew in one line, the case seen drawn bold (T042): for the
//                      picture only.
//   fp-forms-<key>     the same three Han characters, alone and then with a character that gives
//                      the line a language (kana, bopomofo, Hangul): which regional forms Han is
//                      drawn in when no language is known.
import type { FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import PROBE from "../../../../tests/tools/font-probe/lines.json";

//
// Types.
//

type Weight = "normal" | "medium" | "semibold";

//
// Constants.
//

const WEIGHTS: readonly (readonly [Weight, number])[] = [
  ["normal", 400],
  ["medium", 500],
  ["semibold", 600],
];

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-1
  p-4
  w-full
  h-full
  bg-white
`;

const Line = tiwi.view`
  flex
  flex-row
  items-center
  gap-4
`;

const Label = tiwi.text`
  w-40
  text-sm
  text-secondary
`;

const Sample = tiwi.text`
  text-xl
  text-primary

  ${{
    weight: {
      normal: `font-normal`,
      medium: `font-medium`,
      semibold: `font-semibold`,
    },
  }}
`;

//
// Component.
//

const App: FC = () => (
  <Page>
    {PROBE.lines.flatMap(line => WEIGHTS.map(([weight, value]) => (
      <Line key={`${line.key}-${value}`}>
        <Label>{`${line.name} ${value}`}</Label>
        <Sample $weight={weight} testID={`fp-${line.key}-${value}`}>{line.text}</Sample>
      </Line>
    )))}
    {WEIGHTS.map(([weight, value]) => (
      <Line key={`mixed-${value}`}>
        <Label>{`Latin and Hebrew ${value}`}</Label>
        <Sample $weight={weight} testID={`fp-mixed-${value}`}>{"Title כותרת ארוכה"}</Sample>
      </Line>
    ))}
    {PROBE.forms.map(form => (
      <Line key={`forms-${form.key}`}>
        <Label>{`Han, ${form.name}`}</Label>
        <Sample $weight="normal" testID={`fp-forms-${form.key}`}>{form.text}</Sample>
      </Line>
    ))}
  </Page>
);

render(<App />);

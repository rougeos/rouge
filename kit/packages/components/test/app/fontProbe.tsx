// The font probe (tests/tools/font-probe/probe.py; T251): one line in each script that our own
// fonts (Inter, Commit Mono) lack, at the three weights of the design (400, 500, 600) side by side,
// one row a script, small enough for a laptop's screen. The probe names the face each line is
// drawn in by drawing the same app again with one candidate face as the interface font and
// comparing the lines' ink. The lines are in tests/tools/font-probe/lines.json, which the probe
// reads too.
//   fp-<key>-<weight>  a line: words without spaces, so that every character is drawn by the
//                      fallback (a space would be drawn by Inter, and by the candidate when the
//                      candidate is the interface font).
//   fp-mixed-<weight>  Latin and Hebrew in one line, the case seen drawn bold (T042): for the
//                      picture only.
//   fp-forms-<key>     the same three Han characters, alone and then with a character that gives
//                      the line a language (kana, bopomofo, Hangul): which regional forms Han is
//                      drawn in when no language is known, or in the app's (FONT_PROBE_LANGUAGE).
import type { FC } from "react";
import { setLanguage, type Language } from "@rouge-kit/intl";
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

const ENV = (globalThis as { process?: { env: Record<string, string | undefined> } }).process?.env;

// FONT_PROBE_ONLY (keys, comma-separated) draws those lines alone: a script whose fallback is the
// first the app loads, as in an app with no other. `forms` is the line of the Han characters.
const ONLY = ENV?.FONT_PROBE_ONLY?.split(",");

// FONT_PROBE_LANGUAGE (a BCP 47 tag) is the app's language from its start (T466). No app can be in
// Chinese, Japanese or Korean yet; the tag takes the way to the text engine that an app's own takes.
const LANGUAGE = ENV?.FONT_PROBE_LANGUAGE;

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
  w-44
  text-sm
  text-secondary
`;

const Cell = tiwi.view`
  flex
  flex-row

  ${{
    width: {
      line: `w-64`,
      form: `w-28`,
    },
  }}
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
    {PROBE.lines.filter(line => !ONLY || ONLY.includes(line.key)).map(line => (
      <Line key={line.key}>
        <Label>{line.name}</Label>
        {WEIGHTS.map(([weight, value]) => (
          <Cell key={value} $width="line">
            <Sample $weight={weight} testID={`fp-${line.key}-${value}`}>{line.text}</Sample>
          </Cell>
        ))}
      </Line>
    ))}
    {!ONLY && (
      <Line>
        <Label>{"Latin and Hebrew"}</Label>
        {WEIGHTS.map(([weight, value]) => (
          <Cell key={value} $width="line">
            <Sample $weight={weight} testID={`fp-mixed-${value}`}>{"Title כותרת ארוכה"}</Sample>
          </Cell>
        ))}
      </Line>
    )}
    {(!ONLY || ONLY.includes("forms")) && (
      <Line>
        <Label>{PROBE.forms.map(form => form.key).join(", ")}</Label>
        {PROBE.forms.map(form => (
          <Cell key={form.key} $width="form">
            <Sample $weight="normal" testID={`fp-forms-${form.key}`}>{form.text}</Sample>
          </Cell>
        ))}
      </Line>
    )}
  </Page>
);

if (LANGUAGE) setLanguage(LANGUAGE as Language);
render(<App />);

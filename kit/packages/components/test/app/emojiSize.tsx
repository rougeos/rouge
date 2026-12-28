// Emoji beside text of seven sizes, in monospace text, in fields and at the end of a line
// (test/emoji_size.py). The check starts it with an emoji font of its own.
//   es-line-N, es-plain-N   text of N points: a letter with two emoji, and the letter alone.
//   es-mono-N               es-line-N in monospace text.
//   es-joined               es-line-14 with emoji made of several characters.
//   es-field, es-letters    a field with an emoji, and one with a letter in its place.
//   es-fit, es-wide-W       a line that ends in an emoji, as wide as it asks for, and W points wide.
import type { FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Row } from "../../src/index.ts";

//
// Constants.
//

const SIZES = [12, 13, 14, 16, 20, 24, 28] as const;
const WIDTHS = Array.from({ length: 12 }, (_, i) => 29 + i);

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  items-start
  gap-2
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Line = tiwi(Row)`
  items-start
  gap-4
  h-10
`;

// Of whole points, so that a letter falls on the same part of a pixel in each.
const Cell = tiwi.view`
  flex
  flex-row
  items-start
  w-[120px]
  shrink-0
`;

const Sample = tiwi.text`
  shrink-0
  whitespace-normal
  text-primary-solid

  ${{
    size: {
      pt12: `
        text-[12px]
        leading-[15px]
      `,
      pt13: `
        text-[13px]
        leading-[16px]
      `,
      pt14: `
        text-[14px]
        leading-[17px]
      `,
      pt16: `
        text-[16px]
        leading-[20px]
      `,
      pt20: `
        text-[20px]
        leading-[24px]
      `,
      pt24: `
        text-[24px]
        leading-[29px]
      `,
      pt28: `
        text-[28px]
        leading-[34px]
      `,
    },
    mono: `font-mono`,
  }}
`;

const Field = tiwi.input`
  w-[160px]
  p-2
  text-[14px]
  leading-[17px]
  text-primary-solid
`;

//
// Component.
//

const App: FC = () => {
  return (
    <Page>
      {SIZES.map(size => (
        <Line key={size}>
          <Cell><Sample $size={`pt${size}`} testID={`es-line-${size}`}>H😀😀</Sample></Cell>
          <Cell><Sample $size={`pt${size}`} testID={`es-plain-${size}`}>H</Sample></Cell>
          <Cell><Sample $mono $size={`pt${size}`} testID={`es-mono-${size}`}>H😀😀</Sample></Cell>
        </Line>
      ))}
      <Line>
        <Cell><Sample $size="pt14" testID="es-joined">H👩‍🚀👍🏽</Sample></Cell>
        <Cell><Sample $size="pt14" testID="es-fit">HH 😀</Sample></Cell>
      </Line>
      <Line>
        {WIDTHS.map(w => (
          <Sample key={w} $size="pt14" testID={`es-wide-${w}`} style={{ w }}>HH 😀</Sample>
        ))}
      </Line>
      <Line>
        <Field testID="es-field" aria-label="With an emoji" defaultValue="H 😀" />
        <Field testID="es-letters" aria-label="With letters" defaultValue="H H" />
      </Line>
    </Page>
  );
};

render(<App />);

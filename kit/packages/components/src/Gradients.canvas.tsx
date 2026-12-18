// Gradients: every direction (T151). Each of CSS's eight directions and four angles (one negative,
// one in radians, one in turns), black to white, on a square and on a box twice as wide as it is
// tall: a corner's angle follows the box's proportions in CSS, so only the wide box shows whether a
// corner is drawn as CSS draws it. test/gradients.mjs compares the pixels with a browser's drawing
// of the same CSS (sampled into test/fixtures/gradients-browser.json).
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Text } from "./text.tsx";


//
// Constants.
//

export const GRADIENTS = ["to-t", "to-tr", "to-r", "to-br", "to-b", "to-bl", "to-l", "to-tl", "30", "-45", "1rad", "0.3turn"] as const;
const LABELS: Partial<Record<(typeof GRADIENTS)[number], string>> = { "-45": "-bg-linear-45", "1rad": "bg-linear-[1rad]", "0.3turn": "bg-linear-[0.3turn]" };

//
// Style.
//

const Swatch = tiwi.view`
  from-black
  to-white

  ${{
    shape: {
      square: `
        w-24
        h-24
      `,
      wide: `
        w-48
        h-24
      `,
    },
    dir: {
      "to-t": "bg-linear-to-t",
      "to-tr": "bg-linear-to-tr",
      "to-r": "bg-linear-to-r",
      "to-br": "bg-linear-to-br",
      "to-b": "bg-linear-to-b",
      "to-bl": "bg-linear-to-bl",
      "to-l": "bg-linear-to-l",
      "to-tl": "bg-linear-to-tl",
      "30": "bg-linear-30",
      "-45": "-bg-linear-45",
      "1rad": "bg-linear-[1rad]",
      "0.3turn": "bg-linear-[0.3turn]",
    },
  }}
`;

const Cell = tiwi.view`
  flex
  flex-col
  gap-1
`;

const Page = tiwi.view`
  flex
  flex-col
  gap-6
  p-6
  bg-surface-1
`;

const Shelf = tiwi.view`
  flex
  flex-row
  flex-wrap
  gap-4
  w-[1180px]
`;

//
// Entries.
//

export const EveryDirection = entry("Gradients: every direction", () => (
  <Page>
    {(["square", "wide"] as const).map((shape) => (
      <Shelf key={shape}>
        {GRADIENTS.map((d) => (
          <Cell key={d}>
            <Swatch $shape={shape} $dir={d} testID={`grad-${shape}-${d}`} />
            <Text $tone="secondary">{LABELS[d] ?? `bg-linear-${d}`}</Text>
          </Cell>
        ))}
      </Shelf>
    ))}
  </Page>
), { group: "Foundations/Color", size: "content" });

// The single characters new in Emoji 18.0, each beside an older emoji (test/new_emoji.py). The check
// starts it with an emoji font of its own, in which the two of a pair (newEmoji.json) have the same
// glyph, so the two boxes of a row are the same picture when both are drawn from that font.
//   ne-new-CODE, ne-old-CODE   the row of the new character CODE: one character alone in each box.
import type { FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import PAIRS from "./newEmoji.json";

//
// Constants.
//

const drawn = (code: string) => String.fromCodePoint(Number.parseInt(code, 16));

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-2
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Pair = tiwi.view`
  flex
  flex-row
  gap-2
`;

const Box = tiwi.view`
  flex
  flex-row
  items-center
  justify-center
  w-10
  h-10
  shrink-0
`;

const Character = tiwi.text`
  text-2xl
  text-primary
`;

//
// Component.
//

const App: FC = () => {
  return (
    <Page>
      {PAIRS.map(pair => (
        <Pair key={pair.new}>
          <Box testID={`ne-new-${pair.new}`}><Character>{drawn(pair.new)}</Character></Box>
          <Box testID={`ne-old-${pair.new}`}><Character>{drawn(pair.old)}</Character></Box>
        </Pair>
      ))}
    </Page>
  );
};

render(<App />);

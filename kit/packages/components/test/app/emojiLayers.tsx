// One emoji on white and on black (test/emoji_layers.py). The check starts it with an emoji font of
// its own, made of colored layers, and reads each pixel's coverage from the two pictures.
//   el-white, el-black   a box with the emoji alone, on that color.
import type { FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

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

const Box = tiwi.view`
  flex
  flex-row
  items-center
  justify-center
  w-12
  h-12
  shrink-0
  bg-white
  ${{ black: `bg-black` }}
`;

const Emoji = tiwi.text`
  text-2xl
  text-primary
`;

//
// Component.
//

const App: FC = () => {
  return (
    <Page>
      <Box testID="el-white"><Emoji>😀</Emoji></Box>
      <Box testID="el-black" $black><Emoji>😀</Emoji></Box>
    </Page>
  );
};

render(<App />);

// A color and a size on the same spring (../color_motion.py, T2346): everything turns at the press
// of "go", on a spring slow enough to be read on its way.
//   cm-size      20 px wide, then 220: how far the spring is.
//   cm-fill      black, then white.
//   cm-fill-ink  the text colors as fills (secondary, then primary): tokens that are partly clear.
//   cm-ink       letters, black then white.
//   cm-ink-token letters, secondary then primary.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button } from "../../src/index.ts";

//
// Constants.
//

const SPRING: [number, number] = [4, 0];
const LETTERS = "████";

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
  bg-[#808080]
`;

const Size = tiwi.view`
  h-6
  bg-[#000000]

  ${{
    at: {
      start: `w-[20px]`,
      end: `w-[220px]`,
    },
  }}
`;

const Fill = tiwi.view`
  w-10
  h-6

  ${{
    at: {
      start: `bg-[#000000]`,
      end: `bg-[#ffffff]`,
    },
  }}
`;

const TokenFill = tiwi.view`
  w-10
  h-6

  ${{
    at: {
      start: `bg-secondary`,
      end: `bg-primary`,
    },
  }}
`;

const Ink = tiwi.text`
  text-xl

  ${{
    at: {
      start: `text-[#000000]`,
      end: `text-[#ffffff]`,
    },
  }}
`;

const TokenInk = tiwi.text`
  text-xl

  ${{
    at: {
      start: `text-secondary`,
      end: `text-primary`,
    },
  }}
`;

//
// Component.
//

const App: FC = () => {
  const [isOn, setOn] = useState(false);

  return (
    <Page>
      <Button testID="cm-go" onPress={() => setOn(!isOn)}>Go</Button>
      <Size testID="cm-size" spring={SPRING} $at={isOn ? "end" : "start"} />
      <Fill testID="cm-fill" spring={SPRING} $at={isOn ? "end" : "start"} />
      <TokenFill testID="cm-fill-ink" spring={SPRING} $at={isOn ? "end" : "start"} />
      <Ink testID="cm-ink" spring={SPRING} $at={isOn ? "end" : "start"}>{LETTERS}</Ink>
      <TokenInk testID="cm-ink-token" spring={SPRING} $at={isOn ? "end" : "start"}>{LETTERS}</TokenInk>
    </Page>
  );
};

render(<App />);

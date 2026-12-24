// A blurred panel inside groups that fade, tilt or stretch (test/blur_layers.py). Each line is one
// case, three cells over the same striped picture, so that the check compares them pixel by pixel:
//   bl-<case>-without   the cell without the moving group;
//   bl-<case>-rest      the group at rest: whole, upright;
//   bl-<case>-held      the group held part way.
import type { FC, ReactNode } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const STRIPES = Array.from({ length: 24 }, (_, i) => i);
const FADED = { opacity: 0.5 };
const TILTED = { rotateX: 35, perspective: 300 };
const STRETCHED = { scaleY: 0.7 };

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
  bg-white
`;

const Line = tiwi.view`
  flex
  flex-row
  gap-2
  shrink-0
`;

const Cell = tiwi.view`
  relative
  overflow-hidden
  w-[192px]
  h-[120px]
  shrink-0
  bg-[linear-gradient(to_right,#e04030_0%,#3060e0_100%)]
`;

const Stripe = tiwi.view`
  w-full
  h-[2px]
  bg-black
`;

const Group = tiwi.view`
  absolute
  inset-0
`;

const Panel = tiwi.view`
  absolute
  left-[46px]
  top-[30px]
  w-[100px]
  h-[60px]
  rounded-[12px]
  bg-white/30
  dark:bg-black/30
  backdrop-blur-[8px]

  ${{
    vivid: "backdrop-saturate-200",
    low: `
      left-[20px]
      top-[14px]
    `,
  }}
`;

const Box = tiwi.view`
  absolute
  left-[76px]
  top-[44px]
  w-[40px]
  h-[16px]
  bg-[#20a040]
`;

//
// Component.
//

const Picture: FC<{ readonly name: string; readonly children?: ReactNode }> = props => {
  const { name, children } = props;
  return (
    <Cell testID={`bl-${name}`}>
      {STRIPES.map(i => <Stripe key={i} style={{ abs: [0, i * 5] }} />)}
      {children}
    </Cell>
  );
};

const App: FC = () => {
  return (
    <Page>
      <Line>
        <Picture name="fade-without" />
        <Picture name="fade-rest"><Group><Panel $vivid /><Box /></Group></Picture>
        <Picture name="fade-held"><Group style={FADED}><Panel $vivid /><Box /></Group></Picture>
      </Line>
      <Line>
        <Picture name="within-without" />
        <Picture name="within-rest"><Group><Group><Panel /></Group></Group></Picture>
        <Picture name="within-held"><Group style={FADED}><Group style={FADED}><Panel /></Group></Group></Picture>
      </Line>
      <Line>
        <Picture name="over-without"><Group style={FADED}><Panel $low /></Group></Picture>
        <Picture name="over-rest"><Group style={FADED}><Panel $low /></Group><Group><Panel /></Group></Picture>
        <Picture name="over-held"><Group style={FADED}><Panel $low /></Group><Group style={FADED}><Panel /></Group></Picture>
      </Line>
      <Line>
        <Picture name="tilt-without" />
        <Picture name="tilt-rest"><Group><Panel /></Group></Picture>
        <Picture name="tilt-held"><Group style={TILTED}><Panel /></Group></Picture>
      </Line>
      <Line>
        <Picture name="stretch-without" />
        <Picture name="stretch-rest"><Group><Panel /></Group></Picture>
        <Picture name="stretch-held"><Group style={STRETCHED}><Panel /></Group></Picture>
      </Line>
    </Page>
  );
};

render(<App />);

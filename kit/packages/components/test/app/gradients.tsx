// Gradients of several stops (test/gpu_pictures.py): the GPU painter draws a linear gradient as one
// part for each pair of stops, each over its own stretch of the box. The stops are translucent, so
// that a pixel two parts draw comes out darker and one that no part draws lighter.
//   Ramps    three stops; the first two of three at the same place; three well inside the box;
//            four; eight, two of them at the same place. Each down, across, toward a corner and at
//            160 degrees.
//   Shapes   rounded; much larger than the element that clips it; in a scroller, which the check
//            scrolls (gr-scroll, with no scroll bar, which would fade between two pictures); turned
//            by half (the CPU painter turns by quarters only, and draws any other angle upright);
//            shrunk; in a group at half opacity.
//   Thin     boxes thinner than the stretch between two stops, down to a pixel, along the gradient
//            and across it.
import type { FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const RAMPS = ["three", "step", "inset", "four", "eight"] as const;
const DIRECTIONS = ["down", "across", "corner", "angle"] as const;

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-3
  p-4
  w-full
  h-full
  bg-white
`;

const Line = tiwi.view`
  flex
  flex-row
  gap-3
  items-start
  shrink-0
`;

const Ramp = tiwi.view`
  w-[100px]
  h-[72px]
  shrink-0

  ${{
    ramp: {
      "three down": "bg-[linear-gradient(to_bottom,#c02020cc_0%,#2040c033_50%,#108040cc_100%)]",
      "three across": "bg-[linear-gradient(to_right,#c02020cc_0%,#2040c033_50%,#108040cc_100%)]",
      "three corner": "bg-[linear-gradient(to_bottom_right,#c02020cc_0%,#2040c033_50%,#108040cc_100%)]",
      "three angle": "bg-[linear-gradient(160deg,#c02020cc_0%,#2040c033_50%,#108040cc_100%)]",
      "step down": "bg-[linear-gradient(to_bottom,#c02020cc_50%,#2040c033_50%,#108040cc_100%)]",
      "step across": "bg-[linear-gradient(to_right,#c02020cc_50%,#2040c033_50%,#108040cc_100%)]",
      "step corner": "bg-[linear-gradient(to_bottom_right,#c02020cc_50%,#2040c033_50%,#108040cc_100%)]",
      "step angle": "bg-[linear-gradient(160deg,#c02020cc_50%,#2040c033_50%,#108040cc_100%)]",
      "inset down": "bg-[linear-gradient(to_bottom,#c02020cc_20%,#2040c033_45%,#108040cc_70%)]",
      "inset across": "bg-[linear-gradient(to_right,#c02020cc_20%,#2040c033_45%,#108040cc_70%)]",
      "inset corner": "bg-[linear-gradient(to_bottom_right,#c02020cc_20%,#2040c033_45%,#108040cc_70%)]",
      "inset angle": "bg-[linear-gradient(160deg,#c02020cc_20%,#2040c033_45%,#108040cc_70%)]",
      "four down": "bg-[linear-gradient(to_bottom,#c02020cc_0%,#2040c033_25%,#c0a02066_70%,#108040cc_100%)]",
      "four across": "bg-[linear-gradient(to_right,#c02020cc_0%,#2040c033_25%,#c0a02066_70%,#108040cc_100%)]",
      "four corner": "bg-[linear-gradient(to_bottom_right,#c02020cc_0%,#2040c033_25%,#c0a02066_70%,#108040cc_100%)]",
      "four angle": "bg-[linear-gradient(160deg,#c02020cc_0%,#2040c033_25%,#c0a02066_70%,#108040cc_100%)]",
      "eight down": "bg-[linear-gradient(to_bottom,#c02020cc_0%,#2040c033_10%,#c0a02066_22%,#108040cc_40%,#c02020cc_41%,#2040c033_66%,#c0a02066_66%,#108040cc_100%)]",
      "eight across": "bg-[linear-gradient(to_right,#c02020cc_0%,#2040c033_10%,#c0a02066_22%,#108040cc_40%,#c02020cc_41%,#2040c033_66%,#c0a02066_66%,#108040cc_100%)]",
      "eight corner": "bg-[linear-gradient(to_bottom_right,#c02020cc_0%,#2040c033_10%,#c0a02066_22%,#108040cc_40%,#c02020cc_41%,#2040c033_66%,#c0a02066_66%,#108040cc_100%)]",
      "eight angle": "bg-[linear-gradient(160deg,#c02020cc_0%,#2040c033_10%,#c0a02066_22%,#108040cc_40%,#c02020cc_41%,#2040c033_66%,#c0a02066_66%,#108040cc_100%)]",
    },
  }}
`;

const Rounded = tiwi(Ramp)`
  rounded-3xl
`;

const Clip = tiwi.view`
  relative
  w-[100px]
  h-[72px]
  shrink-0
  overflow-hidden
`;

const Behind = tiwi(Ramp)`
  absolute
  -left-[140px]
  -top-[640px]
  w-[500px]
  h-[1600px]
`;

const Scroller = tiwi.scroll`
  w-[100px]
  h-[72px]
  shrink-0
`;

const Tall = tiwi(Ramp)`
  h-[900px]
`;

const Turned = tiwi(Ramp)`
  rotate-180
`;

const Shrunk = tiwi(Ramp)`
  scale-75
`;

const Group = tiwi.view`
  shrink-0
  opacity-50
`;

const Thin = tiwi(Ramp)`
  ${{
    size: {
      hair: "h-px",
      thin: "h-[3px]",
      post: `
        w-px
        h-[40px]
      `,
      bar: `
        w-[3px]
        h-[40px]
      `,
    },
  }}
`;

//
// Component.
//

const App: FC = () => {
  return (
    <Page>
      {DIRECTIONS.map(direction => (
        <Line key={direction}>
          {RAMPS.map(ramp => <Ramp key={ramp} $ramp={`${ramp} ${direction}`} />)}
          <Rounded $ramp={`four ${direction}`} />
          <Clip><Behind $ramp={`eight ${direction}`} /></Clip>
        </Line>
      ))}
      <Line>
        <Scroller testID="gr-scroll" scrollBar={false}><Tall $ramp="eight down" /></Scroller>
        <Scroller testID="gr-scroll-angle" scrollBar={false}><Tall $ramp="eight angle" /></Scroller>
        <Turned $ramp="four corner" />
        <Shrunk $ramp="four angle" />
        <Group><Ramp $ramp="four corner" /></Group>
        <Group><Turned $ramp="eight down" /></Group>
      </Line>
      <Line>
        {DIRECTIONS.map(direction => (
          <Line key={direction}>
            <Thin $ramp={`four ${direction}`} $size="hair" />
            <Thin $ramp={`eight ${direction}`} $size="post" />
            <Thin $ramp={`four ${direction}`} $size="bar" />
          </Line>
        ))}
        <Thin $ramp="eight angle" $size="thin" />
      </Line>
    </Page>
  );
};

render(<App />);

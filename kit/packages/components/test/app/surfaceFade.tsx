// A trial (T2491): a plate that is a shell surface's material comes and goes slowly over black and
// white stripes, or is held part way (surface_fade.py). MATERIAL_STATE holds "none", "whole", "held".
import { readFileSync } from "node:fs";
import { useEffect, useState, type FC } from "react";
import { render, ShellSurface } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const STATE = process.env.MATERIAL_STATE ?? "";
const STRIPES = Array.from({ length: 30 }, (_, i) => i);
const HELD = { opacity: 0.5, blur: 8 };

//
// Style.
//

const Background = tiwi.view`
  w-full
  h-full
  bg-white
`;

const Stripe = tiwi.view`
  w-[8px]
  h-full
  bg-black
`;

const Room = tiwi.view`
  w-[300px]
  h-[180px]
  p-[30px]
`;

const Plate = tiwi.view`
  w-[240px]
  h-[96px]
  rounded-2xl
  corner-continuous
  bg-chrome
  translucent:bg-material

  ${{
    slow: `
      enter-scale
      exit-scale
      blur-fade
      duration-3000
    `,
  }}
`;

//
// Component.
//

const read = (before: string): string => {
  try {
    return readFileSync(STATE, "utf8").trim();
  } catch {
    return before;
  }
};

const App: FC = () => {
  const [state, setState] = useState(() => read("none"));
  useEffect(() => {
    const timer = setInterval(() => setState(read), 30);
    return () => clearInterval(timer);
  }, []);

  return (
    <>
      <ShellSurface name="background" level="background">
        <Background>{STRIPES.map(i => <Stripe key={i} style={{ abs: [i * 16, 0] }} />)}</Background>
      </ShellSurface>
      <ShellSurface name="panel" level="aboveAll" edge="top" align="center" offset={20}>
        <Room>
          {state === "whole" ? <Plate key="whole" isWindowMaterial $slow testID="plate" /> : null}
          {state === "held" ? <Plate key="held" isWindowMaterial style={HELD} testID="held" /> : null}
        </Room>
      </ShellSurface>
    </>
  );
};

render(<App />);

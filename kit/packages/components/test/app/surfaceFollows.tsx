// The program of test/surface_follows.py: over black and white stripes, a plate that is a shell surface's
// material fades in, grows and loses a blurred edge over three seconds, and leaves so. The file that
// PLATE_STATE names says whether it is there: "none" or "whole".
import { readFileSync } from "node:fs";
import { useEffect, useState, type FC } from "react";
import { render, ShellSurface } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const STATE = process.env.PLATE_STATE ?? "";
const STRIPES = Array.from({ length: 30 }, (_, i) => i);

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
  shadow-menu
  enter-scale
  exit-scale
  blur-fade
  duration-3000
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
        <Room>{state === "whole" ? <Plate isWindowMaterial testID="plate" /> : null}</Room>
      </ShellSurface>
    </>
  );
};

render(<App />);

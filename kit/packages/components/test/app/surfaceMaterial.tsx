// A shell surface whose background is the material (test/surface_material.py; docs/shell-surfaces.md,
// "The material", T1068). What is shown is read every 50 ms from the file MATERIAL_STATE, a State
// below. Under everything is a background of two flat colors, red at the start and blue at the end,
// that meet at the display's middle; over it, in the middle, a plate of 200 by 120 points with 30 of
// room around it, so that what the material must show is known.
import { readFileSync } from "node:fs";
import { useEffect, useState, type FC } from "react";
import { render, ShellSurface } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const STATE = process.env.MATERIAL_STATE ?? "";

interface State {
  readonly isShown: boolean;
  readonly hasShadow?: boolean;
  /** In the surface of the display's size, half a point lower: between whole points, where a plate
   * centered in an odd room lies. */
  readonly isBetween?: boolean;
  /** 40 points further to the end, where it goes on a curve. */
  readonly isAside?: boolean;
  /** Corners that are quarter circles, which the compositor does not draw. */
  readonly isCircular?: boolean;
  /** The plate is in a surface of the display's size, `whole`, and not in one of its own size, `panel`. */
  readonly isWhole?: boolean;
  /** The display that surface names; none: the main one. */
  readonly display?: string;
}

//
// Style.
//

const Background = tiwi.view`
  flex-row
  w-full
  h-full
`;

const Start = tiwi.view`
  grow
  bg-[#ff0000]
`;

const End = tiwi.view`
  grow
  bg-[#0000ff]
`;

const Whole = tiwi.view`
  items-center
  w-full
  h-full
  pt-[20px]

  ${{
    between: "pt-[20.5px]",
  }}
`;

const Room = tiwi.view`
  flex-row
  w-[300px]
  p-[30px]
`;

// What pushes the plate: wider on a curve, which the plate follows.
const Gap = tiwi.view`
  w-0
  transition-all
  duration-500

  ${{
    wide: "w-[40px]",
  }}
`;

const Plate = tiwi.view`
  w-[200px]
  h-[120px]
  rounded-[20px]
  bg-chrome
  translucent:bg-material

  ${{
    shadowed: "shadow-floating",
    corners: {
      continuous: "corner-continuous",
      circular: "",
    },
  }}
`;

//
// Component.
//

const readState = (before: State): State => {
  try {
    const text = readFileSync(STATE, "utf8");
    return JSON.stringify(before) === JSON.stringify(JSON.parse(text)) ? before : (JSON.parse(text) as State);
  } catch {
    // Not written yet.
    return before;
  }
};

const App: FC = () => {
  const [state, setState] = useState(() => readState({ isShown: false }));
  useEffect(() => {
    const timer = setInterval(() => setState(readState), 50);
    return () => clearInterval(timer);
  }, []);
  const { isShown, hasShadow = false, isAside = false, isCircular = false, isWhole = false, isBetween = false, display } = state;
  const plate = (
    <Room>
      <Gap $wide={isAside} />
      <Plate isWindowMaterial $shadowed={hasShadow} $corners={isCircular ? "circular" : "continuous"} testID="plate" />
    </Room>
  );

  return (
    <>
      <ShellSurface name="background" level="background">
        <Background>
          <Start />
          <End />
        </Background>
      </ShellSurface>
      {isShown && !isWhole && (
        <ShellSurface name="panel" level="aboveAll" edge="top" align="center" offset={20}>
          {plate}
        </ShellSurface>
      )}
      {isShown && isWhole && (
        <ShellSurface name="whole" level="aboveAll" display={display}>
          <Whole $between={isBetween}>{plate}</Whole>
        </ShellSurface>
      )}
    </>
  );
};

render(<App />);

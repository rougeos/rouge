// What stands behind the lock screen's letters so that they hold over a picture that is bright, or partly
// so (T2743): copies of the same letters in the opposite tone, spread a little around them and blurred as
// one, so that the shade has their shape and the picture stays as it is between them and away from them.
// How strong it is comes with the letters' ink (lockInk.ts); with none needed, there is nothing here.
import { use, type FC, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { LockInk, useInk, type InkText } from "./lockInk.ts";

//
// Constants.
//

/** The ways a copy is moved from the letters, as shares of the spread. */
const AROUND = [[1, 0], [0.7, 0.7], [0, 1], [-0.7, 0.7], [-1, 0], [-0.7, -0.7], [0, -1], [0.7, -0.7]] as const;
/** The layers of each, in points: how far the copies are spread, how far they are blurred, how dark they
 *  are, and how many copies lie on one another (each adds to the dark). */
const SOFT = { large: { spread: 3, blur: 8, opacity: 0.95, stack: 1 }, small: { spread: 2.5, blur: 3, opacity: 1, stack: 4 } } as const;
const EDGE = { large: { spread: 3, blur: 0, opacity: 1, stack: 1 }, small: { spread: 1.5, blur: 0, opacity: 1, stack: 1 } } as const;
/** How far the shade may reach past the letters, in points. */
const ROOM = 32;

//
// Props.
//

interface LockShadeProps {
  readonly text: InkText;
  /** The letters again, in the tone opposite to theirs. */
  readonly copy: ReactNode;
  readonly children: ReactNode;
}

//
// Style.
//

const Layout = tiwi.view`
  relative
`;

const Plate = tiwi.view`
  absolute
  rounded-[10px]
  corner-continuous
  bg-[#303033]
`;

const Shade = tiwi.view`
  absolute
`;

const Copy = tiwi.view`
  absolute
  flex
  flex-col
  items-center
  justify-center
`;

//
// Component.
//

export const LockShade: FC<LockShadeProps> = props => {
  const { text, copy, children } = props;
  const setting = use(LockInk)?.setting;
  const ink = useInk(text);
  const isLarge = text === "clock";
  const size = isLarge ? "large" : "small";
  const strength = setting !== undefined ? 1 : ink?.shade ?? 0;
  // The line under the field takes no plate, for Reduce Transparency either: it stays a line of text, with a
  // solid edge.
  const hasPlate = setting === "opaque" && text !== "line";
  const layers = setting === "contrast" ? [SOFT, EDGE] : setting === "opaque" ? (hasPlate ? [] : [EDGE]) : strength > 0 ? [SOFT] : [];
  if (!hasPlate && layers.length === 0) { return children; }

  // `abs`: start, top, end, bottom.
  return (
    <Layout role="none">
      {hasPlate ? <Plate role="none" style={{ abs: isLarge ? [-20, 6, -20, 2] : [-10, -2, -10, -2] }} /> : undefined}
      {layers.map(layer => {
        const { spread, blur, opacity, stack } = layer[size];

        return (
          <Shade key={blur} role="none" aria-hidden style={{ abs: [-ROOM, -ROOM, -ROOM, -ROOM], opacity: opacity * strength, ...(blur ? { blur } : {}) }}>
            {Array.from({ length: stack }, (_, i) => AROUND.map(([x, y]) => (
              <Copy key={`${i}:${x}:${y}`} role="none" style={{ abs: [ROOM + x * spread, ROOM + y * spread, ROOM - x * spread, ROOM - y * spread] }}>{copy}</Copy>
            )))}
          </Shade>
        );
      })}
      {children}
    </Layout>
  );
};

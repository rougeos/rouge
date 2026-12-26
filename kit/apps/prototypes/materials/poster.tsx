// A poster (T061): no image element yet, so blocks of colour, large type and fine lines stand in
// for photos behind the materials.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

type Hue = "red" | "orange" | "yellow" | "green" | "teal" | "blue" | "indigo" | "pink" | "black" | "white";

//
// Constants.
//

const HUES: Hue[] = ["red", "orange", "yellow", "green", "teal", "blue", "indigo", "pink", "black", "white"];
const LINES = Array.from({ length: 24 }, (_, i) => i);

//
// Props.
//

interface PosterProps {
  readonly w: number;
  readonly h: number;
  readonly seed?: number;
  readonly label?: string;
}

//
// Style.
//

const Frame = tiwi.view`
  bg-linear-to-br
  from-sky-300
  via-rose-200
  to-amber-200
`;

const Swatch = tiwi.view`
  rounded-lg

  ${{
    hue: {
      red: "bg-red-500",
      orange: "bg-orange-400",
      yellow: "bg-yellow-300",
      green: "bg-emerald-500",
      teal: "bg-teal-400",
      blue: "bg-blue-600",
      indigo: "bg-indigo-500",
      pink: "bg-pink-500",
      black: "bg-neutral-900",
      white: "bg-white",
    },
  }}
`;

const Strip = tiwi.view`
  flex
  flex-row
`;

const Hairline = tiwi.view`
  w-px
  h-[18px]
  bg-neutral-900
`;

const Gap = tiwi.view`
  w-[3px]
  h-[18px]
`;

const Title = tiwi.text`
  text-4xl
  font-bold
  text-neutral-900
`;

//
// Component.
//

/** A poster `w` by `h`: blocks of colour, large type, and a band of 1 pt lines. Assistive technology
 *  is told its title only; an empty label is no title. */
export const Poster: FC<PosterProps> = props => {
  const { w, h, seed = 0, label = "Materials" } = props;
  const cols = Math.max(2, Math.round(w / 90)), rows = Math.max(2, Math.round(h / 90));
  const cw = w / cols, rh = h / rows;
  return (
    <Frame role="none" style={{ abs: [0, 0], w, h, clip: true }}>
      {Array.from({ length: cols * rows }, (_, i) => {
        const c = i % cols, r = Math.floor(i / cols), k = (i * 7 + seed * 3) % HUES.length;
        const s = 0.35 + ((i * 13 + seed) % 5) * 0.1;
        return <Swatch key={i} role="none" $hue={HUES[k]!} style={{ abs: [c * cw + cw * (1 - s) / 2, r * rh + rh * (1 - s) / 2], w: cw * s, h: rh * s }} />;
      })}
      <Strip role="none" style={{ abs: [0, h * 0.42], w, h: 18 }}>
        {LINES.map((i) => <Strip key={i} role="none"><Hairline role="none" /><Gap role="none" /></Strip>)}
      </Strip>
      {label === "" ? null : <Title style={{ abs: [w * 0.08, h * 0.55] }}>{label}</Title>}
    </Frame>
  );
};

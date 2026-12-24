// One space of a control, drawn over it in color with its number in points (T454): orange where
// the review changes it, blue where it stays. Nothing while the spaces are hidden
// (SpacesShownContext). It is placed in a box with no border of its own.
import { useContext, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { SpacesShownContext, useIsChanged, type Measures } from "./measures.ts";

//
// Constants.
//

/** The number's box: wide enough for two digits, as tall as its line. */
const NUMBER = { width: 16, height: 9 };

//
// Props.
//

interface SpaceMarkProps {
  /** The space, in points. */
  readonly value: number;
  /** The measure it draws, when the review changes it on some side. */
  readonly change?: keyof Measures;
  /** Where the mark is held in its box; a side that is not given is free. */
  readonly left?: number;
  readonly top?: number;
  readonly right?: number;
  readonly bottom?: number;
  readonly width?: number;
  readonly height?: number;
  /** Where the number is, from the mark. None where there is no room for it: another mark, with no
   *  height of its own, has it then. */
  readonly number?: "above" | "below" | "start" | "end";
}

//
// Style.
//

const Mark = tiwi.view`
  ${{
    changed: {
      yes: "bg-[#f9731680]",
      no: "bg-[#3b82f659]",
    },
  }}
`;

const Number = tiwi.text`
  text-[9px]
  leading-[9px]
  font-semibold

  ${{
    changed: {
      yes: `
        text-[#c2410c]
        dark:text-[#fdba74]
      `,
      no: `
        text-[#1d4ed8]
        dark:text-[#93c5fd]
      `,
    },
    number: {
      above: "text-center",
      below: "text-center",
      start: "text-end",
      end: "text-start",
    },
  }}
`;

//
// Component.
//

export const SpaceMark: FC<SpaceMarkProps> = props => {
  const { value, change, left, top, right, bottom, width, height, number } = props;
  const shown = useContext(SpacesShownContext);
  const isChanged = useIsChanged(change);
  if (shown === "hidden") {
    return undefined;
  }
  const middle = ((width ?? 0) - NUMBER.width) / 2;
  const level = ((height ?? 0) - NUMBER.height) / 2;
  const places = {
    above: [middle, -NUMBER.height, null, null],
    below: [middle, null, null, -NUMBER.height],
    start: [-NUMBER.width - 2, level, null, null],
    end: [null, level, -NUMBER.width - 2, null],
  };
  const changed = isChanged && shown === "changes" ? "yes" : "no";
  return (
    <Mark role="none" $changed={changed} style={{ abs: [left ?? null, top ?? null, right ?? null, bottom ?? null], w: width, h: height }}>
      {number === undefined ? undefined : (
        <Number role="none" $changed={changed} $number={number} style={{ abs: places[number], w: NUMBER.width }}>{String(value)}</Number>
      )}
    </Mark>
  );
};

// Boxes that clip their content and cast a shadow (T1047), in the arrangements a box can have:
// each with its shadow and, beside it, without one. A shadow changes nothing but what is outside
// the box: the content has the same places and the same rounded cut in both. Read by
// test/clipped-shadow.mjs.
import type { FC, ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Text } from "./text.tsx";

//
// Props.
//

interface PairProps {
  readonly name: string;
  readonly layout: "column" | "row" | "placed" | "least" | "most" | "bordered" | "wrapped" | "shaped" | "floating" | "squeezed";
  /** The box's content, its ids starting with `id`. */
  readonly children: (id: string) => ReactNode;
}

//
// Style.
//

const Pairs = tiwi.view`
  flex
  flex-row
  flex-wrap
  gap-4
  p-4
  w-[1500px]
`;

const Pair = tiwi.view`
  flex
  flex-row
  gap-4
`;

// Room for the shadow, cut at the plate's edge: no plate has any of the next one's. All of them fit
// in one snapshot, which is 1096 pt high at most.
const Plate = tiwi.view`
  flex
  flex-col
  items-start
  p-[40px]
  w-[300px]
  overflow-hidden
  bg-[#808080]

  ${{
    layout: {
      floating: "h-[150px]",
      squeezed: "h-[140px]",
    },
  }}
`;

const Box = tiwi.view`
  overflow-hidden
  rounded-2xl
  corner-continuous
  bg-surface-1

  ${{
    shadow: "shadow-dialog",
    layout: {
      column: `
        flex
        flex-col
        gap-2
        p-3
      `,
      row: `
        flex
        flex-row
        items-center
        justify-between
        gap-3
        px-4
        w-[220px]
        h-[70px]
      `,
      placed: `
        w-[220px]
        h-[120px]
      `,
      least: `
        flex
        flex-col
        w-[180px]
        min-h-[110px]
      `,
      most: `
        flex
        flex-col
        w-[180px]
        max-h-[90px]
      `,
      bordered: `
        w-[200px]
        h-[100px]
        border-4
        border-line-3
      `,
      wrapped: `
        flex
        flex-row
        flex-wrap
        gap-2
        p-2
        w-[150px]
      `,
      shaped: `
        flex
        flex-col
        items-center
        justify-end
        w-full
        aspect-video
      `,
      floating: `
        absolute
        start-[40px]
        top-[40px]
        flex
        flex-col
        w-[180px]
        p-2
      `,
      squeezed: `
        flex
        flex-col
        shrink
        gap-2
        w-[180px]
      `,
    },
  }}
`;

const Red = tiwi.view`
  bg-[#d02020]

  ${{
    size: {
      small: `
        w-[60px]
        h-[24px]
      `,
      tall: `
        shrink-0
        w-full
        h-[160px]
      `,
      rest: `
        flex-1
        h-[24px]
      `,
      grown: "flex-1",
      side: `
        w-[24px]
        h-full
      `,
      half: `
        w-1/2
        h-1/2
      `,
      whole: `
        w-full
        h-full
      `,
    },
  }}
`;

const EndCorner = tiwi.view`
  absolute
  end-0
  bottom-0
  w-[50px]
  h-[30px]
  bg-[#2040d0]
`;

//
// Component.
//

const ClippedPair: FC<PairProps> = props => {
  const { name, layout, children } = props;
  const plate = layout === "floating" || layout === "squeezed" ? layout : undefined;

  return (
    <Pair>
      <Plate $layout={plate} testID={`${name}-cast-plate`}><Box $shadow $layout={layout} testID={`${name}-cast`}>{children(`${name}-cast`)}</Box></Plate>
      <Plate $layout={plate} testID={`${name}-plain-plate`}><Box $layout={layout} testID={`${name}-plain`}>{children(`${name}-plain`)}</Box></Plate>
    </Pair>
  );
};

export const ClippedShadow = entry("Shadows: on boxes that clip their content", () => (
  <Pairs>
    <ClippedPair name="column" layout="column">{id => <><Red $size="small" testID={`${id}-1`} /><Text testID={`${id}-2`}>As wide as this line</Text></>}</ClippedPair>
    <ClippedPair name="row" layout="row">{id => <><Red $size="small" testID={`${id}-1`} /><Red $size="rest" testID={`${id}-2`} /><Red $size="side" testID={`${id}-3`} /></>}</ClippedPair>
    <ClippedPair name="placed" layout="placed">{id => <><Red $size="half" testID={`${id}-1`} /><EndCorner testID={`${id}-2`} /></>}</ClippedPair>
    <ClippedPair name="least" layout="least">{id => <><Red $size="small" testID={`${id}-1`} /><Red $size="grown" testID={`${id}-2`} /></>}</ClippedPair>
    <ClippedPair name="most" layout="most">{id => <Red $size="tall" testID={`${id}-1`} />}</ClippedPair>
    <ClippedPair name="bordered" layout="bordered">{id => <><Red $size="whole" testID={`${id}-1`} /><EndCorner testID={`${id}-2`} /></>}</ClippedPair>
    <ClippedPair name="wrapped" layout="wrapped">{id => [1, 2, 3].map(i => <Red key={i} $size="small" testID={`${id}-${i}`} />)}</ClippedPair>
    <ClippedPair name="shaped" layout="shaped">{id => <Red $size="half" testID={`${id}-1`} />}</ClippedPair>
    <ClippedPair name="floating" layout="floating">{id => <><Red $size="small" testID={`${id}-1`} /><Text testID={`${id}-2`}>As high as this line</Text></>}</ClippedPair>
    <ClippedPair name="squeezed" layout="squeezed">{id => [1, 2, 3].map(i => <Red key={i} $size="small" testID={`${id}-${i}`} />)}</ClippedPair>
  </Pairs>
), { group: "Lab/Fixtures", size: "content" });

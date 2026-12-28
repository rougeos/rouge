// How large things are on a screen, option C: the sizes in words, and under them a piece of a window at
// its real size (T372): what one reads is as large as it will be, which a small picture cannot show.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, SegmentedControl } from "@rouge-kit/components";
import type { SizeChoiceProps } from "./sizePictures.tsx";
import { strings } from "./strings.ts";

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  gap-2.5
`;

const Sample = tiwi.view`
  relative
  w-full
  h-[168px]
  rounded-lg
  corner-continuous
  overflow-hidden
  bg-surface-1
  border
  border-line-1
`;

const Side = tiwi.view`
  absolute
  bg-fill-1
`;

const Chosen = tiwi.view`
  absolute
  bg-fill-3
`;

const At = tiwi.view`
  absolute
`;

const Words = tiwi.text`
  text-primary
  whitespace-normal

  ${{
    strong: "font-semibold",
  }}
`;

const Reply = tiwi.view`
  absolute
  flex
  items-center
  justify-center
  bg-fill-2
`;

const Note = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
`;

//
// Component.
//

export const SizeSample: FC<SizeChoiceProps> = props => {
  const { screen, testID, onStep } = props;
  const { sizes, step, defaultStep } = screen;
  // The page itself is drawn at the default size, so a size's words are larger or smaller by this.
  const r = sizes[defaultStep]!.w / sizes[step]!.w;
  const text = { size: 13 * r, lh: 18 * r };
  // Three sizes or five, always named around the default.
  const wordAt = (i: number) => strings.sizeWords[i - defaultStep + 2]!;

  return (
    <Layout role="group" aria-label={strings.displaySize} testID={testID}>
      <SegmentedControl label={strings.displaySize} value={String(step)} hasEqualSegments testID={`${testID}-words`} onChange={(v) => onStep(Number(v))}
        options={sizes.map((_, i) => ({ value: String(i), label: wordAt(i) }))} />
      <Sample role="none">
        <Side role="none" style={{ abs: [0, 0], w: 150 * r, h: 168 }} />
        <Chosen role="none" style={{ abs: [8 * r, 10 * r], w: 134 * r, h: 26 * r, radius: 6 * r }} />
        {strings.sampleBoxes.map((box, i) => <At key={box} role="none" style={{ abs: [18 * r, (14 + i * 28) * r] }}><Words style={text}>{box}</Words></At>)}
        <At role="none" style={{ abs: [168 * r, 14 * r] }}><Words $strong style={text}>{strings.sampleTitle}</Words></At>
        <At role="none" style={{ abs: [168 * r, 40 * r], w: 340 * r }}><Words style={text}>{strings.sampleText}</Words></At>
        <Reply role="none" style={{ abs: [168 * r, 88 * r], w: 62 * r, h: 26 * r, radius: 6 * r }}><Words style={text}>{strings.sampleReply}</Words></Reply>
      </Sample>
      <Note>{strings.sampleNote}</Note>
    </Layout>
  );
};

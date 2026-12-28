// How large things are on a screen, option B: one large picture of the screen, and a slider under it with
// a stop for each size (T372). The picture follows the knob: windows grow, or a second one comes in.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row, Slider } from "@rouge-kit/components";
import { ScreenPicture } from "./screenPicture.tsx";
import type { SizeChoiceProps } from "./sizePictures.tsx";
import { strings } from "./strings.ts";

//
// Constants.
//

const W = 320;

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  items-center
  gap-3
  pt-3
  pb-1
`;

// The words stand on the track's line, not in the middle of the track with its marks.
const Line = tiwi(Row)`
  items-start
  gap-3
`;

const Track = tiwi.view`
  w-[220px]
`;

const End = tiwi.text`
  text-xs
  leading-[22px]
  text-secondary
  shrink-0
`;

const Now = tiwi.text`
  text-xs
  text-primary
`;

//
// Component.
//

export const SizeSlider: FC<SizeChoiceProps> = props => {
  const { screen, wallpaper, accent, isDark, testID, onStep } = props;
  const { sizes, step, defaultStep, kind } = screen;
  const size = sizes[step]!;

  return (
    <Layout role="group" aria-label={strings.displaySize} testID={testID}>
      <ScreenPicture w={W} h={Math.round((W * size.h) / size.w)} points={size.w} wallpaper={wallpaper} accent={accent} isDark={isDark} hasBars foot={kind} />
      <Line role="none">
        <End>{strings.largerText}</End>
        <Track role="none">
          <Slider label={strings.displaySize} value={step} min={0} max={sizes.length - 1} step={1} ticks={sizes.length} shouldSnapToTicks testID={`${testID}-slider`} onChange={onStep} />
        </Track>
        <End>{strings.moreSpace}</End>
      </Line>
      <Now>{step === defaultStep ? strings.sizeDefault : strings.sizeStep(step + 1, sizes.length)}</Now>
    </Layout>
  );
};

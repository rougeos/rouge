// How large things are on a screen, option A: a picture for each size, side by side over the row's whole
// width, from larger text to more space (T372). Each is this screen with one same window on it, as large
// as that size makes it. No number anywhere (D208); the one that fits the screen's density says Default.
import { useRef, type FC } from "react";
import type { HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, Pressable, Row } from "@rouge-kit/components";
import { ScreenPicture } from "./screenPicture.tsx";
import { strings } from "./strings.ts";
import { useRowWidth } from "./useRowWidth.ts";
import type { ScreenInfo } from "./useScreens.ts";

//
// Constants.
//

const GAP = 6, RING = 4, MOST = 5;

//
// Props.
//

export interface SizeChoiceProps {
  readonly screen: ScreenInfo;
  readonly wallpaper: string;
  readonly accent: string;
  readonly isDark: boolean | undefined;
  readonly testID: string;
  readonly onStep: (step: number) => void;
}

//
// Style.
//

// What is measured: the row as it is given, whatever the pictures in it are.
const Room = tiwi(Column)`
  w-full
  min-w-0
`;

// The pictures start and end where the row's text does: the room for their rings is outside.
const Layout = tiwi(Row)`
  -mx-1
  gap-1.5
`;

const Choice = tiwi(Pressable)`
  flex
  flex-col
  min-w-0
  items-center
  gap-1
`;

const Frame = tiwi.view`
  p-0.5
  rounded-[8px]
  corner-continuous
  border-2
  border-transparent

  ${{
    chosen: "border-accent",
  }}
`;

const Name = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary

  ${{
    chosen: "text-primary",
  }}
`;

//
// Component.
//

export const SizePictures: FC<SizeChoiceProps> = props => {
  const { screen, wallpaper, accent, isDark, testID, onStep } = props;
  const room = useRef<HostNode>(null);
  const width = useRowWidth(room) + 2 * RING;
  const { sizes, defaultStep, step } = screen;
  // A screen with fewer sizes has pictures as large as one with five, from the start of the row.
  const w = Math.floor((width - (MOST - 1) * GAP) / MOST) - 2 * RING;
  const last = sizes.length - 1;
  const nameOf = (i: number) => (i === defaultStep ? strings.sizeDefault : i === 0 ? strings.largerText : i === last ? strings.moreSpace : " ");

  return (
    <Room ref={room} role="none">
      <Layout role="radiogroup" aria-label={strings.displaySize} testID={testID}>
        {sizes.map((size, i) => (
          <Choice key={size.w} label={i === defaultStep ? strings.sizeDefault : strings.sizeStep(i + 1, sizes.length)} testID={`${testID}-${i}`} onPress={() => onStep(i)}>
            <Frame role="none" $chosen={i === step}>
              <ScreenPicture w={w} h={Math.round((w * size.h) / size.w)} points={size.w} wallpaper={wallpaper} accent={accent} isDark={isDark} hasBars />
            </Frame>
            <Name $chosen={i === step}>{nameOf(i)}</Name>
          </Choice>
        ))}
      </Layout>
    </Room>
  );
};

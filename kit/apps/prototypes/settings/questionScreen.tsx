// A screen with the first-start dialog on it (T2891): a wallpaper and a window behind the card, so
// that its material has something to show. The canvas's renderer blurs; on the desktop the compositor
// does, and tints the material with the wallpaper besides.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { AskedFolder } from "@rouge-kit/system";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import { WALLPAPERS } from "../materials/wallpaper-tint.ts";
import { FolderQuestion } from "./folderQuestion.tsx";

//
// Props.
//

interface QuestionScreenProps {
  readonly w: number;
  readonly h: number;
  readonly asks: readonly AskedFolder[] | undefined;
  readonly publisher: string;
  readonly off?: string;
  readonly isAskingMore?: boolean;
}

//
// Style.
//

const Screen = tiwi.view`
  relative
  flex
  flex-col
  items-center
  justify-center
  overflow-hidden
`;

const Window = tiwi.view`
  absolute
  rounded-xl
  corner-continuous
  bg-window-content
  border-hairline
  border-line-1
  shadow-floating
`;

const Words = tiwi.text`
  absolute
  text-base
  font-semibold
  text-primary
`;

const Block = tiwi.view`
  absolute
  rounded-lg

  ${{
    hue: {
      blue: "bg-[#2f6fe0]",
      red: "bg-[#c8453c]",
    },
  }}
`;

//
// Component.
//

export const QuestionScreen: FC<QuestionScreenProps> = props => {
  const { w, h, asks, publisher, off, isAskingMore } = props;

  return (
    <Screen role="none" style={{ w, h }}>
      <WallpaperField wallpaper={WALLPAPERS.warm} w={w} h={h} />
      <Window role="none" style={{ abs: [24, 40], w: w / 2, h: h / 2 }}>
        <Words style={{ abs: [16, 12] }}>Trip to Lisbon</Words>
        <Block role="none" $hue="blue" style={{ abs: [16, 44], w: w / 2 - 32, h: h / 2 - 64 }} />
      </Window>
      <Window role="none" style={{ abs: [w / 2 - 20, h / 2 - 40], w: w / 2, h: h / 2 }}>
        <Words style={{ abs: [16, 12] }}>Documents</Words>
        <Block role="none" $hue="red" style={{ abs: [16, 44], w: w / 3, h: h / 3 }} />
      </Window>
      <FolderQuestion asks={asks} publisher={publisher} off={off} isAskingMore={isAskingMore} onAnswer={() => {}} onRefuse={() => {}} />
    </Screen>
  );
};

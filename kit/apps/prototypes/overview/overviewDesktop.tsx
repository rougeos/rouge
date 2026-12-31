// A desktop in the overview (T801): a small picture of it above the windows, or its row across the
// screen. Pressing it goes to that desktop, and the overview stays open.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { Pressable } from "@rouge-kit/components";
import { BAR_H, SCREEN_W } from "../dock/dock-geometry.ts";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import { WALLPAPERS } from "../materials/wallpaper-tint.ts";
import { ROW_HEAD } from "./overviewLayout.ts";
import type { OpenWindow, Rect } from "./world.ts";

//
// Props.
//

interface OverviewDesktopProps {
  /** From 0. */
  readonly index: number;
  readonly rect: Rect;
  readonly form: "picture" | "row";
  readonly windows: readonly OpenWindow[];
  readonly isCurrent: boolean;
  /** Undefined in a still picture. */
  readonly onPress: (() => void) | undefined;
}

//
// Style.
//

const Place = tiwi.view`
  absolute
`;

const Picture = tiwi(Pressable)`
  relative
  overflow-hidden
  rounded-md
  corner-continuous

  ${{
    current: {
      no: "",
      yes: `
        ring-3
        ring-accent
      `,
    },
  }}
`;

// The current desktop's picture where nothing takes a press.
const StillPicture = tiwi.view`
  relative
  overflow-hidden
  rounded-md
  corner-continuous

  ${{
    current: {
      no: "",
      yes: `
        ring-3
        ring-accent
      `,
    },
  }}
`;

const Small = tiwi.view`
  absolute
  rounded-[2px]
  corner-continuous
  bg-surface-1
  border-hairline
  border-line-3
`;

const Band = tiwi(Pressable)`
  px-3
  rounded-2xl
  corner-continuous

  ${{
    current: {
      no: "bg-fill-1",
      yes: "bg-fill-3",
    },
  }}
`;

const Name = tiwi.text`
  text-xs
  text-secondary

  ${{
    form: {
      picture: "text-center",
      row: "",
    },
    current: "text-primary",
  }}
`;

//
// Component.
//

export const OverviewDesktop: FC<OverviewDesktopProps> = props => {
  const { index, rect, form, windows, isCurrent, onPress } = props;
  const [x, y, w, h] = rect;
  const number = index + 1;
  const name = t`Desktop ${number}`;
  const scale = w / SCREEN_W;
  const contents = (
    <>
      <WallpaperField wallpaper={WALLPAPERS.cold} w={w} h={h} />
      {windows.map(one => <Small key={one.id} role="none" style={{ abs: [one.rect[0] * scale, (one.rect[1] - BAR_H) * scale], w: one.rect[2] * scale, h: one.rect[3] * scale }} />)}
    </>
  );

  return (
    <Place role="group" aria-label={name} style={{ abs: [x, y], w }}>
      {form === "row" ? (
        <Band label={name} $current={isCurrent ? "yes" : "no"} testID={`overview-desktop-${index}`} style={{ w, h }} onPress={onPress}>
          <Name $form="row" $current={isCurrent} style={{ lh: ROW_HEAD }}>{name}</Name>
        </Band>
      ) : (
        <>
          {onPress ? (
            <Picture label={name} $current={isCurrent ? "yes" : "no"} testID={`overview-desktop-${index}`} style={{ w, h }} onPress={onPress}>{contents}</Picture>
          ) : (
            <StillPicture role="none" $current={isCurrent ? "yes" : "no"} style={{ w, h }}>{contents}</StillPicture>
          )}
          <Name $form="picture" $current={isCurrent} style={{ lh: 22 }}>{name}</Name>
        </>
      )}
    </Place>
  );
};

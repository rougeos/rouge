// A made-up app's icon, for the prototype: a colored tile with a glyph.
import type { FC } from "react";
import { Icon } from "@rouge-kit/components";
import { audioLines, bookOpen, send, waves } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import type { FirstCase } from "./cases.ts";

//
// Constants.
//

const GLYPH = { paper: send, recorder: audioLines, tide: waves, notes: bookOpen };

//
// Props.
//

interface AppTileProps {
  readonly tile: FirstCase["tile"];
  /** Each side, in points. */
  readonly size: number;
}

//
// Style.
//

const Frame = tiwi.view`
  flex
  items-center
  justify-center
  shrink-0
  corner-continuous
  text-white

  ${{
    hue: {
      paper: "bg-[#2f7d8c]",
      recorder: "bg-[#b4483c]",
      tide: "bg-[#3b6fb5]",
      notes: "bg-[#6d5a9e]",
    },
  }}
`;

//
// Component.
//

export const AppTile: FC<AppTileProps> = props => {
  const { tile, size } = props;

  return (
    <Frame role="none" $hue={tile} style={{ w: size, h: size, radius: size / 4.5 }}>
      <Icon icon={GLYPH[tile]} size={Math.round(size * 0.6)} stroke={1.75} />
    </Frame>
  );
};

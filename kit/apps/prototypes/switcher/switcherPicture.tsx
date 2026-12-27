// An app's icon in the switcher, with the mark it has elsewhere (T662): darkened with a spinner
// when it does not answer, as its window is (D202) and as the dock's prototype draws it (T780),
// and the dot in its corner when it asks for the person.
import type { FC } from "react";
import { Icon } from "@rouge-kit/components";
import { loaderCircle } from "@rouge-kit/icons";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { SwitchGlyph, SwitchMark } from "./switch-apps.ts";

//
// Constants.
//

// The drawn icons keep a margin in their file: the tile is 832 of 1024.
const MARGIN = 96 / 1024;

//
// Props.
//

interface SwitcherPictureProps {
  readonly icon: string | SwitchGlyph;
  readonly size: number;
  readonly mark: SwitchMark | undefined;
}

//
// Style.
//

const Place = tiwi.view`
  relative
  shrink-0
`;

const Picture = tiwi(Image)`
  absolute
  inset-0
`;

// The tile of a made-up app, in the shape of the drawn icons'.
const Tile = tiwi.view`
  absolute
  flex
  items-center
  justify-center
  corner-continuous
  text-white

  ${{
    hue: {
      blue: "bg-[#2f6fe0]",
      green: "bg-[#2f8f55]",
      red: "bg-[#c8453c]",
      violet: "bg-[#7a52c7]",
      teal: "bg-[#14808f]",
      slate: "bg-[#56606e]",
    },
  }}
`;

const Turning = tiwi.view`
  animate-spin
`;

const Veil = tiwi.view`
  absolute
  flex
  items-center
  justify-center
  corner-continuous
  bg-black/65
  text-white
`;

const Dot = tiwi.view`
  absolute
  rounded-full
  bg-accent
  border-hairline
  border-line-1
`;

//
// Component.
//

export const SwitcherPicture: FC<SwitcherPictureProps> = props => {
  const { icon, size, mark } = props;
  const margin = Math.round(size * MARGIN);
  const tile = size - 2 * margin;
  const dot = Math.max(8, Math.round(size / 6));

  return (
    <Place role="none" style={{ w: size, h: size }}>
      {typeof icon === "string" ? <Picture source={{ path: icon }} isDecorative /> : (
        <Tile role="none" $hue={icon.hue} style={{ abs: [margin, margin], w: tile, h: tile, radius: tile * 0.235 }}>
          <Icon icon={icon.glyph} size={Math.round(tile * 0.55)} />
        </Tile>
      )}
      {mark === "stuck" ? (
        <Veil role="none" style={{ abs: [margin, margin], w: tile, h: tile, radius: tile * 0.235 }}>
          <Turning role="none"><Icon icon={loaderCircle} size={Math.round(tile * 0.5)} stroke={2.25} /></Turning>
        </Veil>
      ) : null}
      {mark === "asks" ? <Dot role="none" style={{ abs: [size - margin - dot * 0.7, margin - dot * 0.3], w: dot, h: dot }} /> : null}
    </Place>
  );
};

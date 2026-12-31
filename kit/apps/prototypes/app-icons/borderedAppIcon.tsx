// The design round of the standard border on app icons (T2392): the library's `<AppIcon>` with a
// hairline laid over its tile's edge, inside the outline and along the same continuous corner. Once
// the look is chosen the line goes into the library's own drawing (appIconPicture.tsx).
import type { FC } from "react";
import { AppIcon } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import type { AppIconFile } from "@rouge-kit/system";

//
// Props.
//

interface BorderedAppIconProps {
  readonly icon: AppIconFile;
  /** Each side of the icon's box, in points. */
  readonly size: number;
  readonly strength: "none" | "standard" | "strong";
}

//
// Style.
//

const Place = tiwi.view`
  relative
  shrink-0
`;

const Edge = tiwi.view`
  absolute
  corner-continuous
  border-hairline

  ${{
    strength: {
      standard: "border-line-1",
      strong: "border-line-2",
    },
  }}
`;

//
// Component.
//

export const BorderedAppIcon: FC<BorderedAppIconProps> = props => {
  const { icon, size, strength } = props;
  // Our tile in the icon's box, as `<AppIcon>` has it.
  const margin = size * 96 / 1024;
  const tile = size - 2 * margin;

  return (
    <Place role="none" style={{ w: size, h: size }}>
      <AppIcon icon={icon} size={size} />
      {strength === "none" ? undefined : <Edge role="none" $strength={strength} style={{ abs: [margin, margin], w: tile, h: tile, radius: tile / 4 }} />}
    </Place>
  );
};

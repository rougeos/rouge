// One status item of the bar that opens a menu: a glyph or a few letters, on the bar's black. It is a
// menu's trigger.
import type { FC } from "react";
import { Icon, Pressable } from "@rouge-kit/components";
import type { FilledIcon, Icon as IconData } from "@rouge-kit/icons";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface StatusItemProps {
  /** What assistive technology says of it. */
  readonly label: Text;
  /** A glyph, or the letters that stand in its place. */
  readonly icon: IconData | FilledIcon | string;
  /** Draws the icon's filled twin; only for an icon that has one. */
  readonly isFilled?: boolean;
  /** Drawn at the secondary ink: on, with nothing connected, or with no effect now. */
  readonly isFaint: boolean;
  readonly testID: string;
}

//
// Style.
//

// The bar's menu title, as the clock's (clock.tsx): it reaches into the bar's spacing, so the glyph
// stands where it would as a picture alone.
const ItemBox = tiwi(Pressable)`
  flex
  flex-row
  items-center
  h-6
  px-2
  -ms-2
  -me-2
  rounded-md
  corner-continuous
  active:bg-white/12
  open:bg-white/12

  ${{
    ink: {
      full: `text-white/90`,
      secondary: `text-white/58`,
    },
  }}
`;

// As wide for one Korean letter as for two Latin ones, so that a switch moves nothing beside it.
const Letters = tiwi.text`
  min-w-[18px]
  text-center
  text-xs

  ${{
    ink: {
      full: `text-white/90`,
      secondary: `text-white/58`,
    },
  }}
`;

//
// Component.
//

export const StatusItem: FC<StatusItemProps> = props => {
  const { label, icon, isFilled, isFaint, testID } = props;
  const ink = isFaint ? "secondary" : "full";
  return (
    <ItemBox label={label} $ink={ink} testID={testID}>
      {typeof icon === "string" ? <Letters $ink={ink}>{icon}</Letters> : <Icon icon={icon as FilledIcon} isFilled={isFilled} />}
    </ItemBox>
  );
};

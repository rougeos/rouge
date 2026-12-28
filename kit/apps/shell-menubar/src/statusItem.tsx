// One status item of the bar that opens a menu: a glyph, on the bar's black. It is a menu's trigger.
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
  readonly icon: IconData | FilledIcon;
  /** Drawn at the secondary ink: on, with nothing connected. */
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

//
// Component.
//

export const StatusItem: FC<StatusItemProps> = props => {
  const { label, icon, isFaint, testID } = props;
  return (
    <ItemBox label={label} $ink={isFaint ? "secondary" : "full"} testID={testID}>
      <Icon icon={icon} />
    </ItemBox>
  );
};

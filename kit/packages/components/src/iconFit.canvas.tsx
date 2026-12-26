// Icons at 20, 16, 14 and 12 pt, black on white, each outline with its filled twin: what
// test/icon-fit.mjs reads the pixels of (docs/icons-at-1x.md). On a display at scale 1 an icon is
// drawn fitted to whole pixels; at any other scale, past 16 pt, and for an icon with no straight
// stem, it is drawn as it is. Started with KIT_ICON_FIT=0, all of them are drawn as they are.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import {
  archive, calendar, check, chevronRight, circle, circlePlus, file, folder, house, layoutGrid, menu, messageCircle, minus, panelLeft,
  plus, search, server, settings, star, textCursor, trash, x, type FilledIcon, type Icon as IconData,
} from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import { Icon } from "./icon.tsx";
import { Row } from "./row.tsx";

//
// Constants.
//

const SIZES: readonly number[] = [20, 16, 14, 12];

const ICONS: readonly IconData[] = [
  plus, minus, menu, x, check, chevronRight, circlePlus, circle, star, search, messageCircle, textCursor, layoutGrid,
  archive, server, settings, panelLeft, calendar, folder, file, trash, house,
];

const FILLED: readonly FilledIcon[] = ICONS.filter((icon): icon is FilledIcon => "f" in icon);

//
// Props.
//

interface StripProps {
  readonly size: number;
}

//
// Style.
//

const Paper = tiwi(Column)`
  gap-4
  p-4
  bg-white
  text-black
`;

const Line = tiwi(Row)`
  items-center
  gap-2
`;

//
// Component.
//

const Strip: FC<StripProps> = props => {
  const { size } = props;

  return (
    <>
      <Line>{ICONS.map(icon => <Icon key={icon.name} icon={icon} size={size} label={icon.name} testID={`fit-${size}-${icon.name}`} />)}</Line>
      <Line>{FILLED.map(icon => <Icon key={icon.name} icon={icon} isFilled size={size} label={icon.name} testID={`fit-${size}-${icon.name}-filled`} />)}</Line>
    </>
  );
};

//
// Entries.
//

export const IconFit = entry("Icons at whole pixels", () => (
  <Paper>
    {SIZES.map(size => <Strip key={size} size={size} />)}
  </Paper>
), { group: "Lab/Fixtures", size: "content", hidden: true });

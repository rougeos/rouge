// Pictures at every size an app's icon is shown at (T2310): a line for each size.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import { DockPicture } from "../dock/dockPicture.tsx";

//
// Constants.
//

const SIZES = [96, 64, 48, 40, 16] as const;

//
// Props.
//

interface IconSizesProps {
  readonly pictures: readonly string[];
}

//
// Style.
//

const Table = tiwi(Column)`
  gap-3
`;

const Line = tiwi(Row)`
  items-center
  gap-4
`;

const Size = tiwi.text`
  w-6
  text-xs
  text-secondary
  tabular-nums
`;

//
// Component.
//

export const IconSizes: FC<IconSizesProps> = props => {
  const { pictures } = props;
  return (
    <Table>
      {SIZES.map(size => (
        <Line key={size}>
          <Size>{size}</Size>
          {pictures.map(path => (
            <view key={path} role="none" style={{ w: SIZES[0], h: size }}><DockPicture path={path} tile={size} /></view>
          ))}
        </Line>
      ))}
    </Table>
  );
};

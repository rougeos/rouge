// The figures of the icons (T2310): the tile against the dock, in light and in dark, each over its
// worst wallpaper, and the sign against its tile.
import type { FC } from "react";
import { Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Column, Row, contrast } from "@rouge-kit/components";
import { DockPicture } from "../dock/dockPicture.tsx";
import { dockContrast } from "./dock-contrast.ts";
import type { SettingsIcon } from "./settings-choices.ts";

//
// Props.
//

interface ContrastTableProps {
  readonly icons: readonly SettingsIcon[];
}

//
// Style.
//

const Table = tiwi(Column)`
  gap-2
`;

const Line = tiwi(Row)`
  items-center
  gap-3
`;

const Head = tiwi.text`
  w-20
  text-xs
  text-secondary
  text-right
`;

const Name = tiwi.text`
  w-36
  text-sm
`;

const Figure = tiwi.text`
  w-20
  text-sm
  text-right
  tabular-nums
`;

const Corner = tiwi.view`
  w-[188px]
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

export const ContrastTable: FC<ContrastTableProps> = props => {
  const { icons } = props;
  return (
    <Table>
      <Line>
        <Corner role="none" />
        <Head><Tr>Tile, light</Tr></Head>
        <Head><Tr>Tile, dark</Tr></Head>
        <Head><Tr>Sign on tile</Tr></Head>
      </Line>
      {icons.map(({ name, picture, tile, sign }) => (
        <Line key={picture}>
          <view role="none" style={{ w: 32, h: 32 }}><DockPicture path={picture} tile={32} /></view>
          <Name>{name}</Name>
          <Figure>{dockContrast(tile, "light").toFixed(1)}</Figure>
          <Figure>{dockContrast(tile, "dark").toFixed(1)}</Figure>
          <Figure>{contrast(sign, tile).toFixed(1)}</Figure>
        </Line>
      ))}
      <Caption><Tr>Contrast of the tile with the dock, over the wallpaper where it is lowest.</Tr></Caption>
    </Table>
  );
};

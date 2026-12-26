// T1604's four materials beside each other, over one wallpaper at a time.
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { Column, Row } from "@rouge-kit/components";
import { WALLPAPER_CHOICES } from "../materials/tint-switches.ts";
import type { WallpaperId } from "../materials/wallpaper-tint.ts";
import { MATERIAL_CHOICES } from "./material-choices.ts";
import { MaterialPiece } from "./materialPiece.tsx";
import { RoundSwitch } from "./roundSwitch.tsx";

//
// Props.
//

interface MaterialFourProps {
  readonly initialWallpaper?: WallpaperId;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-4
`;

const Pair = tiwi(Row)`
  gap-6
`;

//
// Component.
//

export const MaterialFour: FC<MaterialFourProps> = props => {
  const { initialWallpaper = "warm" } = props;
  const [wallpaper, setWallpaper] = useState(initialWallpaper);
  const piece = (at: number) => <MaterialPiece number={at + 1} choice={MATERIAL_CHOICES[at]!} wallpaper={wallpaper} />;

  return (
    <Layout>
      <RoundSwitch label={t`Wallpaper`} options={WALLPAPER_CHOICES} value={wallpaper} testID="material-four-wallpaper" onChange={setWallpaper} />
      <Pair>{piece(0)}{piece(1)}</Pair>
      <Pair>{piece(2)}{piece(3)}</Pair>
    </Layout>
  );
};

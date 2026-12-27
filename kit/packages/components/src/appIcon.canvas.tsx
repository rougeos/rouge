// The place of an installed app's icon, at the sizes that the bar, a list, the dock and a launcher
// draw it at, in light and dark: with an icon, and with a stand-in where there is none yet. The icon
// is drawn in code here, as nothing is decoded on the canvas. What a stand-in looks like is for the
// launcher's design round: a plain outline is given for one.
import { useMemo, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { squareDashed } from "@rouge-kit/icons";
import { decodedImage, fake, Fakes, type DecodedImage } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { AppIconFile } from "@rouge-kit/system";
import { AppIcon } from "./appIcon.tsx";
import { Column } from "./column.tsx";
import { Icon } from "./icon.tsx";
import { Preview } from "./preview.tsx";
import { Row } from "./row.tsx";
import { useAppIcon } from "./useAppIcon.ts";

//
// Constants.
//

const SIZES: readonly number[] = [16, 20, 32, 48, 64, 128];

/** Never opened: the entry stands in for the reading of it. */
const FILE: AppIconFile = { folder: "/usr/share/icons", file: "sample.svg", stamp: "1" };

/** A disc on a rounded square, `side` pixels wide. */
function sample(side: number): DecodedImage {
  const rgba = new Uint8Array(side * side * 4);
  for (let at = 0; at < side * side; at++) {
    const [x, y] = [(at % side + 0.5) / side - 0.5, (Math.floor(at / side) + 0.5) / side - 0.5];
    // How far out of the shape, as a part of the side: the edge fades over one pixel.
    const corner = Math.hypot(Math.max(Math.abs(x) - 0.26, 0), Math.max(Math.abs(y) - 0.26, 0)) - 0.2;
    const isDisc = Math.hypot(x, y) < 0.2;
    rgba.set(isDisc ? [255, 246, 224] : [232 - y * 40, 116 - y * 60, 64], at * 4);
    rgba[at * 4 + 3] = 255 * Math.min(Math.max(0.5 - corner * side, 0), 1);
  }
  const picture = decodedImage({ width: side, height: side, rgba });
  if (picture.kind !== "decoded") {
    throw new Error(`the sample's pixels are refused: ${picture.kind}`);
  }
  return picture.image;
}

//
// Props.
//

interface AppearanceColumnProps {
  readonly appearance: "light" | "dark";
}

//
// Style.
//

const Appearances = tiwi(Row)`
  items-start
  gap-4
`;

const Sheet = tiwi(Column)`
  gap-3
  p-4
  rounded-xl
  corner-continuous
  bg-surface-1
`;

const Line = tiwi(Row)`
  items-end
  gap-4
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

const AppearanceColumn: FC<AppearanceColumnProps> = props => {
  const { appearance } = props;

  return (
    <Sheet appearance={appearance}>
      <Label>An app's icon</Label>
      <Line>{SIZES.map(size => <AppIcon key={size} icon={FILE} size={size} standIn={undefined} label="Sample" />)}</Line>
      <Label>A stand-in, until there is one</Label>
      <Line>
        {SIZES.map(size => (
          <AppIcon key={size} icon={undefined} size={size} standIn={<Icon icon={squareDashed} size={size} />} label="Sample" />
        ))}
      </Line>
    </Sheet>
  );
};

const Sizes: FC = () => {
  // At the largest size and a scale of 2.
  const image = useMemo(() => sample(256), []);

  return (
    <Fakes fakes={[fake(useAppIcon, icon => ({ image: icon && image }))]}>
      <Appearances>
        <AppearanceColumn appearance="light" />
        <AppearanceColumn appearance="dark" />
      </Appearances>
    </Fakes>
  );
};

//
// Entries.
//

export const InstalledAppIcon = entry("Sizes", () => <Preview><Sizes /></Preview>, { group: "Components/App Icon", size: "content" });

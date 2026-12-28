// An app's icon (appIcon.tsx) in all it does, in light and dark: our approved icons at the sizes that
// places draw them, an app with none, one that does not answer, and icons of other makers in the shapes
// they come in. The others are made up and drawn in code here, as nothing is decoded on the canvas.
import { useMemo, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { decodedImage, Fakes, Image, type DecodedImage, type DecodedPixels } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { AppIconFile } from "@rouge-kit/system";
import { approvedIcon, approvedIconFakes, approvedIconFile, type ApprovedApp } from "../canvas/approvedIcons.ts";
import { AppIcon } from "./appIcon.tsx";
import { Column } from "./column.tsx";
import { Preview } from "./preview.tsx";
import { Row } from "./row.tsx";

//
// Constants.
//

const SIX: readonly ApprovedApp[] = ["Files", "Settings", "Mail", "Calendar", "Browser", "Store"];

/** Where an icon is shown, and the side of its box there. */
const PLACES: readonly (readonly [string, number])[] = [
  ["Launcher", 48], ["Launcher's results", 22], ["Notice", 32], ["Keep Awake menu", 18], ["App switcher", 87],
  ["Dock", 59], ["Session's end", 32], ["Permission question", 48], ["Store: featured", 36], ["Store: row", 44],
  ["Store: collection", 56], ["Store: app's page", 84],
];

/** Never opened: the entries stand in for the reading of it. */
const made = (file: string): AppIconFile => ({ folder: "made-up", file, stamp: "1" });

const SIDE = 128;

/** Pixels from what each point of a square is: its color and how much of it is there, `x` and `y` from
 *  -0.5 to 0.5. */
function drawn(at: (x: number, y: number) => readonly [number, number, number, number]): DecodedPixels {
  const rgba = new Uint8Array(SIDE * SIDE * 4);
  for (let pixel = 0; pixel < SIDE * SIDE; pixel++) {
    rgba.set(at((pixel % SIDE + 0.5) / SIDE - 0.5, (Math.floor(pixel / SIDE) + 0.5) / SIDE - 0.5), pixel * 4);
  }
  return { width: SIDE, height: SIDE, rgba };
}

/** How much of a pixel is inside a shape, from its distance outside it in parts of the side. */
const inside = (outside: number) => 255 * Math.min(Math.max(0.5 - outside * SIDE, 0), 1);

const rounded = (x: number, y: number, half: number, radius: number) =>
  Math.hypot(Math.max(Math.abs(x) - half + radius, 0), Math.max(Math.abs(y) - half + radius, 0)) - radius;

/** Other makers' icons: a disc to the box's edges, a full square with detail near its edge, a small
 *  tile with a wide margin, a shape with a shadow of its own, and a dark full square. */
const OTHERS: Record<string, DecodedPixels> = {
  round: drawn((x, y) => {
    const is = Math.hypot(x, y) < 0.17;
    return [is ? 255 : 40, is ? 255 : 150, is ? 255 : 120, inside(Math.hypot(x, y) - 0.5)];
  }),
  square: drawn((x, y) => {
    const isFrame = Math.max(Math.abs(x), Math.abs(y)) > 0.43 && Math.max(Math.abs(x), Math.abs(y)) < 0.46;
    const isDot = Math.hypot(Math.abs(x) - 0.39, Math.abs(y) - 0.39) < 0.05;
    return isDot || isFrame ? [255, 236, 170, 255] : [90 + x * 60, 60 + y * 40, 170, 255];
  }),
  margin: drawn((x, y) => [200, Math.abs(x + y) < 0.06 ? 240 : 90, 60, inside(rounded(x, y, 0.33, 0.06))]),
  shadow: drawn((x, y) => {
    const tile = inside(rounded(x, y + 0.03, 0.38, 0.19));
    const shade = 90 * Math.min(Math.max(1 - rounded(x, y - 0.03, 0.38, 0.19) / 0.09, 0), 1);
    return tile > 0 ? [60, 120, 210, tile] : [0, 0, 0, shade];
  }),
  dark: drawn((x, y) => Math.hypot(x, y) < 0.2 ? [120, 130, 150, 255] : [22, 23, 26, 255]),
};

/** The pixels as a picture, where an entry draws them as they are. */
function picture(pixels: DecodedPixels): DecodedImage {
  const result = decodedImage(pixels);
  if (result.kind !== "decoded") {
    throw new Error(`the icon's pixels are refused: ${result.kind}`);
  }
  return result.image;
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

const PlaceName = tiwi.text`
  w-36
  self-center
  text-xs
  text-secondary
`;

const Card = tiwi(Row)`
  items-center
  gap-3
  p-3
  rounded-xl
  corner-continuous

  ${{
    ground: {
      white: "bg-[#ffffff]",
      dark: "bg-[#1c1d20]",
    },
  }}
`;

const Plain = tiwi(Image)`
  shrink-0
`;

//
// Component.
//

const StatesColumn: FC<AppearanceColumnProps> = props => {
  const { appearance } = props;
  const sizes = [16, 22, 32, 48, 56, 87, 128];

  return (
    <Sheet appearance={appearance}>
      <Label>An app's icon</Label>
      <Line>{sizes.map(size => <AppIcon key={size} icon={approvedIconFile("Files")} size={size} label="Files" />)}</Line>
      <Label>An app with none</Label>
      <Line>{sizes.map(size => <AppIcon key={size} icon={undefined} size={size} label="Unknown" />)}</Line>
    </Sheet>
  );
};

const NotAnsweringColumn: FC<AppearanceColumnProps> = props => {
  const { appearance } = props;

  return (
    <Sheet appearance={appearance}>
      <Label>Ours, and an app with no icon</Label>
      <Line>
        {SIX.map(app => <AppIcon key={app} icon={approvedIconFile(app)} size={87} isNotResponding label={app} />)}
        <AppIcon icon={undefined} size={87} isNotResponding label="Unknown" />
      </Line>
      <Label>Over white and over dark</Label>
      <Card $ground="white">{SIX.slice(0, 4).map(app => <AppIcon key={app} icon={approvedIconFile(app)} size={59} isNotResponding />)}</Card>
      <Card $ground="dark">{SIX.slice(0, 4).map(app => <AppIcon key={app} icon={approvedIconFile(app)} size={59} isNotResponding />)}</Card>
      <Label>Other makers'</Label>
      <Line>{Object.keys(OTHERS).map(name => <AppIcon key={name} icon={made(name)} size={96} isNotResponding label={name} />)}</Line>
    </Sheet>
  );
};

const NotAnswering: FC = () => (
  <Fakes fakes={approvedIconFakes(OTHERS)}>
    <Appearances>
      <NotAnsweringColumn appearance="light" />
      <NotAnsweringColumn appearance="dark" />
    </Appearances>
  </Fakes>
);

const States: FC = () => (
  <Fakes fakes={approvedIconFakes(OTHERS)}>
    <Appearances>
      <StatesColumn appearance="light" />
      <StatesColumn appearance="dark" />
    </Appearances>
  </Fakes>
);

const PlacesColumn: FC<AppearanceColumnProps> = props => {
  const { appearance } = props;

  return (
    <Sheet appearance={appearance}>
      {PLACES.map(([place, size]) => (
        <Line key={place}>
          <PlaceName>{place} ({size})</PlaceName>
          {SIX.map(app => <AppIcon key={app} icon={approvedIconFile(app)} size={size} label={app} />)}
        </Line>
      ))}
    </Sheet>
  );
};

const Places: FC = () => (
  <Fakes fakes={approvedIconFakes()}>
    <Appearances>
      <PlacesColumn appearance="light" />
      <PlacesColumn appearance="dark" />
    </Appearances>
  </Fakes>
);

const MakersColumn: FC<AppearanceColumnProps> = props => {
  const { appearance } = props;
  const names = ["round", "square", "margin", "shadow", "dark"];
  // The same square as it is, which a full square is not drawn as.
  const square = useMemo(() => picture(OTHERS.square!), []);

  return (
    <Sheet appearance={appearance}>
      {[48, 96].map(size => (
        <Column key={size}>
          <Label>Other makers' icons beside ours, at {size}</Label>
          <Line>
            <AppIcon icon={approvedIconFile("Files")} size={size} />
            {names.map(name => <AppIcon key={name} icon={made(name)} size={size} label={name} />)}
          </Line>
        </Column>
      ))}
      <Label>A full square: as it is (A), and in our tile (B, what is drawn)</Label>
      <Line>
        <Plain source={{ pixels: square }} isDecorative style={{ w: 96, h: 96 }} />
        <AppIcon icon={made("square")} size={96} label="square" />
      </Line>
      <Label>A dark full square on a dark card, at 36</Label>
      <Card $ground="dark"><AppIcon icon={made("dark")} size={36} label="dark" /><AppIcon icon={approvedIconFile("Terminal")} size={36} label="Terminal" /></Card>
    </Sheet>
  );
};

const Makers: FC = () => (
  <Fakes fakes={approvedIconFakes(OTHERS)}>
    <Appearances>
      <MakersColumn appearance="light" />
      <MakersColumn appearance="dark" />
    </Appearances>
  </Fakes>
);

/** At a scale of 1: the size a place is drawn at, decoded at that size and decoded at 48. */
const Sharpness: FC = () => (
  <Sheet appearance="light">
    {([22, 36] as const).map(size => (
      <Column key={size}>
        <Label>At {size}: left of each pair decoded at {size}, right decoded at 48</Label>
        <Line>
          {SIX.map(app => (
            <Row key={app}>
              <Plain source={{ pixels: approvedIcon(app, size) }} isDecorative style={{ w: size, h: size }} />
              <Plain source={{ pixels: approvedIcon(app, 48) }} isDecorative style={{ w: size, h: size }} />
            </Row>
          ))}
        </Line>
      </Column>
    ))}
  </Sheet>
);

//
// Entries.
//

const GROUP = "Components/App Icon";

export const InstalledAppIcon = entry("Sizes", () => <Preview><States /></Preview>, { group: GROUP, size: "content" });
// Its spinners turn.
export const DoesNotAnswer = entry("Does not answer", () => <Preview><NotAnswering /></Preview>, { group: GROUP, size: "content", moving: true });
export const InPlaces = entry("In each place", () => <Preview><Places /></Preview>, { group: GROUP, size: "content" });
export const OtherMakers = entry("Other makers' shapes", () => <Preview><Makers /></Preview>, { group: GROUP, size: "content" });
export const DecodedSizes = entry("Drawn smaller than decoded", () => <Preview><Sharpness /></Preview>, { group: GROUP, size: "content" });

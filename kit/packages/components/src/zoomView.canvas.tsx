// ZoomView: a small picture at its own size, a large one that fits, and a page that starts at its
// top (T1118). The pictures are drawn here, with a dot in each square of a grid, so that the point
// under the fingers can be watched. What the view last told is written under it, once it was moved.
import { useMemo, useRef, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { t } from "@rouge-kit/intl";
import { decodedImage, Image, useDisplayScale, type DecodedImage, type Zoom } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button } from "./button.tsx";
import { Column } from "./column.tsx";
import { Row } from "./row.tsx";
import { ZoomView, type ZoomViewHandle, type ZoomViewState } from "./zoomView.tsx";

//
// Constants.
//

const MIN_ZOOM = 0.1;
const MAX_ZOOM = 3;
const STEPS = [MIN_ZOOM, 0.25, 0.33, 0.5, 0.67, 0.75, 1, 1.25, 1.5, 2, MAX_ZOOM];

/** The side of a square of the grid, and the size of the dot in its middle. */
const SQUARE = 80;
const DOT = 3;

/** A color as a pixel of four bytes, the red one first. */
const pixel = (red: number, green: number, blue: number) => (255 << 24 | blue << 16 | green << 8 | red) >>> 0;

/** `share` of `over` on `under`. */
const mixed = (under: number, over: number, share: number) => {
  const [red, green, blue] = [0, 8, 16].map(shift => {
    const from = under >>> shift & 255;
    return Math.round(from + ((over >>> shift & 255) - from) * share);
  });
  return pixel(red!, green!, blue!);
};

const WHITE = pixel(255, 255, 255);
const SKY = pixel(43, 76, 126);
const DUSK = pixel(240, 168, 104);
const SUN = pixel(255, 226, 168);
/** From the back: how far down each begins, and its color. */
const HILLS = [
  { top: 0.55, color: pixel(91, 111, 143) },
  { top: 0.68, color: pixel(63, 91, 94) },
  { top: 0.82, color: pixel(35, 64, 58) },
];

const PICTURES = {
  small: { width: 400, height: 240 },
  large: { width: 1440, height: 960 },
  page: { width: 640, height: 880 },
};

/** Hills under a sky, under the grid, at `scale` pixels a point. As pixels, which the first frame draws:
 *  a file's bytes are decoded off its path, and it would show the view without its picture. */
const landscape = ({ width, height }: { readonly width: number; readonly height: number }, scale: number): DecodedImage => {
  const [columns, rows] = [Math.round(width * scale), Math.round(height * scale)];
  const pixels = new Uint32Array(columns * rows);
  const hills = HILLS.map(({ top, color }) => ({
    color,
    tops: Float64Array.from({ length: columns }, (_, x) => rows * (top + 0.06 * Math.sin(x / columns * 8 - 2.6 + top) + 0.03 * Math.sin(x / columns * 3))),
  }));
  for (let y = 0; y < rows; y++) {
    const sky = mixed(SKY, DUSK, y / rows);
    for (let x = 0; x < columns; x++) {
      let color = sky;
      for (const hill of hills) {
        // How much of the pixel it covers.
        const share = y + 1 - hill.tops[x]!;
        if (share > 0) {
          color = share < 1 ? mixed(color, hill.color, share) : hill.color;
        }
      }
      pixels[y * columns + x] = color;
    }
  }

  const paint = (x: number, y: number, color: number, share: number) => {
    const at = y * columns + x;
    if (share > 0 && x < columns && y < rows) {
      pixels[at] = mixed(pixels[at]!, color, Math.min(share, 1));
    }
  };
  const disc = (centerX: number, centerY: number, radius: number, color: number) => {
    for (let y = Math.floor(centerY - radius); y <= centerY + radius; y++) {
      for (let x = Math.floor(centerX - radius); x <= centerX + radius; x++) {
        paint(x, y, color, radius + 0.5 - Math.hypot(x + 0.5 - centerX, y + 0.5 - centerY));
      }
    }
  };
  disc(columns * 0.72, rows * 0.34, rows * 0.08, SUN);
  const side = SQUARE * scale;
  for (let top = 0; top < rows; top += side) {
    for (let x = 0; x < columns; x++) {
      paint(x, Math.round(top), WHITE, 0.35);
    }
    for (let left = 0; left < columns; left += side) {
      disc(left + side / 2, top + side / 2, DOT * scale, WHITE);
    }
  }
  for (let left = 0; left < columns; left += side) {
    for (let y = 0; y < rows; y++) {
      paint(Math.round(left), y, WHITE, 0.35);
    }
  }

  const picture = decodedImage({ width: columns, height: rows, rgba: new Uint8Array(pixels.buffer) });
  if (picture.kind !== "decoded") {
    throw new Error(`the entry's pixels are refused: ${picture.kind}`);
  }
  return picture.image;
};

//
// Props.
//

interface ZoomedPictureProps {
  readonly picture: keyof typeof PICTURES;
  readonly defaultZoom: Zoom;
  readonly isPage?: boolean;
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-[760px]
  h-[560px]
  gap-3
  p-4
`;

const Frame = tiwi.view`
  grow
  min-h-0
  rounded-lg
  corner-continuous
  overflow-hidden
  bg-fill-2
`;

const Bar = tiwi(Row)`
  items-center
  gap-2
`;

const Picture = tiwi(Image)`
  w-full
  h-full
`;

const Told = tiwi.text`
  grow
  text-xs
  text-secondary
`;

//
// Component.
//

const ZoomedPicture: FC<ZoomedPictureProps> = props => {
  const { picture, defaultZoom, isPage, testID } = props;
  const size = PICTURES[picture];
  const scale = useDisplayScale();
  const pixels = useMemo(() => landscape(size, scale), [size, scale]);
  const view = useRef<ZoomViewHandle>(null);
  const hasOpened = useRef(false);
  const [shown, setShown] = useState<ZoomViewState>();

  // The first is told of how it opened, a frame after it did: the entry's first look stays.
  const settled = (state: ZoomViewState) => {
    if (hasOpened.current) {
      setShown(state);
    }
    hasOpened.current = true;
  };

  const step = (by: 1 | -1) => {
    const from = view.current?.target().scale ?? 1;
    const next = by > 0 ? STEPS.find(s => s > from + 1e-3) : STEPS.findLast(s => s < from - 1e-3);
    if (next !== undefined) {
      view.current?.zoomTo(next);
    }
  };
  const percent = shown && Math.round(shown.scale * 100);
  const part = shown && [shown.visible.x, shown.visible.y, shown.visible.width, shown.visible.height].map(Math.round).join(", ");

  return (
    <Layout>
      <Frame>
        <ZoomView
          ref={view}
          contentSize={size}
          zoom={shown?.zoom ?? defaultZoom}
          minZoom={MIN_ZOOM}
          maxZoom={MAX_ZOOM}
          insets={isPage ? 20 : 0}
          startsAt={isPage ? "top" : "center"}
          testID={testID}
          onSettled={settled}
        >
          <Picture source={{ pixels }} label={t.string`Hills under a grid`} testID={`${testID}-picture`} />
        </ZoomView>
      </Frame>
      <Bar>
        <Button testID={`${testID}-out`} onPress={() => step(-1)}>{t`Zoom Out`}</Button>
        <Button testID={`${testID}-in`} onPress={() => step(1)}>{t`Zoom In`}</Button>
        <Button testID={`${testID}-fit`} onPress={() => view.current?.zoomTo("fit")}>{t`Fit`}</Button>
        <Button testID={`${testID}-actual`} onPress={() => view.current?.zoomTo(1)}>{t`Actual Size`}</Button>
        <Told testID={`${testID}-told`}>{shown ? `${shown.zoom === "fit" ? "Fit, " : ""}${percent}% (${part})` : t`Pinch, or scroll with two fingers`}</Told>
      </Bar>
    </Layout>
  );
};

export const LargePicture = entry("Zoom view: a large picture", () => <ZoomedPicture picture="large" defaultZoom="fit" testID="zoom-large" />, { group: "Components/Zoom view", size: "content" });

export const SmallPicture = entry("Zoom view: a small picture", () => <ZoomedPicture picture="small" defaultZoom={1} testID="zoom-small" />, { group: "Components/Zoom view", size: "content" });

export const Page = entry("Zoom view: a page", () => <ZoomedPicture picture="page" defaultZoom={1} isPage testID="zoom-page" />, { group: "Components/Zoom view", size: "content" });

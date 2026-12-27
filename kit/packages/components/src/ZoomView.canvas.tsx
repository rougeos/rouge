// ZoomView: a small picture at its own size, a large one that fits, and a page that starts at its
// top (T1118). The pictures are drawn here, with a dot in each square of a grid, so that the point
// under the fingers can be watched. What the view last told is written under it.
import { useRef, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { t } from "@rouge-kit/intl";
import { Image, type Zoom } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button } from "./button.tsx";
import { Column } from "./column.tsx";
import { Row } from "./row.tsx";
import { SegmentedControl } from "./segmentedControl.tsx";
import { ZoomView, type ZoomStopStrength, type ZoomViewHandle, type ZoomViewState } from "./zoomView.tsx";

//
// Constants.
//

const MIN_ZOOM = 0.1;
const MAX_ZOOM = 3;
const STEPS = [MIN_ZOOM, 0.25, 0.33, 0.5, 0.67, 0.75, 1, 1.25, 1.5, 2, MAX_ZOOM];

/** Hills under a sky, under a grid of squares of 80 points. */
const landscape = (width: number, height: number) => {
  const squares = [];
  for (let y = 0; y < height; y += 80) {
    for (let x = 0; x < width; x += 80) {
      squares.push(`<rect x="${x}" y="${y}" width="80" height="80" fill="none" stroke="#fff" stroke-opacity=".35"/><circle cx="${x + 40}" cy="${y + 40}" r="3" fill="#fff"/>`);
    }
  }
  const hill = (top: number, color: string) =>
    `<path d="M0 ${height * top} C ${width * 0.25} ${height * (top - 0.2)} ${width * 0.4} ${height * (top + 0.15)} ${width * 0.6} ${height * top} S ${width * 0.9} ${height * (top - 0.15)} ${width} ${height * (top + 0.05)} V ${height} H 0 Z" fill="${color}"/>`;
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}"><defs><linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2b4c7e"/><stop offset="1" stop-color="#f0a868"/></linearGradient></defs><rect width="${width}" height="${height}" fill="url(#sky)"/><circle cx="${width * 0.72}" cy="${height * 0.34}" r="${height * 0.08}" fill="#ffe2a8"/>${hill(0.55, "#5b6f8f")}${hill(0.68, "#3f5b5e")}${hill(0.82, "#23403a")}${squares.join("")}</svg>`;
  return { width, height, source: { bytes: new TextEncoder().encode(svg) } };
};

const PICTURES = {
  small: landscape(400, 240),
  large: landscape(1440, 960),
  page: landscape(640, 880),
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
  const { width, height, source } = PICTURES[picture];
  const view = useRef<ZoomViewHandle>(null);
  const [shown, setShown] = useState<ZoomViewState>();
  const [strength, setStrength] = useState<ZoomStopStrength>("medium");

  const step = (by: 1 | -1) => {
    const from = view.current?.target().scale ?? 1;
    const next = by > 0 ? STEPS.find(s => s > from + 1e-3) : STEPS.findLast(s => s < from - 1e-3);
    if (next !== undefined) view.current?.zoomTo(next);
  };
  const percent = shown && Math.round(shown.scale * 100);
  const part = shown && [shown.visible.x, shown.visible.y, shown.visible.width, shown.visible.height].map(Math.round).join(", ");

  return (
    <Layout>
      <Frame>
        <ZoomView
          ref={view}
          contentSize={{ width, height }}
          zoom={shown?.zoom ?? defaultZoom}
          minZoom={MIN_ZOOM}
          maxZoom={MAX_ZOOM}
          stopStrength={strength}
          insets={isPage ? 20 : 0}
          startsAt={isPage ? "top" : "center"}
          testID={testID}
          onSettled={setShown}
        >
          <Picture source={source} label={t.string`Hills under a grid`} testID={`${testID}-picture`} />
        </ZoomView>
      </Frame>
      <Bar>
        <Button testID={`${testID}-out`} onPress={() => step(-1)}>{t`Zoom Out`}</Button>
        <Button testID={`${testID}-in`} onPress={() => step(1)}>{t`Zoom In`}</Button>
        <Button testID={`${testID}-fit`} onPress={() => view.current?.zoomTo("fit")}>{t`Fit`}</Button>
        <Button testID={`${testID}-actual`} onPress={() => view.current?.zoomTo(1)}>{t`Actual Size`}</Button>
        <Told testID={`${testID}-told`}>{shown ? `${shown.zoom === "fit" ? "Fit, " : ""}${percent}% (${part})` : ""}</Told>
      </Bar>
      <Bar>
        <SegmentedControl<ZoomStopStrength>
          label={t`Stop at 100%`}
          options={[
            { value: "medium", label: t`Stop at 100%: 12%` },
            { value: "light", label: t`6%` },
            { value: "strong", label: t`20%` },
          ]}
          value={strength}
          onChange={setStrength}
          testID={`${testID}-stop`}
        />
      </Bar>
    </Layout>
  );
};

export const LargePicture = entry("Zoom view: a large picture", () => <ZoomedPicture picture="large" defaultZoom="fit" testID="zoom-large" />, { group: "Components/Zoom view", size: "content" });

export const SmallPicture = entry("Zoom view: a small picture", () => <ZoomedPicture picture="small" defaultZoom={1} testID="zoom-small" />, { group: "Components/Zoom view", size: "content" });

export const Page = entry("Zoom view: a page", () => <ZoomedPicture picture="page" defaultZoom={1} isPage testID="zoom-page" />, { group: "Components/Zoom view", size: "content" });

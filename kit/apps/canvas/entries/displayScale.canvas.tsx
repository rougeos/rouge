// Display scale (T289; desktop/compositor/docs/proposals/display-scale.md; D205): pictures of our
// own interface at the fractional scales 1.25, 1.5 and 1.75, made by our renderer off screen and
// shown one picture pixel on one device pixel when the window is at scale 2.
//
// - "Exact and shrunk at …": the same scene drawn at the exact scale, beside it drawn at 2 and
//   shrunk to the exact scale's size, as a compositor shrinks a window it was given at 2
//   (one bilinear sample per pixel, no smaller levels).
// - "The 1 pt line": a bordered box and a separator with the line one device pixel wide, the
//   nearest whole number of device pixels, and its exact width.
//
// The pictures are in display-scale/, made from the hidden fixtures below ("Scene", "Lines at …")
// by tests/tools/display-scale-pictures.mjs (its header says how). Each is shown in a box of half
// its pixel size in points, stretched to the box: at scale 2 the picture is decoded at its own size
// and drawn on whole device pixels, so nothing is resampled (apps/canvas/test/display-scale.mjs
// checks it on the drawn pixels).
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import {
  Button,
  Checkbox,
  Column,
  IconButton,
  Row,
  SegmentedControl,
  Sidebar,
  Text,
  TextInput,
  Toolbar,
  ToolbarGroup,
  ToolbarSpace,
  ToolbarTitle,
  WindowFrame,
} from "@rouge-kit/components";
import { clock, download, folder, plus, share } from "@rouge-kit/icons";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

type Scale = 1.25 | 1.5 | 1.75;

type Version = "exact" | "shrunk";

type Way = "pixel" | "whole" | "exact";

//
// Constants.
//

const SCALES: readonly Scale[] = [1.25, 1.5, 1.75];

/** The scene's size in points: a multiple of 8, so that it is whole pixels at every quarter scale. */
const SCENE: readonly [number, number] = [400, 280];

/** One cell of the line fixture, in points; the fixture is three cells side by side. Every edge in
 *  it is on a multiple of 4 points, so on a whole device pixel at 1.25, 1.5 and 1.75. */
const CELL: readonly [number, number] = [112, 72];

const WAYS: readonly Way[] = ["pixel", "whole", "exact"];

/** A 1 pt line's width in device pixels at a scale, each way: one pixel (today's rule, which floors
 *  every width to whole pixels), the nearest whole number of pixels with a half rounded down (the
 *  owner's trial, D205: one at 1.25 and 1.5, two at 1.75), and the exact width. */
const DEVICE_WIDTH: Readonly<Record<Way, (s: Scale) => number>> = {
  pixel: () => 1,
  whole: s => Math.max(1, Math.ceil(s - 0.5)),
  exact: s => s,
};

const WAY_CAPTIONS: Readonly<Record<Way, string>> = {
  pixel: "One pixel (today)",
  whole: "Nearest whole (the trial)",
  exact: "Exact width (soft)",
};

const VERSION_OPTIONS: { value: Version; label: string }[] = [
  { value: "exact", label: "Exact" },
  { value: "shrunk", label: "Drawn at 2 and shrunk" },
];

/** The pictures: display-scale/ beside this file, found from the folder the canvas runs in. */
const PICTURES = (() => {
  const rel = "apps/canvas/entries/display-scale";
  for (let d = process.cwd(); ; d = dirname(d)) {
    if (existsSync(join(d, rel))) {
      return join(d, rel);
    }
    if (existsSync(join(d, "kit", rel))) {
      return join(d, "kit", rel);
    }
    if (dirname(d) === d) {
      return join(process.cwd(), rel);
    }
  }
})();

const NOTE = [
  "The same piece of our interface, drawn exactly at this scale (left), and drawn at 2 then shrunk to this scale as a compositor shrinks a window drawn at 2 (right; bilinear, no smaller levels). Both have the same number of pixels. Below, one picture that flips between the two in place.",
  "Exact only in a window at scale 2, at 100% zoom, on a screen that runs at exactly 2: then each picture pixel is one screen pixel, the very pixels a laptop panel of that density would show, only physically smaller. On a screen that is itself scaled, the system shrinks them again. At window scale 1 they are halved and prove nothing.",
];

const LINE_NOTE = [
  "A bordered box and a separator drawn by our renderer at each scale, with a 1 pt line three ways: one device pixel, as the renderer draws it today at every scale below 2; the nearest whole number of device pixels, a half rounded down (the trial: one at 1.25 and 1.5, two at 1.75); and its exact width, which falls between pixels and is soft. The last two are drawn here by asking for that width directly, not by a change to how lines are drawn.",
  "Exact only in a window at scale 2, at 100% zoom, on a screen that runs at exactly 2, and physically smaller than on the real panel. At window scale 1 the pictures are halved and prove nothing.",
];

//
// Props.
//

interface PictureProps {
  /** The picture's name in display-scale/, without `.light.png` or `.dark.png`. */
  readonly name: string;
  /** Its size in device pixels. */
  readonly size: readonly [number, number];
  readonly label: string;
  readonly testID: string;
}

interface CaptionedProps {
  readonly caption: string;
  readonly name: string;
  readonly size: readonly [number, number];
  readonly label: string;
  readonly testID: string;
}

interface ComparisonProps {
  readonly scale: Scale;
}

interface LinesProps {
  readonly scale: Scale;
}

interface LineCellProps {
  readonly way: Way;
  readonly scale: Scale;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-6
`;

const Note = tiwi(Column)`
  gap-2
  w-[732px]
`;

const NoteText = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

const Pair = tiwi(Row)`
  gap-8
  items-start
`;

const Figure = tiwi(Column)`
  gap-2
  items-start
`;

const Flip = tiwi(Column)`
  gap-3
  items-start
`;

const Stack = tiwi.view`
  relative
`;

const LightPicture = tiwi(Image)`
  bg-surface-3
`;

const DarkPicture = tiwi(Image)`
  absolute
  top-0
  left-0
  opacity-0

  dark:opacity-100
`;

const ScaleRow = tiwi(Column)`
  gap-2
`;

const Ways = tiwi(Row)`
  gap-6
  items-start
`;

const WayFigure = tiwi(Column)`
  gap-2
  w-[200px]
`;

const SceneLayout = tiwi(Row)`
  h-full
`;

const SceneSide = tiwi.view`
  w-[144px]
  h-full
  bg-surface-2
  border-r
  border-line-0
`;

const SceneContent = tiwi(Column)`
  grow
  gap-2.5
  p-3
`;

const Panel = tiwi(Column)`
  rounded-md
  border
  border-line-1
`;

const PanelRow = tiwi(Column)`
  px-2.5
  py-1.5
`;

const PanelSeparator = tiwi.view`
  border-t
  border-line-1
`;

const SceneFoot = tiwi(Row)`
  items-center
  justify-between
`;

const Cells = tiwi(Row)`
  w-[336px]
  h-[72px]
  bg-surface-1
`;

const Cell = tiwi.view`
  relative
  w-[112px]
  h-[72px]
`;

/** The box: at 12, 12, 88 by 32 points, corners of 8. Its line is a border of the asked width
 *  (pixel, whole) or a ring inside its edge (exact), which the renderer draws at its exact width. */
const LineBox = tiwi.view`
  absolute
  top-[12px]
  left-[12px]
  w-[88px]
  h-[32px]
  rounded-md
  border-line-2
`;

const ExactBox = tiwi.view`
  absolute
  top-[12px]
  left-[12px]
  w-[88px]
  h-[32px]
  rounded-md
  shadow-[inset_0_0_0_1px_rgb(0_0_0/0.2)]

  dark:shadow-[inset_0_0_0_1px_rgb(255_255_255/0.2)]
`;

/** The separator: at 12, 56 points, 88 points long; its line hangs below its top edge. */
const LineSeparator = tiwi.view`
  absolute
  top-[56px]
  left-[12px]
  w-[88px]
  border-line-2
`;

const ExactSeparator = tiwi.view`
  absolute
  top-[56px]
  left-[12px]
  w-[88px]
  h-0
  shadow-[0_0.5px_0_0.5px_rgb(0_0_0/0.2)]

  dark:shadow-[0_0.5px_0_0.5px_rgb(255_255_255/0.2)]
`;

//
// Component.
//

/** A picture in light and dark, at half its pixel size in points: the dark one lies over the light
 *  one and shows in the dark appearance. */
const Picture: FC<PictureProps> = props => {
  const { name, size, label, testID } = props;
  const box = { w: size[0] / 2, h: size[1] / 2 };

  return (
    <Stack style={box}>
      <LightPicture source={{ path: join(PICTURES, `${name}.light.png`) }} fit="fill" label={`${label}, light`} testID={`${testID}-light`} style={box} />
      <DarkPicture source={{ path: join(PICTURES, `${name}.dark.png`) }} fit="fill" label={`${label}, dark`} testID={`${testID}-dark`} style={box} />
    </Stack>
  );
};

const Captioned: FC<CaptionedProps> = props => {
  const { caption, name, size, label, testID } = props;

  return (
    <Figure>
      <Text $tone="secondary">{caption}</Text>
      <Picture name={name} size={size} label={label} testID={testID} />
    </Figure>
  );
};

const Comparison: FC<ComparisonProps> = props => {
  const { scale } = props;
  const [version, setVersion] = useState<Version>("exact");
  const size: [number, number] = [SCENE[0] * scale, SCENE[1] * scale];

  return (
    <Page>
      <Note>
        {NOTE.map(line => <NoteText key={line}>{line}</NoteText>)}
      </Note>
      <Pair>
        <Captioned caption={`Exact: drawn at ${scale}`} name={`scene-${scale}-exact`} size={size} label={`The scene drawn at ${scale}`} testID={`scene-${scale}-exact`} />
        <Captioned caption={`Drawn at 2 and shrunk to ${scale}`} name={`scene-${scale}-shrunk`} size={size} label={`The scene drawn at 2 and shrunk to ${scale}`} testID={`scene-${scale}-shrunk`} />
      </Pair>
      <Flip>
        <SegmentedControl label="Which picture" options={VERSION_OPTIONS} value={version} onChange={setVersion} />
        <Picture name={`scene-${scale}-${version}`} size={size} label={`The scene at ${scale}, ${version}`} testID={`scene-${scale}-flip`} />
      </Flip>
    </Page>
  );
};

const LineCell: FC<LineCellProps> = props => {
  const { way, scale } = props;
  const width = DEVICE_WIDTH[way](scale) / scale;

  if (way === "exact") {
    return (
      <Cell>
        <ExactBox />
        <ExactSeparator />
      </Cell>
    );
  }
  return (
    <Cell>
      <LineBox style={{ bw: width }} />
      <LineSeparator style={{ bws: [width, 0, 0, 0] }} />
    </Cell>
  );
};

/** The line fixture at one scale: the three ways side by side, each in a cell of 112 by 72 points
 *  (the pictures' script cuts them apart). */
const Lines: FC<LinesProps> = props => {
  const { scale } = props;

  return (
    <Cells>
      {WAYS.map(way => <LineCell key={way} way={way} scale={scale} />)}
    </Cells>
  );
};

const LinePage: FC = () => (
  <Page>
    <Note>
      {LINE_NOTE.map(line => <NoteText key={line}>{line}</NoteText>)}
    </Note>
    {SCALES.map(scale => (
      <ScaleRow key={scale}>
        <Text $weight="semibold">{`At ${scale}`}</Text>
        <Ways>
          {WAYS.map(way => (
            <WayFigure key={way}>
              <NoteText>{`${WAY_CAPTIONS[way]}: ${DEVICE_WIDTH[way](scale)} px`}</NoteText>
              <Picture name={`lines-${scale}-${way}`} size={[CELL[0] * scale, CELL[1] * scale]} label={`A 1 pt line at ${scale}, ${WAY_CAPTIONS[way].toLowerCase()}`} testID={`lines-${scale}-${way}`} />
            </WayFigure>
          ))}
        </Ways>
      </ScaleRow>
    ))}
  </Page>
);

/** The scene the pictures are made from: a window with a toolbar (a title and a subtitle, icon
 *  buttons), a sidebar row with an icon, 13 and 11 pt text, a bordered panel with a separator, a
 *  text field, a checkbox and a button, and the window's rounded corner on the sunken background. */
const Scene: FC = () => (
  <WindowFrame
    title="Documents"
    width={SCENE[0] - 16}
    height={SCENE[1] - 16}
    toolbar={
      <Toolbar label="Documents">
        <ToolbarTitle title="Documents" subtitle="12 items" />
        <ToolbarSpace />
        <ToolbarGroup label="Actions">
          <IconButton icon={plus} label="New" />
          <IconButton icon={share} label="Share" />
        </ToolbarGroup>
      </Toolbar>
    }
  >
    <SceneLayout>
      <SceneSide>
        <Sidebar
          label="Places"
          sections={[{ id: "places", items: [
            { id: "recents", label: "Recents", icon: clock },
            { id: "documents", label: "Documents", icon: folder },
            { id: "downloads", label: "Downloads", icon: download },
          ] }]}
          defaultSelected="documents"
        />
      </SceneSide>
      <SceneContent>
        <Column>
          <Text>Quarterly report</Text>
          <Text $tone="secondary" className="text-[11px]">Edited yesterday at 9:41</Text>
        </Column>
        <Panel>
          <PanelRow><Text>Budget review</Text></PanelRow>
          <PanelSeparator />
          <PanelRow><Text $tone="secondary">Letters and notes</Text></PanelRow>
        </Panel>
        <TextInput label="Name" placeholder="Name" />
        <SceneFoot>
          <Checkbox isInitiallyChecked>Show all</Checkbox>
          <Button>Share</Button>
        </SceneFoot>
      </SceneContent>
    </SceneLayout>
  </WindowFrame>
);

//
// Entries.
//

export const ExactAndShrunk125 = entry("Exact and shrunk at 1.25", () => <Comparison scale={1.25} />, { group: "Lab/Display scale", size: [800, 800], padding: 32 });

export const ExactAndShrunk15 = entry("Exact and shrunk at 1.5", () => <Comparison scale={1.5} />, { group: "Lab/Display scale", size: [800, 800], padding: 32 });

export const ExactAndShrunk175 = entry("Exact and shrunk at 1.75", () => <Comparison scale={1.75} />, { group: "Lab/Display scale", size: [800, 800], padding: 32 });

export const OnePointLine = entry("The 1 pt line", () => <LinePage />, { group: "Lab/Display scale", size: [800, 560], padding: 32 });

export const SceneFixture = entry("Scene", () => <Scene />, { group: "Lab/Display scale", size: [SCENE[0], SCENE[1]], background: "sunken", padding: 8, hidden: true });

export const Lines125 = entry("Lines at 1.25", () => <Lines scale={1.25} />, { group: "Lab/Display scale", size: [CELL[0] * 3, CELL[1]], padding: 0, hidden: true });

export const Lines15 = entry("Lines at 1.5", () => <Lines scale={1.5} />, { group: "Lab/Display scale", size: [CELL[0] * 3, CELL[1]], padding: 0, hidden: true });

export const Lines175 = entry("Lines at 1.75", () => <Lines scale={1.75} />, { group: "Lab/Display scale", size: [CELL[0] * 3, CELL[1]], padding: 0, hidden: true });

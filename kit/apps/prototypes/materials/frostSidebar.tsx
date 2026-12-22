// The frost round's sidebar (T061): a window's sidebar over its content (a picture, and a
// conversation's lines of text running behind it), its heading in tertiary ink, its rows in
// primary and their counts in secondary.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t, Tr } from "@rouge-kit/intl";
import { Column, Row } from "@rouge-kit/components";
import { Poster } from "./poster.tsx";
import { SCENE_H, SCENE_W } from "./frostScene.tsx";

//
// Constants.
//

const SIDEBAR_W = 210;
const PLACES = [
  { label: t`Home`, count: "" },
  { label: t`Desktop`, count: "12" },
  { label: t`Documents`, count: "348" },
  { label: t`Downloads`, count: "27" },
  { label: t`Pictures`, count: "1,204" },
  { label: t`Music`, count: "86" },
];
const LINES = [
  "The ferry leaves at seven, so we should be at the pier by half past six with the bags.",
  "I'll bring the blue umbrella and the thermos; can you pick up bread on the way?",
  "Sounds good. The forecast says sun after ten, wind from the west, and a calm sea.",
  "Then let's take the long way round the headland and stop at the lighthouse for lunch.",
  "Perfect. I'll send the photos from last year so we remember where the path starts.",
  "See you at the pier!",
];

//
// Props.
//

interface FrostSidebarProps {
  readonly paint: Record<string, unknown>;
}

//
// Style.
//

const Content = tiwi(Column)`
  gap-3
  px-4
  pt-4
  bg-surface-1
`;

const Picture = tiwi.view`
  relative
  overflow-hidden
  rounded-lg
  corner-continuous
`;

const Line = tiwi.text`
  text-[13px]
  text-primary
  whitespace-normal
`;

const Pane = tiwi(Column)`
  gap-0.5
  pt-4
  px-2.5
`;

const Heading = tiwi.text`
  px-2
  pb-1
  text-xs
  font-semibold
  text-tertiary
`;

const Place = tiwi(Row)`
  items-center
  h-7
  px-2
  rounded-md
  corner-continuous

  ${{
    selected: "bg-fill-3",
  }}
`;

const PlaceLabel = tiwi.text`
  grow
  text-[13px]
  text-primary
`;

const PlaceCount = tiwi.text`
  text-xs
  text-secondary
`;

const Edge = tiwi.view`
  bg-line-1
`;

//
// Component.
//

export const FrostSidebar: FC<FrostSidebarProps> = props => {
  const { paint } = props;

  return (
    <>
      {/* The content runs under the sidebar: its picture and its lines start at the window's edge. */}
      <Content style={{ abs: [0, 0], w: SCENE_W, h: SCENE_H }}>
        <Picture style={{ w: SCENE_W - 32, h: 160 }}>
          <Poster w={SCENE_W - 32} h={160} seed={5} label="Gallery" />
        </Picture>
        {LINES.map((line) => <Line key={line}>{line}</Line>)}
      </Content>
      <Pane testID="frost-sidebar" style={{ abs: [0, 0], w: SIDEBAR_W, h: SCENE_H, ...paint }}>
        <Heading><Tr>Favorites</Tr></Heading>
        {PLACES.map((p, i) => (
          <Place key={i} $selected={i === 2}>
            <PlaceLabel>{p.label}</PlaceLabel>
            <PlaceCount>{p.count}</PlaceCount>
          </Place>
        ))}
      </Pane>
      <Edge style={{ abs: [SIDEBAR_W, 0], w: 0.5, h: SCENE_H }} />
    </>
  );
};

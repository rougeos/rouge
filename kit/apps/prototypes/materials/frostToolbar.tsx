// The frost round's toolbar (T061): a unified window's bar with content scrolling under it from
// its first row (a wide picture, then rows of text with a colored thumbnail each), its title in
// primary ink and its count in secondary.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr } from "@rouge-kit/intl";
import { Column, Row } from "@rouge-kit/components";
import { Poster } from "./poster.tsx";
import { SCENE_H, SCENE_W } from "./frostScene.tsx";

//
// Constants.
//

const BAR_H = 52;
const ROWS = [
  { title: "Harbor at dusk", detail: "Lisbon · 24 photos" },
  { title: "Spring market", detail: "Lyon · 18 photos" },
  { title: "Night swim", detail: "Split · 9 photos" },
  { title: "Garden party", detail: "Kyoto · 31 photos" },
  { title: "First snow", detail: "Oslo · 12 photos" },
  { title: "Coast road", detail: "Big Sur · 40 photos" },
  { title: "Rooftops", detail: "Naples · 7 photos" },
  { title: "The long table", detail: "Porto · 22 photos" },
];

//
// Props.
//

interface FrostToolbarProps {
  readonly paint: Record<string, unknown>;
}

//
// Style.
//

const Window = tiwi.view`
  relative
  w-full
  h-full
  bg-surface-1
`;

const Content = tiwi(Column)`
  gap-1
  pb-4
`;

const Banner = tiwi.view`
  relative
  overflow-hidden
`;

const Item = tiwi(Row)`
  items-center
  gap-3
  h-14
  px-4
`;

const Thumb = tiwi.view`
  relative
  overflow-hidden
  size-10
  rounded-md
  corner-continuous
`;

const ItemText = tiwi(Column)`
  gap-0.5
`;

const ItemTitle = tiwi.text`
  text-[13px]
  font-medium
  text-primary
`;

const ItemDetail = tiwi.text`
  text-xs
  text-secondary
`;

const Bar = tiwi(Row)`
  items-center
  gap-2
  px-4
  border-b-hairline
  border-line-1
`;

const Titles = tiwi(Column)`
  grow
`;

const Title = tiwi.text`
  text-[15px]
  font-semibold
  text-primary
`;

const Count = tiwi.text`
  text-xs
  text-secondary
`;

const BarButton = tiwi(Row)`
  items-center
  justify-center
  h-7
  px-3
  rounded-lg
  corner-continuous
  bg-fill-2
`;

const ButtonText = tiwi.text`
  text-xs
  text-primary
`;

//
// Component.
//

export const FrostToolbar: FC<FrostToolbarProps> = props => {
  const { paint } = props;

  return (
    <Window>
      <scroll testID="frost-toolbar-scroller" style={{ abs: [0, 0], w: SCENE_W, h: SCENE_H }}>
        <Content style={{ w: SCENE_W }}>
          <Banner style={{ w: SCENE_W, h: 150 }}>
            <Poster w={SCENE_W} h={150} seed={6} label="Summer" />
          </Banner>
          {ROWS.map((r, i) => (
            <Item key={r.title}>
              <Thumb><Poster w={40} h={40} seed={i * 3 + 1} label="" /></Thumb>
              <ItemText>
                <ItemTitle>{r.title}</ItemTitle>
                <ItemDetail>{r.detail}</ItemDetail>
              </ItemText>
            </Item>
          ))}
        </Content>
      </scroll>
      <Bar testID="frost-toolbar" style={{ abs: [0, 0], w: SCENE_W, h: BAR_H, ...paint }}>
        <Titles>
          <Title><Tr>Library</Tr></Title>
          <Count><Tr>128 photos</Tr></Count>
        </Titles>
        <BarButton><ButtonText><Tr>Sort</Tr></ButtonText></BarButton>
        <BarButton><ButtonText><Tr>Share</Tr></ButtonText></BarButton>
      </Bar>
    </Window>
  );
};

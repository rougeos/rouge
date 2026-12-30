// The photos to choose from, big, one under the other and grouped by color (T2788; owner,
// 2026-12-30: "Just show them in big on canvas so that I can scroll and look at least."). Each is at
// its own proportions. A photo is decoded only while it is near what is seen, so that 35 of them do
// not all sit in memory at once.
import { useRef, useState, type FC } from "react";
import { Image, useViewSize, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { t, Tr } from "@rouge-kit/intl";
import type { ListedPhoto } from "./listedPhotos.ts";

//
// Constants.
//

/** The widest a photo is drawn, and the room at each side of it. */
const WIDEST = 1200;
const SIDE = 24;
const HEADING = 72;
const CAPTION = 56;

//
// Props.
//

interface WallpaperGalleryProps {
  readonly photos: readonly ListedPhoto[];
  readonly testID: string;
}

//
// Style.
//

const Gallery = tiwi.view`
  flex
  flex-col
  grow
  w-full
  h-full
  min-h-0
  bg-surface-1
`;

const Scroll = tiwi.scroll`
  grow
  min-h-0
`;

const Content = tiwi.view`
  flex
  flex-col
  items-center
`;

const Heading = tiwi.view`
  flex
  flex-col
  justify-end
  pb-3
`;

const HeadingText = tiwi.text`
  text-2xl
  font-semibold
  text-primary
`;

const Frame = tiwi.view`
  rounded-lg
`;

const Caption = tiwi.view`
  flex
  flex-row
  items-center
  gap-3
`;

const Name = tiwi.text`
  text-lg
  text-primary
`;

const Badge = tiwi.view`
  px-3
  py-1
  rounded-full
  bg-accent
`;

const BadgeText = tiwi.text`
  text-base
  font-semibold
  text-on-accent
`;

const Empty = tiwi.text`
  p-8
  text-base
  text-secondary
  whitespace-normal
`;

//
// Component.
//

export const WallpaperGallery: FC<WallpaperGalleryProps> = props => {
  const { photos, testID } = props;
  const box = useRef<HostNode>(null);
  const size = useViewSize(box);
  const [top, setTop] = useState(0);
  const width = Math.min(WIDEST, Math.max(0, (size?.width ?? 0) - 2 * SIDE));
  const seen = size?.height ?? 0;
  let y = 0;
  return (
    <Gallery ref={box} measure testID={testID}>
      {photos.length === 0 ? (
        <Empty><Tr>No photos: build/wallpapers is not on this computer.</Tr></Empty>
      ) : (
        <Scroll onScroll={(at) => setTop(at.y)} testID={`${testID}-scroll`}>
          <Content>
            {width === 0 ? null : photos.map((photo, i) => {
              const isFirst = photo.color !== photos[i - 1]?.color;
              const height = Math.round((width * photo.height) / photo.width);
              y += isFirst ? HEADING : 0;
              const isNear = y + height > top - seen && y < top + 2 * seen;
              y += height + CAPTION;
              return (
                <view key={photo.path} style={{ w: width }}>
                  {isFirst ? (
                    <Heading style={{ h: HEADING }}>
                      <HeadingText>{photo.color}</HeadingText>
                    </Heading>
                  ) : null}
                  <Frame style={{ w: width, h: height, fill: photo.tint, clip: true }} testID={`${testID}-photo-${i + 1}`}>
                    {isNear ? (
                      <Image source={{ path: photo.path }} fit="cover" style={{ w: width, h: height }} label={t.string`${photo.name}, ${photo.color} ${photo.place}`} />
                    ) : null}
                  </Frame>
                  <Caption style={{ h: CAPTION }}>
                    <Name>{t`${photo.name} · ${photo.color} ${photo.place}`}</Name>
                    {photo.isSuggested ? (
                      <Badge>
                        <BadgeText><Tr>Suggested</Tr></BadgeText>
                      </Badge>
                    ) : null}
                  </Caption>
                </view>
              );
            })}
          </Content>
        </Scroll>
      )}
    </Gallery>
  );
};

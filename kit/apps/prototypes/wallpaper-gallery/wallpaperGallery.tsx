// The photos to choose from, a row for each color (T2788; owner, 2026-12-30: "Just show them in big
// on canvas so that I can scroll and look at least."). The page has its own size and no scroll of
// its own, so that the canvas's scroll and zoom move about it: all of them zoomed out, one of them
// big at 100%. Each photo is at its own proportions, all of one width, so that their names can be
// read and compared; words and the suggested ones' outline are large enough for 25%.
import type { FC } from "react";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { t, Tr } from "@rouge-kit/intl";
import type { ListedPhoto } from "./listedPhotos.ts";

//
// Constants.
//

/** A photo's width in points: 35 of them at a scale of 2 are about 143 MiB of pictures, well under
 *  the 256 MiB an app may hold. */
const WIDTH = 640;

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
  items-start
  gap-12
`;

const ColorGroup = tiwi.view`
  flex
  flex-col
  items-start
  gap-4
`;

const ColorName = tiwi.text`
  px-3
  text-[64px]
  leading-[80px]
  font-semibold
  text-primary
`;

const Photos = tiwi.view`
  flex
  flex-row
  items-start
  gap-8
`;

const Card = tiwi.view`
  flex
  flex-col
  items-start
  gap-3
`;

const Outline = tiwi.view`
  border-[12px]
  rounded-[24px]

  ${{
    isSuggested: `
      border-accent
    `,
    isOther: `
      border-transparent
    `,
  }}
`;

const Picture = tiwi.view`
  rounded-[12px]
`;

const Name = tiwi.text`
  px-3
  text-[40px]
  leading-[52px]
  text-primary
`;

const Badge = tiwi.view`
  ml-3
  px-6
  py-1
  rounded-full
  bg-accent
`;

const BadgeText = tiwi.text`
  text-[36px]
  leading-[48px]
  font-semibold
  text-on-accent
`;

const Empty = tiwi.text`
  text-base
  text-secondary
`;

//
// Component.
//

export const WallpaperGallery: FC<WallpaperGalleryProps> = props => {
  const { photos, testID } = props;
  const colors = [...new Set(photos.map((photo) => photo.color))];
  return (
    <Gallery testID={testID}>
      {photos.length === 0 ? <Empty><Tr>No photos: build/wallpapers is not on this computer.</Tr></Empty> : null}
      {colors.map((color) => (
        <ColorGroup key={color}>
          <ColorName>{color}</ColorName>
          <Photos>
            {photos.filter((photo) => photo.color === color).map((photo) => {
              const height = Math.round((WIDTH * photo.height) / photo.width);
              return (
                <Card key={photo.path} testID={`${testID}-${photo.color}-${photo.place}`}>
                  <Outline $isSuggested={photo.isSuggested} $isOther={!photo.isSuggested}>
                    <Picture style={{ w: WIDTH, h: height, fill: photo.tint, clip: true }}>
                      <Image source={{ path: photo.path }} fit="cover" style={{ w: WIDTH, h: height }} label={t.string`${photo.name}, ${photo.color} ${photo.place}`} />
                    </Picture>
                  </Outline>
                  <Name>{t`${photo.name} · ${photo.color} ${photo.place}`}</Name>
                  {photo.isSuggested ? (
                    <Badge>
                      <BadgeText><Tr>Suggested</Tr></BadgeText>
                    </Badge>
                  ) : null}
                </Card>
              );
            })}
          </Photos>
        </ColorGroup>
      ))}
    </Gallery>
  );
};

import type { FC } from "react";
import { Pressable } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { AppPicture } from "./appDetails.ts";

//
// Props.
//

interface AppPicturesProps {
  readonly pictures: readonly AppPicture[];
  /** Of every picture: each has the width that its own shape gives it. */
  readonly height: number;
  readonly onEnlarge: (index: number) => void;
}

//
// Style.
//

const Strip = tiwi.scroll`
  w-full
  shrink-0
  rounded-xl
  corner-continuous
`;

const Pictures = tiwi.view`
  flex
  flex-row
  shrink-0
  gap-fields
`;

const Frame = tiwi(Pressable)`
  group
  flex
  shrink-0
  overflow-hidden
  rounded-xl
  corner-continuous
  focus-visible:ring-2
  ring-focus-ring
  ring-inset
`;

const Picture = tiwi(Image)`
  w-full
  h-full
`;

// The edge keeps a light picture apart from a light page; the press darkens it.
const Edge = tiwi.view`
  absolute
  inset-0
  rounded-xl
  corner-continuous
  border-hairline
  border-line-2
  group-active:bg-scrim
`;

//
// Component.
//

export const AppPictures: FC<AppPicturesProps> = props => {
  const { pictures, height, onEnlarge } = props;
  const total = pictures.length;

  const only = total === 1 ? pictures[0] : undefined;

  // One picture takes the column's width, unless it is upright.
  if (only && only.width > only.height) {
    return (
      <Frame label={only.caption ?? t`Picture`} testID="app-picture-1" className="w-full" style={{ aspect: only.width / only.height }} onPress={() => onEnlarge(0)}>
        <Picture source={only.source} fit="cover" isDecorative />
        <Edge role="none" />
      </Frame>
    );
  }
  return (
    <Strip horizontal scrollBar={false} testID="app-pictures">
      <Pictures role="group" aria-label={t`Pictures`}>
        {pictures.map((picture, i) => {
          const number = i + 1;
          const place = t`Picture ${number} of ${total}`;
          return (
            <Frame key={number} label={picture.caption ?? place} description={picture.caption && place} testID={`app-picture-${number}`}
              style={{ w: Math.round(height * picture.width / picture.height), h: height }} onPress={() => onEnlarge(i)}>
              <Picture source={picture.source} fit="cover" isDecorative />
              <Edge role="none" />
            </Frame>
          );
        })}
      </Pictures>
    </Strip>
  );
};

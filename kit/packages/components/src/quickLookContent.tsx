// What a Quick Look panel shows of one item: its name, its size, the panel's controls and the
// picture. It lives as long as the item is shown (quickLook.tsx keys it by the item's id). All its
// first frame needs is in the item, so the panel is never blank: the thumbnail, or the kind's
// icon, until the file's own picture is on screen.
import { chevronLeft, chevronRight, externalLink, fileText, image, x, type Icon as IconData } from "@rouge-kit/icons";
import { select, t, Tr, type Text } from "@rouge-kit/intl";
import { Image, type ImageErrorKind } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useEffect, useState, type FC } from "react";
import { Icon } from "./icon.tsx";
import { Pressable } from "./pressable.tsx";
import type { QuickLookItem } from "./quickLook.tsx";
import { useQuickLookPicture, type PictureSize } from "./useQuickLookPicture.ts";

//
// Constants.
//

/** How long a picture is waited for before the panel says that it is loading. */
const SLOW_MS = 500;

//
// Props.
//

interface QuickLookContentProps {
  readonly item: QuickLookItem;
  readonly testID: string | undefined;
  readonly onStep: (by: -1 | 1) => void;
  readonly onOpen: () => void;
  readonly onClose: () => void;
}

interface HeaderButtonProps {
  readonly label: Text;
  readonly icon: IconData;
  readonly testID: string | undefined;
  readonly onPress: () => void;
}

//
// Style.
//

const Header = tiwi.view`
  flex
  flex-row
  items-center
  h-11
  ps-2.5
  pe-2.5
  gap-1
`;

// The bare icon button's look (iconButton.tsx) without its place in the Tab order.
const HeaderFrame = tiwi(Pressable)`
  flex
  flex-row
  items-center
  justify-center
  min-w-0
  shrink-0
  size-6
  rounded-md
  corner-continuous
  text-primary
  active:bg-fill-3
`;

const Name = tiwi.text`
  ms-1.5
  text-sm
  font-semibold
  truncate
  min-w-0
  flex-1
`;

const Detail = tiwi.text`
  me-1.5
  text-xs
  text-secondary
  shrink-0
`;

const Stage = tiwi.view`
  relative
  flex
  flex-col
  items-center
  justify-center
  gap-3
  w-full
  h-[325px]
  text-tertiary
`;

const Picture = tiwi(Image)`
  absolute
  inset-0
`;

const Reason = tiwi.text`
  text-sm
  text-secondary
`;

//
// Component.
//

/** One of the panel's controls: pressed by the pointer and by assistive technology, never focused,
 *  so that the caller's list keeps the arrow keys. */
const HeaderButton: FC<HeaderButtonProps> = props => {
  const { label, icon, testID, onPress } = props;

  return (
    <HeaderFrame label={label} isFocusable={false} onPress={onPress} testID={testID}>
      <Icon icon={icon} size={14} />
    </HeaderFrame>
  );
};

export const QuickLookContent: FC<QuickLookContentProps> = props => {
  const { item, testID, onStep, onOpen, onClose } = props;
  const { name, kind, thumbnail } = item;
  const { picture, failure: readFailure } = useQuickLookPicture(item);
  const [loadedSize, setLoadedSize] = useState<PictureSize>();
  const [drawFailure, setDrawFailure] = useState<ImageErrorKind>();
  const [isSlow, setIsSlow] = useState(false);
  const failure = readFailure ?? drawFailure;
  // Known once the picture is on screen: pixels are in the frame that is given them, a file's bytes
  // when they are decoded.
  const size = picture && "pixels" in picture ? picture.originalSize : loadedSize;

  useEffect(() => {
    const timer = setTimeout(() => setIsSlow(true), SLOW_MS);
    return () => clearTimeout(timer);
  }, []);

  return (
    <>
      <Header>
        <HeaderButton label={t`Close Quick Look`} icon={x} testID={testID && `${testID}-close`} onPress={onClose} />
        <Name testID={testID && `${testID}-name`}>{name}</Name>
        {size ? <Detail testID={testID && `${testID}-size`}><Tr>{size.width} × {size.height}</Tr></Detail>
          : isSlow && !failure ? <Detail testID={testID && `${testID}-loading`}><Tr>Loading…</Tr></Detail>
          : undefined}
        <HeaderButton label={t`Previous`} icon={chevronLeft} testID={testID && `${testID}-previous`} onPress={() => onStep(-1)} />
        <HeaderButton label={t`Next`} icon={chevronRight} testID={testID && `${testID}-next`} onPress={() => onStep(1)} />
        <HeaderButton label={t`Open`} icon={externalLink} testID={testID && `${testID}-open`} onPress={onOpen} />
      </Header>
      <Stage>
        {failure || (!size && !thumbnail) ? <Icon icon={kind.startsWith("image/") ? image : fileText} size={64} stroke={1} /> : undefined}
        {failure ? (
          <Reason testID={testID && `${testID}-failure`}>
            {t`${select(failure, {
              unsupported: "There is no preview for this file.",
              corrupt: "This picture is damaged.",
              tooLarge: "This picture is too large to preview.",
              other: "This file can’t be read.",
            })}`}
          </Reason>
        ) : undefined}
        {/* Under the picture until that is on screen: an image draws nothing while it decodes. */}
        {thumbnail && !size && !failure ? <Picture source={{ pixels: thumbnail }} isDecorative testID={testID && `${testID}-thumbnail`} /> : undefined}
        {picture && !failure ? (
          <Picture source={picture} label={name} onLoad={setLoadedSize} onError={error => setDrawFailure(error.kind)} testID={testID && `${testID}-picture`} />
        ) : undefined}
      </Stage>
    </>
  );
};

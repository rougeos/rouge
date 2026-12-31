// What a Quick Look panel shows of one item: its name, its size, the panel's controls and the
// picture. It lives as long as the item is shown (quickLook.tsx keys it by the item's id). All its
// first frame needs is in the item, so the panel is never blank: the thumbnail, or the kind's
// icon, until the file's own picture is on screen.
import { chevronLeft, chevronRight, externalLink, fileText, image, x, type Icon as IconData } from "@rouge-kit/icons";
import { select, t, Tr, type Text } from "@rouge-kit/intl";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useEffect, useState, type FC } from "react";
import { Icon } from "./icon.tsx";
import { Pressable } from "./pressable.tsx";
import type { QuickLookItem } from "./quickLook.tsx";
import { useQuickLookPicture } from "./useQuickLookPicture.ts";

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
  readonly onOpen: (() => void) | undefined;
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
  shrink-0
  h-10
  px-controls
  gap-related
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
  truncate-fade
  min-w-0
  flex-1
`;

const Detail = tiwi.text`
  me-1.5
  text-xs
  text-secondary
  shrink-0
`;

// Its size where there is room is what a picture is decoded for (`AREA`, useQuickLookPicture.ts); in a
// short window it gives way, and the header does not.
const Stage = tiwi.view`
  relative
  flex
  flex-col
  items-center
  justify-center
  gap-3
  shrink
  min-h-0
  w-full
  h-[325px]
  text-secondary
`;

const Picture = tiwi(Image)`
  absolute
  inset-0
`;

const Reason = tiwi.text`
  text-xs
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
  const { picture, failure } = useQuickLookPicture(item);
  const [isSlow, setIsSlow] = useState(false);
  const size = picture?.originalSize;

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
        {onOpen ? <HeaderButton label={t`Open`} icon={externalLink} testID={testID && `${testID}-open`} onPress={onOpen} /> : undefined}
      </Header>
      <Stage>
        {failure || (!picture && !thumbnail) ? <Icon icon={kind.startsWith("image/") ? image : fileText} size={64} stroke={1} /> : undefined}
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
        {/* The picture is drawn by the frame that is given its pixels, so it takes the thumbnail's
            place with no frame of neither. */}
        {thumbnail && !picture && !failure ? <Picture source={{ pixels: thumbnail }} isDecorative testID={testID && `${testID}-thumbnail`} /> : undefined}
        {picture ? <Picture source={{ pixels: picture.pixels }} label={name} testID={testID && `${testID}-picture`} /> : undefined}
      </Stage>
    </>
  );
};

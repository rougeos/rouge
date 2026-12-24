// What a Quick Look panel draws of the item it shows (quickLook.tsx): a title bar with the close
// control, the name and the picture's size, and under it the picture, or the kind's icon and why
// there is none.
import { fileText, image } from "@rouge-kit/icons";
import { select, t, Tr } from "@rouge-kit/intl";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useState, type FC } from "react";
import { Column } from "./column.tsx";
import { Icon } from "./icon.tsx";
import type { QuickLookShown } from "./quickLook.tsx";
import { BAR_HEIGHT, type QuickLookLook, type Size } from "./quickLookSize.ts";
import { Row } from "./row.tsx";
import { WindowControl } from "./windowControl.tsx";

//
// Props.
//

interface QuickLookContentProps {
  readonly shown: QuickLookShown;
  readonly look: QuickLookLook;
  /** The picture's, in points. */
  readonly size: Size;
  /** The picture waited for, this item's or the next one's, is taking long. */
  readonly isSlow: boolean;
  readonly testID: string | undefined;
  readonly onClose: () => void;
}

//
// Style.
//

const Header = tiwi(Row)`
  shrink-0
  items-center

  ${{
    look: {
      flush: `
        ps-3
        pe-4
        gap-2.5
      `,
      inset: `
        ps-1
        pe-2.5
        gap-1.5
      `,
    },
  }}
`;

const Light = tiwi(Row)`
  shrink-0
`;

const Name = tiwi.text`
  text-sm
  font-semibold
  truncate
  min-w-0
  flex-1
`;

const Detail = tiwi.text`
  text-xs
  text-secondary
  shrink-0
`;

// It follows the panel's size through a resize and cuts the picture, which has its own already.
const Stage = tiwi(Column)`
  relative
  flex-1
  min-h-0
  items-center
  justify-center
  gap-3
  overflow-hidden
  text-tertiary

  ${{
    look: {
      flush: "",
      // INSET (quickLookSize.ts), and the window's corner less it.
      inset: `
        mx-2
        mb-2
        rounded-window-card
        corner-continuous
        bg-window-content
      `,
    },
  }}
`;

const Picture = tiwi(Image)`
  shrink-0
`;

const Reason = tiwi.text`
  text-sm
  text-secondary
`;

//
// Component.
//

export const QuickLookContent: FC<QuickLookContentProps> = props => {
  const { shown, look, size, isSlow, testID, onClose } = props;
  const { name, kind, thumbnail, id } = shown.item;
  const { picture, failure } = shown.result;
  const [isOver, setIsOver] = useState(false);

  return (
    <>
      <Header $look={look} style={{ h: BAR_HEIGHT[look] }} role="none">
        <Light role="none" onHoverChange={setIsOver}>
          <WindowControl kind="close" label={t`Close Quick Look`} hasGlyph={isOver} testID={testID && `${testID}-close`} onPress={onClose} />
        </Light>
        <Name testID={testID && `${testID}-name`}>{name}</Name>
        {isSlow ? <Detail testID={testID && `${testID}-loading`}><Tr>Loading…</Tr></Detail>
          : picture ? <Detail testID={testID && `${testID}-size`}><Tr>{picture.originalSize.width} × {picture.originalSize.height}</Tr></Detail>
          : undefined}
      </Header>
      <Stage $look={look} role="none">
        {failure ? (
          <>
            <Icon icon={kind.startsWith("image/") ? image : fileText} size={64} stroke={1} />
            <Reason testID={testID && `${testID}-failure`}>
              {t`${select(failure, {
                unsupported: "There is no preview for this file.",
                corrupt: "This picture is damaged.",
                tooLarge: "This picture is too large to preview.",
                other: "This file can’t be read.",
              })}`}
            </Reason>
          </>
        ) : picture ? (
          <Picture key={`${id}-picture`} source={{ pixels: picture.pixels }} label={name} style={{ w: size.width, h: size.height }} testID={testID && `${testID}-picture`} />
        ) : thumbnail ? (
          <Picture key={`${id}-thumbnail`} source={{ pixels: thumbnail }} isDecorative style={{ w: size.width, h: size.height }} testID={testID && `${testID}-thumbnail`} />
        ) : undefined}
      </Stage>
    </>
  );
};

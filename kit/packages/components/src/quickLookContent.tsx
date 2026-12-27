// What a Quick Look panel draws of the item it shows (quickLook.tsx): a title bar with the close
// control, the name and the picture's size, and under it the picture, or the kind's icon and why
// there is none.
import { fileText, image } from "@rouge-kit/icons";
import { select, t, Tr } from "@rouge-kit/intl";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useState, type FC, type ReactNode } from "react";
import { Column } from "./column.tsx";
import { Icon } from "./icon.tsx";
import type { QuickLookShown } from "./quickLook.tsx";
import { QuickLookPages, type QuickLookPagesView } from "./quickLookPages.tsx";
import { BAR_HEIGHT, type QuickLookLook, type Size } from "./quickLookSize.ts";
import { Row } from "./row.tsx";
import { WindowControl } from "./windowControl.tsx";
import { WindowTitle } from "./windowTitle.tsx";

//
// Props.
//

interface QuickLookContentProps {
  readonly shown: QuickLookShown;
  readonly look: QuickLookLook;
  /** Beside a PDF's pages, for the round's comparison alone (T102). */
  readonly thumbnails: ReactNode;
  /** The picture's, or the place of a PDF's page, in points. */
  readonly size: Size;
  /** How much of a PDF's pages is seen at once. */
  readonly height: number;
  readonly inView: QuickLookPagesView;
  /** The picture waited for, this item's or the next one's, is taking long. */
  readonly isSlow: boolean;
  readonly testID: string | undefined;
  readonly onLook: (inView: QuickLookPagesView) => void;
  readonly onClose: () => void;
}

//
// Style.
//

// WindowFrame without a toolbar. The close light is centered 19 pt from both edges.
const Header = tiwi(Row)`
  shrink-0
  items-center
  ps-[13px]
  pe-3
`;

// Let the balance give way before cutting the name, as WindowFrame does.
const Start = tiwi(Column)`
  min-w-3
  shrink-100
`;

const Light = tiwi(Row)`
  self-start
  -mx-1
`;

const Spacer = tiwi.view`
  flex-1
  min-w-0
`;

const Name = tiwi(Row)`
  mx-3
  shrink
  min-w-0
`;

const End = tiwi(Row)`
  shrink-0
  min-w-3
  justify-end
`;

const Detail = tiwi.text`
  text-xs

  ${{
    look: {
      flush: "text-secondary",
      inset: "text-secondary-material",
    },
  }}
`;

// Match the actual size label, including localized digits. Like TextInput's
// placeholder width this copy has no ink or accessibility node.
const Balance = tiwi(Detail)`
  h-0
  self-start
  overflow-hidden
  opacity-0
`;

const Stage = tiwi(Column)`
  relative
  flex-1
  min-h-0
  items-center
  justify-center
  gap-3
  overflow-hidden
  text-secondary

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

const Pages = tiwi(Row)`
  w-full
  flex-1
  min-h-0
`;

const Beside = tiwi(Column)`
  h-full
  flex-1
  min-w-0
`;

const Reason = tiwi.text`
  text-sm
  text-secondary
`;

//
// Component.
//

export const QuickLookContent: FC<QuickLookContentProps> = props => {
  const { shown, look, thumbnails, size, height, inView, isSlow, testID, onLook, onClose } = props;
  const { name, kind, thumbnail } = shown.item;
  const { picture, failure } = shown.result;
  const { pages } = shown;
  const [isOver, setIsOver] = useState(false);
  const detail = isSlow ? <Tr>Loading…</Tr>
    : picture ? <Tr>{picture.originalSize.width} × {picture.originalSize.height}</Tr>
    : pages?.count !== undefined && !failure ? <Tr>Page {inView.page} of {pages.count}</Tr>
    : undefined;
  const box = { w: size.width, h: size.height };

  return (
    <>
      <Header style={{ h: BAR_HEIGHT }} role="none">
        <Start role="none">
          <Balance $look={look} role="none">{detail}</Balance>
          <Light role="none" onHoverChange={setIsOver}>
            <WindowControl kind="close" label={t`Close Quick Look`} hasGlyph={isOver} testID={testID && `${testID}-close`} onPress={onClose} />
          </Light>
        </Start>
        <Spacer role="none" />
        <Name role="none" testID={testID && `${testID}-name`}>
          <WindowTitle title={name} />
        </Name>
        <Spacer role="none" />
        <End role="none" testID={testID && `${testID}-detail`}>
          {detail && <Detail $look={look} testID={testID && `${testID}-${isSlow ? "loading" : "size"}`}>{detail}</Detail>}
        </End>
      </Header>
      <Stage $look={look} role="none">
        {failure ? (
          <>
            <Icon icon={kind.startsWith("image/") ? image : fileText} size={64} stroke={1} />
            <Reason testID={testID && `${testID}-failure`}>
              {pages ? t`${select(failure, {
                unsupported: "There is no preview for this file.",
                corrupt: "This PDF is damaged.",
                tooLarge: "This PDF is too large to preview.",
                locked: "This PDF needs a password.",
                other: "This file can’t be read.",
              })}` : t`${select(failure, {
                unsupported: "There is no preview for this file.",
                corrupt: "This picture is damaged.",
                tooLarge: "This picture is too large to preview.",
                other: "This file can’t be read.",
              })}`}
            </Reason>
          </>
        ) : pages ? (
          <Pages key={shown.item.id} role="none">
            {thumbnails}
            <Beside role="none">
              <QuickLookPages name={name} pages={pages} size={size} height={height} inView={inView} testID={testID} onLook={onLook} />
            </Beside>
          </Pages>
        ) : picture ? (
          <Picture source={{ pixels: picture.pixels }} fit="cover" label={name} style={box} testID={testID && `${testID}-picture`} />
        ) : thumbnail ? (
          <Picture source={{ pixels: thumbnail }} fit="cover" isDecorative style={box} testID={testID && `${testID}-picture`} />
        ) : undefined}
      </Stage>
    </>
  );
};

// What a Quick Look panel draws of the item it shows (quickLook.tsx): a title bar with the close
// control, the name and the picture's size, and under it the picture, or the kind's icon and why
// there is none. A PDF's thumbnails stand beside that, as a window's sidebar does.
import { fileText, image, sidebar } from "@rouge-kit/icons";
import { select, t, Tr } from "@rouge-kit/intl";
import { Image, native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useRef, useState, type FC } from "react";
import { Column } from "./column.tsx";
import { Icon } from "./icon.tsx";
import type { PagesInView } from "./pageLayout.ts";
import { Pressable } from "./pressable.tsx";
import type { QuickLookShown } from "./quickLook.tsx";
import { QuickLookPages } from "./quickLookPages.tsx";
import { BAR_HEIGHT, type QuickLookLook, type Size } from "./quickLookSize.ts";
import { PageThumbnails } from "./pageThumbnails.tsx";
import { Row } from "./row.tsx";
import type { QuickLookPageRange } from "./useQuickLookPages.ts";
import { WindowControl } from "./windowControl.tsx";
import { WindowTitle } from "./windowTitle.tsx";

//
// Props.
//

interface QuickLookContentProps {
  readonly shown: QuickLookShown;
  readonly look: QuickLookLook;
  /** The thumbnails of a PDF's pages: `undefined` where they are not offered. */
  readonly areThumbnailsShown: boolean | undefined;
  /** The picture's, in points; of a PDF, the width of its pages and how much of them is seen at once. */
  readonly size: Size;
  /** Where each of a PDF's pages starts (`QuickLookPagesSizes`). */
  readonly tops: readonly number[];
  readonly inView: PagesInView;
  /** The picture waited for, this item's or the next one's, is taking long. */
  readonly isSlow: boolean;
  readonly testID: string | undefined;
  readonly onLook: (inView: PagesInView) => void;
  readonly onThumbnailsLook: (inView: QuickLookPageRange) => void;
  readonly onThumbnailsChange: (areShown: boolean) => void;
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

const Controls = tiwi(Row)`
  self-start
  items-center
  gap-2
`;

const Light = tiwi(Row)`
  -mx-1
`;

// As a bare icon button, but it never takes the focus from the caller's list.
const Toggle = tiwi(Pressable)`
  flex
  items-center
  justify-center
  shrink-0
  size-6
  rounded-[9px]
  corner-continuous
  text-primary
  active:bg-fill-3

  ${{
    on: `
      bg-fill-4
      active:bg-fill-5
    `,
  }}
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

const Body = tiwi(Row)`
  flex-1
  min-h-0
  items-stretch
`;

const Stage = tiwi(Column)`
  relative
  flex-1
  min-w-0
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
    // The thumbnails end at it.
    beside: "ms-0",
  }}
`;

const Thumbnails = tiwi(PageThumbnails)`
  ${{
    look: {
      // The panel is as white as the paper there.
      flush: "bg-surface-3",
      inset: "",
    },
  }}
`;

const Picture = tiwi(Image)`
  shrink-0
`;

const Reason = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

export const QuickLookContent: FC<QuickLookContentProps> = props => {
  const { shown, look, areThumbnailsShown, size, tops, inView, isSlow, testID, onLook, onThumbnailsLook, onThumbnailsChange, onClose } = props;
  const { name, kind, thumbnail } = shown.item;
  const { picture, failure } = shown.result;
  const { pages } = shown;
  const [isOver, setIsOver] = useState(false);
  const columnRef = useRef<HostNode>(null);
  const detail = isSlow ? <Tr>Loading…</Tr>
    : picture ? <Tr>{picture.originalSize.width} × {picture.originalSize.height}</Tr>
    : pages?.count !== undefined && !failure ? <Tr>Page {inView.page} of {pages.count}</Tr>
    : undefined;
  const box = { w: size.width, h: size.height };
  const showPage = (page: number) => {
    if (columnRef.current) {
      native.scrollTo(columnRef.current, 0, tops[page - 1]!);
    }
  };

  return (
    <>
      <Header style={{ h: BAR_HEIGHT }} role="none">
        <Start role="none">
          <Balance $look={look} role="none">{detail}</Balance>
          <Controls role="none">
            <Light role="none" onHoverChange={setIsOver}>
              <WindowControl kind="close" label={t`Close Quick Look`} hasGlyph={isOver} testID={testID && `${testID}-close`} onPress={onClose} />
            </Light>
            {areThumbnailsShown === undefined ? undefined : (
              <Toggle label={t`Thumbnails`} $on={areThumbnailsShown} isPressed={areThumbnailsShown} isFocusable={false} testID={testID && `${testID}-thumbnails-button`} onPress={() => onThumbnailsChange(!areThumbnailsShown)}>
                <Icon icon={sidebar} size={14} stroke={1.75} />
              </Toggle>
            )}
          </Controls>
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
      <Body role="none">
        {areThumbnailsShown && pages ? (
          <Thumbnails
            key={shown.item.id}
            $look={look}
            count={pages.count ?? 0}
            shapes={pages.shapes}
            thumbnails={new Map([...pages.thumbnails].map(([page, pixels]) => [page, { pixels }]))}
            page={inView.page}
            label={t`Thumbnails`}
            height={size.height}
            testID={testID}
            onChoose={showPage}
            onLook={onThumbnailsLook}
          />
        ) : undefined}
        <Stage $look={look} $beside={areThumbnailsShown && pages !== undefined} role="none">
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
          ) : pages && tops.length > 1 ? (
            <QuickLookPages key={shown.item.id} name={name} pages={pages} width={size.width} tops={tops} height={size.height} inView={inView} columnRef={columnRef} testID={testID} onLook={onLook} />
          ) : picture ? (
            <Picture source={{ pixels: picture.pixels }} fit="cover" label={name} style={box} testID={testID && `${testID}-picture`} />
          ) : thumbnail ? (
            <Picture source={{ pixels: thumbnail }} fit="cover" isDecorative style={box} testID={testID && `${testID}-picture`} />
          ) : undefined}
        </Stage>
      </Body>
    </>
  );
};

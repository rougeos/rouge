// Quick Look: a file shown over the window it is chosen in, without opening its app (T102;
// docs/proposals/quick-look.md). Rendering it shows the panel, another item changes what it shows,
// removing it dismisses it. The caller keeps the selection and the keyboard: the panel is not
// modal, its controls take presses and never the focus, so the arrow keys go on moving the
// caller's list.
//
// From item to item it keeps what it shows, whole, until the next item's picture is decoded or has
// failed (the owner, 2026-12-24: "let's also wait for the new image to be loaded before we switch").
// Then the name, picture and panel size change together in one commit. Only opening and closing
// animate (T650). A picture passed over on the way never replaces the last ready one.
// The two looks are for the design round (quickLookSize.ts).
import { CloseQuickLook, useCommandHandler } from "@rouge-kit/commands";
import type { OpenFile } from "@rouge-kit/fs";
import { t, Tr } from "@rouge-kit/intl";
import { useViewSize, type DecodedImage, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useEffect, useId, useRef, useState, type FC } from "react";
import { Column } from "./column.tsx";
import { OnMaterial } from "./material-context.ts";
import { useInPreview } from "./preview.tsx";
import { QuickLookContent } from "./quickLookContent.tsx";
import { FIRST_VIEW, type QuickLookPagesView } from "./quickLookPages.tsx";
import { QuickLookPagesReading } from "./quickLookPagesReading.tsx";
import { QuickLookReading } from "./quickLookReading.tsx";
import { quickLookPagesSizes, quickLookSizes, type QuickLookLook } from "./quickLookSize.ts";
import { Row } from "./row.tsx";
import type { QuickLookPageFailure, QuickLookPageRange, QuickLookPagesController } from "./useQuickLookPages.ts";
import type { QuickLookPictureController } from "./useQuickLookPicture.ts";
import { WindowControl } from "./windowControl.tsx";

//
// Types.
//

export interface QuickLookItem {
  /** Names this content, not the file: give another id when the file's content changes, also when
   *  it is replaced under the same name. While the id stays the same, the file is not read again:
   *  in a folder that tells of no changes, the panel shows what it read until it is opened again. */
  readonly id: string;
  readonly name: string;
  /** Its MIME type as the caller knows it: a hint, for the icon and for whether there is a
   *  picture to read. */
  readonly kind: string;
  /** A small picture the caller already holds: the panel opens on it at once, for the first item
   *  shown. It stays the caller's: the panel never releases it. */
  readonly thumbnail: DecodedImage | undefined;
  /** Opens the file, read only (`openRegularFile` of `@rouge-kit/fs`). Called at most once each time
   *  the item is shown; the framework closes the file, also when it comes after the item or the
   *  panel has gone. `signal` fires when the item is no longer shown: an open that is still waiting
   *  can stop. */
  readonly open: (signal: AbortSignal) => Promise<OpenFile>;
}

/** What the panel draws: an item, and what its file turned out to hold. */
export interface QuickLookShown {
  readonly item: QuickLookItem;
  readonly result: Omit<QuickLookPictureController, "failure"> & { readonly failure: QuickLookPageFailure | undefined };
  /** A PDF's, in place of a picture. */
  readonly pages?: QuickLookPagesController;
}

//
// Constants.
//

/** How long a picture is waited for before the panel says that it is loading. */
const SLOW_MS = 500;

const PDF = "application/pdf";

/** Around the panel, to the window's edges and to the bars above and below. */
const MARGIN = 16;

/** For what is no PDF. */
const NO_PAGES: readonly number[] = [0];

//
// Props.
//

export interface QuickLookProps {
  /** The item chosen. The panel names it once its picture is there. */
  readonly item: QuickLookItem;
  /** For the round's comparison alone (T650). `flush` when absent. */
  readonly look?: QuickLookLook;
  /** A PDF's pages have their thumbnails beside them. The caller keeps this, with its window's state,
   *  for every PDF and for the next time. */
  readonly areThumbnailsShown?: boolean;
  readonly testID?: string;
  /** The person asked, in the panel, for the item before or after. The caller selects it, or does
   *  nothing at the end of its list. */
  readonly onStep: (by: -1 | 1) => void;
  /** The person asked, in the panel, to open the item it names, `item`, with its app. While the
   *  panel waits for a picture that is not the one chosen. Left out, the panel has no Open button: a
   *  file chooser's preview must not start another app. */
  readonly onOpen?: (item: QuickLookItem) => void;
  /** The person showed or hid the thumbnails. Without it the panel has no button for them. */
  readonly onThumbnailsChange?: (areShown: boolean) => void;
  /** Dismissed, by Escape or the panel's close button. It draws nothing from here on; the caller
   *  removes it. */
  readonly onClose: () => void;
}

//
// Style.
//

// The room the panel has in a window: as high as what the panel is rendered in, so that whatever the
// app lays out above and below that stays in sight; and wider than any window, so that the panel may
// lie over a sidebar. It draws nothing.
const Room = tiwi.view`
  absolute
  inset-y-0
  -start-[10000px]
  -end-[10000px]
`;

// As wide as the window, less MARGIN at each side.
const Across = tiwi.view`
  absolute
  start-4
  end-4
  top-0
  h-0
`;

// At the window's end: what is centered in the window is placed from here.
const Corner = tiwi.view`
  absolute
  end-0
  top-0
  size-0
`;

// It only places the panel, in the middle of the window and of the room: it takes no press and no
// focus, so the list beside the panel still takes its own presses. Keep enter and exit scales on
// their own. A motion setting on either container would also animate changes to the picture's size.
const Center = tiwi(Column)`
  items-center
  justify-center
  exit-scale-85

  ${{
    // In a preview: in place, over its container.
    place: {
      preview: `
        absolute
        inset-0
        p-4
      `,
      window: "",
    },
  }}
`;

// In a preview, the size of the padding box: the room the panel has.
const PreviewRoom = tiwi.view`
  absolute
  inset-4
`;

// The opening alone. Keep the same entrance across choices, centered in the room.
const Entrance = tiwi(Column)`
  w-full
  h-full
  items-center
  justify-center
  enter-scale-75
`;

// The panel's size and its shadow, which a box that cuts its content would cut too.
const Panel = tiwi(Column)`
  shrink-0
  rounded-window
  corner-continuous
  shadow-dialog
`;

const Frame = tiwi(Column)`
  w-full
  h-full
  rounded-window
  corner-continuous
  overflow-hidden
  text-primary
  ring-[0.5px]
  ring-line-2

  ${{
    look: {
      flush: `
        bg-surface-1
        dark:bg-surface-2
      `,
      inset: `
        bg-material
        backdrop-material
      `,
    },
  }}
`;

// Before there is anything to show: a slow first picture, with no thumbnail.
const Waiting = tiwi(Row)`
  items-center
  gap-2
  px-3
  h-10
  rounded-window
  corner-continuous
  bg-surface-1
  dark:bg-surface-2
  ring-[0.5px]
  ring-line-2
  shadow-dialog
`;

const Status = tiwi.text`
  text-sm
  text-primary
`;

//
// Component.
//

/** The file shown over its window until it is dismissed. Render it while shown, inside a
 *  `CommandWindow` whose shortcut table has `CloseQuickLook`, `PreviousPage` and `NextPage`, and beside
 *  the files, in the element that lies between the window's bars: the panel stays within that
 *  element's height, above and below, also when a bar grows. In a preview it draws in place, over its
 *  container. */
export const QuickLook: FC<QuickLookProps> = props => {
  const { item, look = "flush", areThumbnailsShown = false, testID, onThumbnailsChange, onClose } = props;
  const [isClosed, setIsClosed] = useState(false);
  // At once, where the state is only known at the next render: a second Escape can come before it.
  const hasClosed = useRef(false);
  const [last, setLast] = useState<QuickLookShown | undefined>(item.thumbnail && { item, result: { picture: undefined, failure: undefined } });
  const [slowId, setSlowId] = useState<string>();
  // Of the PDF with this id; any other is at its start, also one come back to.
  const [viewOf, setViewOf] = useState<{ readonly id: string; readonly inView: QuickLookPagesView; readonly thumbnailsInView: QuickLookPageRange | undefined }>();
  const roomRef = useRef<HostNode>(null);
  const acrossRef = useRef<HostNode>(null);
  const inPlace = useViewSize(roomRef);
  const across = useViewSize(acrossRef);
  const isPreview = useInPreview();
  const id = useId();
  const [roomKey, cornerKey] = [`quick-look${id}-room`, `quick-look${id}-corner`];
  const close = () => {
    if (hasClosed.current) return;
    hasClosed.current = true;
    setIsClosed(true);
    onClose();
  };
  const tell = (next: QuickLookShown) => {
    setLast(next);
    setViewOf(was => was?.id === next.item.id ? was : undefined);
  };
  useCommandHandler(CloseQuickLook, close, { isEnabled: !isClosed });

  // The item chosen, as the caller describes it now, once its picture is there.
  const shown = last?.item.id === item.id ? { ...last, item } : last;
  const isWaiting = shown?.item.id !== item.id || (!shown.result.picture && !shown.pages && !shown.result.failure);
  const isSlow = isWaiting && slowId === item.id;

  useEffect(() => {
    if (!isWaiting || isClosed) return undefined;
    const timer = setTimeout(() => setSlowId(item.id), SLOW_MS);
    return () => {
      clearTimeout(timer);
      setSlowId(undefined);
    };
  }, [item.id, isWaiting, isClosed]);

  if (isClosed) {
    return undefined;
  }
  const room = isPreview ? inPlace : inPlace && across && { width: across.width, height: Math.max(1, inPlace.height - 2 * MARGIN) };
  const picture = shown?.result.picture;
  const shape = shown?.result.failure ? undefined : picture?.originalSize ?? shown?.item.thumbnail;
  const pages = shown?.result.failure ? undefined : shown?.pages;
  const inViewOf = (id: string) => viewOf?.id === id ? viewOf : { inView: FIRST_VIEW, thumbnailsInView: undefined };
  // One page needs none.
  const hasThumbnails = pages?.count !== undefined && pages.count > 1 && onThumbnailsChange ? areThumbnailsShown : undefined;
  const pagesSizes = room && pages?.shape && pages.count !== undefined ? quickLookPagesSizes(look, room, pages.shape, pages.count, hasThumbnails === true, pages.shapes) : undefined;
  const pictureSizes = shown && room && quickLookSizes(look, room, shape, picture !== undefined);
  const sizes = pagesSizes ? { panel: pagesSizes.panel, picture: { width: pagesSizes.width, height: pagesSizes.height } } : pictureSizes;
  // The reading that holds the picture on screen stays while the next one goes on.
  const readings = shown && (picture || pages) && shown.item.id !== item.id ? [shown.item, item] : [item];
  const panel = (
    <Center
      $place={isPreview ? "preview" : "window"}
      role="none"
      overlay={isPreview ? undefined : { anchor: cornerKey, side: "start", within: roomKey, margin: MARGIN, fit: true, restore: false }}
      style={isPreview || !room ? undefined : { w: room.width, h: room.height }}
      onDismiss={isPreview ? undefined : close}
    >
      {isPreview ? <PreviewRoom ref={roomRef} role="none" /> : undefined}
      {readings.map(read => read.kind === PDF ? (
        <QuickLookPagesReading
          key={read.id}
          item={read}
          inView={inViewOf(read.id).inView}
          thumbnailsInView={areThumbnailsShown ? inViewOf(read.id).thumbnailsInView : undefined}
          onRead={pages => tell({ item: read, result: { picture: undefined, failure: pages.failure }, pages })}
        />
      ) : (
        <QuickLookReading key={read.id} item={read} onRead={result => tell({ item: read, result })} />
      ))}
      {shown && sizes ? (
        <Entrance key="panel" role="none">
          <Panel style={{ w: sizes.panel.width, h: sizes.panel.height }} isFloatingPanel role="group" aria-label={t`Quick Look`} testID={testID}>
            <Frame $look={look} role="none">
              <OnMaterial.Provider value={look === "inset"}>
                <QuickLookContent
                  shown={shown}
                  look={look}
                  areThumbnailsShown={hasThumbnails}
                  size={sizes.picture}
                  tops={pagesSizes?.tops ?? NO_PAGES}
                  inView={inViewOf(shown.item.id).inView}
                  thumbnailsInView={inViewOf(shown.item.id).thumbnailsInView}
                  isSlow={isSlow}
                  testID={testID}
                  onLook={inView => setViewOf(was => ({ id: shown.item.id, inView, thumbnailsInView: was?.id === shown.item.id ? was.thumbnailsInView : undefined }))}
                  onThumbnailsLook={thumbnailsInView => setViewOf(was => ({ id: shown.item.id, inView: was?.id === shown.item.id ? was.inView : FIRST_VIEW, thumbnailsInView }))}
                  onThumbnailsChange={areShown => onThumbnailsChange?.(areShown)}
                  onClose={close}
                />
              </OnMaterial.Provider>
            </Frame>
          </Panel>
        </Entrance>
      ) : isSlow ? (
        <Waiting key="waiting" isFloatingPanel role="group" aria-label={t`Quick Look`} testID={testID && `${testID}-waiting`}>
          <WindowControl kind="close" label={t`Close Quick Look`} hasGlyph onPress={close} />
          <Status><Tr>Loading…</Tr></Status>
        </Waiting>
      ) : undefined}
    </Center>
  );
  return isPreview ? panel : (
    <>
      <Room ref={roomRef} role="none" testID={roomKey} />
      <Across ref={acrossRef} role="none" overlay={{ modal: false }}>
        <Corner role="none" testID={cornerKey} />
      </Across>
      {panel}
    </>
  );
};

// Quick Look: a file shown over the window it is chosen in, without opening its app (T102;
// docs/proposals/quick-look.md). Rendering it shows the panel, another item changes what it shows,
// removing it dismisses it. The caller keeps the selection and the keyboard: the panel is not
// modal, its controls take presses and never the focus, so the arrow keys go on moving the
// caller's list.
//
// From item to item it keeps what it shows, whole, until the next item's picture is decoded or has
// failed (the owner, 2026-12-24: "let's also wait for the new image to be loaded before we switch").
// Then the name, the picture and the panel's size change in one commit, and the panel takes the new
// picture's shape on the standard's Resize. Only the newest choice is read: one passed over on the
// way is never shown. Its two looks are for the round to choose from (T650; quickLookSize.ts).
import { CloseQuickLook, useCommandHandler } from "@rouge-kit/commands";
import type { OpenFile } from "@rouge-kit/fs";
import { t, Tr } from "@rouge-kit/intl";
import { useViewSize, type DecodedImage, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useEffect, useRef, useState, type FC } from "react";
import { Column } from "./column.tsx";
import { OnMaterial } from "./material-context.ts";
import { useInPreview } from "./preview.tsx";
import { QuickLookContent } from "./quickLookContent.tsx";
import { QuickLookReading } from "./quickLookReading.tsx";
import { quickLookSizes, type QuickLookLook } from "./quickLookSize.ts";
import { Row } from "./row.tsx";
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
  readonly result: QuickLookPictureController;
}

//
// Constants.
//

/** How long a picture is waited for before the panel says that it is loading. */
const SLOW_MS = 500;

//
// Props.
//

export interface QuickLookProps {
  /** The item chosen. The panel names it once its picture is there. */
  readonly item: QuickLookItem;
  /** For the round's comparison alone (T650). `flush` when absent. */
  readonly look?: QuickLookLook;
  readonly testID?: string;
  /** The person asked, in the panel, for the item before or after. The caller selects it, or does
   *  nothing at the end of its list. */
  readonly onStep: (by: -1 | 1) => void;
  /** The person asked, in the panel, to open the item it names, `item`, with its app. While the
   *  panel waits for a picture that is not the one chosen. */
  readonly onOpen: (item: QuickLookItem) => void;
  /** Dismissed, by Escape or the panel's close button. It draws nothing from here on; the caller
   *  removes it. */
  readonly onClose: () => void;
}

//
// Style.
//

// It only places the panel: it takes no press and no focus, so the list beside the panel still
// takes its own presses.
const Center = tiwi(Column)`
  absolute
  inset-0
  items-center
  justify-center
  p-4
  motion-appear-out
  exit-scale-85
`;

// The size of the padding box: the room the panel has.
const Room = tiwi.view`
  absolute
  inset-4
`;

// The opening alone. It is as large as the room whatever the panel's size, so it scales about the
// panel's center and its spring has no part in a resize.
const Entrance = tiwi(Column)`
  w-full
  h-full
  items-center
  justify-center
  motion-state
  enter-scale-75
`;

// The panel's size and its shadow, which a box that cuts its content would cut too.
const Panel = tiwi(Column)`
  shrink-0
  rounded-window
  corner-continuous
  shadow-dialog
  motion-resize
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
  motion-resize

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
 *  `CommandWindow` whose shortcut table has `CloseQuickLook`. In a preview it draws in place, over
 *  its container. */
export const QuickLook: FC<QuickLookProps> = props => {
  const { item, look = "flush", testID, onClose } = props;
  const [isClosed, setIsClosed] = useState(false);
  // At once, where the state is only known at the next render: a second Escape can come before it.
  const hasClosed = useRef(false);
  const [last, setLast] = useState<QuickLookShown | undefined>(item.thumbnail && { item, result: { picture: undefined, failure: undefined } });
  const [slowId, setSlowId] = useState<string>();
  const roomRef = useRef<HostNode>(null);
  const room = useViewSize(roomRef);
  const isPreview = useInPreview();
  const close = () => {
    if (hasClosed.current) return;
    hasClosed.current = true;
    setIsClosed(true);
    onClose();
  };
  useCommandHandler(CloseQuickLook, close, { isEnabled: !isClosed });

  // The item chosen, as the caller describes it now, once its picture is there.
  const shown = last?.item.id === item.id ? { ...last, item } : last;
  const isWaiting = shown?.item.id !== item.id || (!shown.result.picture && !shown.result.failure);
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
  const picture = shown?.result.picture;
  const shape = shown?.result.failure ? undefined : picture?.originalSize ?? shown?.item.thumbnail;
  const sizes = shown && room && quickLookSizes(look, room, shape, picture !== undefined);
  // The reading that holds the picture on screen stays while the next one goes on.
  const readings = shown && picture && shown.item.id !== item.id ? [shown.item, item] : [item];
  return (
    <Center role="none" overlay={isPreview ? undefined : { modal: false }} onDismiss={isPreview ? undefined : close}>
      <Room ref={roomRef} role="none" />
      {readings.map(read => <QuickLookReading key={read.id} item={read} onRead={result => setLast({ item: read, result })} />)}
      {shown && sizes ? (
        <Entrance key="panel" role="none">
          <Panel style={{ w: sizes.panel.width, h: sizes.panel.height }} isFloatingPanel role="group" aria-label={t`Quick Look`} testID={testID}>
            <Frame $look={look} role="none">
              <OnMaterial.Provider value={look === "inset"}>
                <QuickLookContent shown={shown} look={look} size={sizes.picture} isSlow={isSlow} testID={testID} onClose={close} />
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
};

// Quick Look: a file shown over the window it is chosen in, without opening its app (T102;
// docs/proposals/quick-look.md). Rendering it shows the panel, another item changes what it shows,
// removing it dismisses it. The caller keeps the selection and the keyboard: the panel is not
// modal, its controls take presses and never the focus, so the arrow keys go on moving the
// caller's list. Its look is plain until the round with the owner decides it (T650).
import { CloseQuickLook, useCommandHandler } from "@rouge-kit/commands";
import type { OpenFile } from "@rouge-kit/fs";
import { t } from "@rouge-kit/intl";
import type { DecodedImage } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useId, useRef, useState, type FC } from "react";
import { Column } from "./column.tsx";
import { OnMaterial } from "./material-context.ts";
import { useInPreview } from "./preview.tsx";
import { QuickLookContent } from "./quickLookContent.tsx";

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
  /** A small picture the caller already holds, shown until the file's own is ready. It stays the
   *  caller's: the panel never releases it. */
  readonly thumbnail: DecodedImage | undefined;
  /** Opens the file, read only (`openRegularFile` of `@rouge-kit/fs`). Called at most once each time
   *  the item is shown; the framework closes the file, also when it comes after the item or the
   *  panel has gone. `signal` fires when the item is no longer shown: an open that is still waiting
   *  can stop. */
  readonly open: (signal: AbortSignal) => Promise<OpenFile>;
}

//
// Props.
//

export interface QuickLookProps {
  readonly item: QuickLookItem;
  readonly testID?: string;
  /** The person asked, in the panel, for the item before or after. The caller selects it, or does
   *  nothing at the end of its list. */
  readonly onStep: (by: -1 | 1) => void;
  /** The person asked, in the panel, to open the item with its app. Left out, the panel has no
   *  Open button: a file chooser's preview must not start another app. */
  readonly onOpen?: () => void;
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

// Where the panel's top end corner is in a window with room for it.
const Corner = tiwi.view`
  absolute
  end-8
  top-[132px]
  size-0
`;

// In a preview: the panel in place, over its container. The space above it gives way before the
// panel does: it grows into what the panel leaves, until the panel stands 132 points down (the
// padding here included).
const Place = tiwi(Column)`
  absolute
  inset-0
  items-end
  py-2
  ps-2
  pe-8
`;

const Above = tiwi.view`
  flex-1
  min-h-0
  max-h-[124px]
`;

// surface-1 (dark: surface-2), a hairline, the window's radius, the dialog shadow.
const Panel = tiwi(Column)`
  shrink
  min-h-0
  w-[520px]
  max-w-full
  rounded-window
  corner-continuous
  overflow-hidden
  bg-surface-1
  dark:bg-surface-2
  text-primary
  border-hairline
  border-line-2
  shadow-dialog
`;

//
// Component.
//

/** The file shown over its window until it is dismissed. Render it while shown, inside a
 *  `CommandWindow` whose shortcut table has `CloseQuickLook`, and beside the files, in the element
 *  that lies between the window's bars: the panel stays within that element's height, above and
 *  below, also when a bar grows. In a preview it draws in place, over its container. */
export const QuickLook: FC<QuickLookProps> = props => {
  const { item, testID, onStep, onOpen, onClose } = props;
  const [isClosed, setIsClosed] = useState(false);
  // At once, where the state is only known at the next render: a second Escape can come before it.
  const hasClosed = useRef(false);
  const isPreview = useInPreview();
  const id = useId();
  const [room, corner] = [`quick-look${id}-room`, `quick-look${id}-corner`];
  const close = () => {
    if (hasClosed.current) return;
    hasClosed.current = true;
    setIsClosed(true);
    onClose();
  };
  useCommandHandler(CloseQuickLook, close, { isEnabled: !isClosed });

  if (isClosed) {
    return undefined;
  }
  const panel = (
    <Panel
      overlay={isPreview ? undefined : { anchor: corner, side: "start", within: room, fit: true, restore: false }}
      isFloatingPanel
      role="group"
      aria-label={t`Quick Look`}
      testID={testID}
      onDismiss={isPreview ? undefined : close}
    >
      {/* Opaque: a panel shown from a control on the material is not on it (material-context.ts). */}
      <OnMaterial.Provider value={false}>
        {/* Another item is another part: what was asked for the one before, a picture or a press,
            has nowhere to arrive. */}
        <QuickLookContent key={item.id} item={item} testID={testID} onStep={onStep} onOpen={onOpen} onClose={close} />
      </OnMaterial.Provider>
    </Panel>
  );
  if (isPreview) {
    return (
      <Place role="none">
        <Above role="none" />
        {panel}
      </Place>
    );
  }
  return (
    <>
      <Room role="none" testID={room} />
      <Corner role="none" overlay={{ modal: false }} testID={corner} />
      {panel}
    </>
  );
};

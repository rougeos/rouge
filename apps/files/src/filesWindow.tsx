import { createContext, useLayoutEffect, useRef, useState, type FC, type ReactNode, type RefObject } from "react";
import type { Text } from "@rouge-kit/intl";
import { useViewSize, Window, type CloseReason, type HostNode, type WindowSize } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

// Only the browser inside the Window knows what its toolbar currently shows.
// Give it a stable setter so changing the title keeps the same content tree.
export const FilesWindowTitle = createContext<((title: Text) => void) | undefined>(undefined);

// A question for the window is drawn by the browser, inside the window's commands: an open dialog
// holds them only from there (T3058).
export const FilesWindowDialog = createContext<ReactNode>(undefined);

//
// Props.
//

interface FilesWindowProps {
  readonly id: string;
  readonly isRestorable: boolean;
  readonly initialSize: WindowSize | undefined;
  readonly shownSize: RefObject<WindowSize | undefined>;
  readonly dialog?: ReactNode;
  readonly children: ReactNode;
  readonly onResizeEnd: (size: WindowSize) => void;
  readonly onShown: () => void;
  readonly onClose: (reason: CloseReason) => void;
}

//
// Style.
//

const Bounds = tiwi.view`
  w-full
  h-full
`;

//
// Component.
//

export const FilesWindow: FC<FilesWindowProps> = props => {
  const { id, isRestorable, initialSize, shownSize, dialog, children, onShown, onResizeEnd, onClose } = props;
  const [title, setTitle] = useState<Text>();
  // The desktop can restore or fit a window without a user resize. Use
  // that size for a new neighbor only, never as this window's preference.
  const bounds = useRef<HostNode>(null);
  const size = useViewSize(bounds, { when: "settled" });
  useLayoutEffect(() => {
    if (size) shownSize.current = size;
  }, [size, shownSize]);

  return (
    <Window id={id} title={title} isRestorable={isRestorable} initialSize={initialSize} onShown={onShown} onResizeEnd={onResizeEnd} onClose={onClose}>
      {/* Nothing is drawn before there is content: a window with no element in it is not shown yet. */}
      {children && (
        <Bounds ref={bounds} role="none">
          <FilesWindowTitle.Provider value={setTitle}>
            <FilesWindowDialog.Provider value={dialog}>{children}</FilesWindowDialog.Provider>
          </FilesWindowTitle.Provider>
        </Bounds>
      )}
    </Window>
  );
};

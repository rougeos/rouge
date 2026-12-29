import { createContext, useState, type FC, type ReactNode } from "react";
import type { Text } from "@rouge-kit/intl";
import { Window, type WindowSize } from "@rouge-kit/react";

//
// Constants.
//

// Only the browser inside the Window knows what its toolbar currently shows.
// Give it a stable setter so changing the title keeps the same content tree.
export const FilesWindowTitle = createContext<((title: Text) => void) | undefined>(undefined);

//
// Props.
//

interface FilesWindowProps {
  readonly id: string;
  readonly initialSize: WindowSize | undefined;
  readonly children: ReactNode;
  readonly onResizeEnd: (size: WindowSize) => void;
  readonly onClose: () => void;
}

//
// Component.
//

export const FilesWindow: FC<FilesWindowProps> = props => {
  const { id, initialSize, children, onResizeEnd, onClose } = props;
  const [title, setTitle] = useState<Text>();

  return (
    <Window id={id} title={title} initialSize={initialSize} onResizeEnd={onResizeEnd} onClose={onClose}>
      <FilesWindowTitle.Provider value={setTitle}>{children}</FilesWindowTitle.Provider>
    </Window>
  );
};

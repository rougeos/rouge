// Open With over a system app's own files (T2994): the desktop's dialog (openWithDialog.tsx) in the
// window that renders this, which it holds while it is there. No other program is asked or told.
import type { FC } from "react";
import { OpenWithDialog } from "./openWithDialog.tsx";
import type { OpenWithFilesProps } from "./outcome.ts";
import { useOpenWithFiles } from "./useOpenWithFiles.ts";

//
// Component.
//

export const OpenWithFiles: FC<OpenWithFilesProps> = props => {
  const { paths, onChosen, onDone } = props;
  const { asked, open, cancel } = useOpenWithFiles(paths, onChosen, onDone);

  return asked ? <OpenWithDialog asked={asked} isInWindow onOpen={open} onCancel={cancel} /> : null;
};

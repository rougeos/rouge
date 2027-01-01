import { useEffect, useRef, useState } from "react";
import { controller, onLaunch } from "@rouge-kit/react";

export interface DocumentWindow {
  readonly id: string;
  readonly path: string | Uint8Array;
}

export interface DocumentWindowsController {
  readonly documents: readonly DocumentWindow[];
  /** The app was started with nothing to show. */
  readonly isEmptyShown: boolean;
  readonly onCloseDocument: (id: string) => void;
}

export const useDocumentWindows = controller(function useDocumentWindows(): DocumentWindowsController {
  const [documents, setDocuments] = useState<readonly DocumentWindow[]>([]);
  const [isActivated, setActivated] = useState(false);
  const serial = useRef(0);

  // Every open gets a window of its own (D542), the same file again included.
  useEffect(() => onLaunch(launch => {
    if (launch.kind === "activate") {
      setActivated(true);
      return undefined;
    }
    if (launch.kind !== "open") {
      return false;
    }
    const opened = launch.paths.map(path => ({ id: `document-${++serial.current}`, path }));
    setDocuments(previous => [...previous, ...opened]);
    setActivated(false);
    return opened.at(-1)?.id;
  }), []);

  return {
    documents,
    isEmptyShown: isActivated && documents.length === 0,
    onCloseDocument: id => setDocuments(previous => previous.filter(document => document.id !== id)),
  };
});

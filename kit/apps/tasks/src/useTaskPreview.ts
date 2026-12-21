// A task's preview, for the details' button (previewButton.tsx): the target its file names, what
// that target is doing on this machine (a canvas being built, open, closed; a page's address here
// or not), and opening it through the previewer the app's root gives (preview.ts; the canvas gives
// none). The state is read again every second while the button is shown: the preview's script
// writes it as it builds and opens. A controller (kit/docs/app-structure.md).
import { useEffect, useMemo, useState } from "react";
import { controller } from "@rouge-kit/react";
import { parsePreview, type Previewer, type PreviewStatus, type PreviewTarget } from "./preview.ts";

export interface TaskPreviewController {
  /** None when the field is absent or not one the app knows. */
  readonly target: PreviewTarget | undefined;
  readonly status: PreviewStatus;
  /** There is a previewer and a target it can open. */
  readonly canOpen: boolean;
  /** From the press until the action has started (the script, or `open`). */
  readonly isOpening: boolean;
  /** Why the last press failed, as the action said it. */
  readonly error: string | undefined;
  readonly open: () => void;
}

const CLOSED: PreviewStatus = { state: "closed" };

export const useTaskPreview = controller(function useTaskPreview(tid: string, preview: string | null, previewer: Previewer | undefined): TaskPreviewController {
  const target = useMemo(() => parsePreview(preview), [preview]);
  const read = () => (previewer && target ? previewer.status(tid, target) : CLOSED);
  const [status, setStatus] = useState<PreviewStatus>(read);
  const [isOpening, setOpening] = useState(false);
  const [error, setError] = useState<string | undefined>(undefined);
  useEffect(() => {
    setStatus(read());
    if (!previewer || !target) {
      return;
    }
    const t = setInterval(() => {
      const next = previewer.status(tid, target);
      setStatus((s) => (JSON.stringify(s) === JSON.stringify(next) ? s : next));
    }, 1000);
    return () => clearInterval(t);
  }, [tid, target, previewer]);

  const canOpen = !!previewer && !!target && status.state !== "missing";
  const open = () => {
    if (!previewer || !target || !canOpen || isOpening) {
      return;
    }
    setError(undefined);
    setOpening(true);
    previewer.open(tid, target).then(
      () => setOpening(false),
      (e: unknown) => {
        setOpening(false);
        setError(e instanceof Error ? e.message : String(e));
      },
    );
  };
  return { target, status, canOpen, isOpening, error, open };
});

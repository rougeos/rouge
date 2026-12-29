// The size of a surface's element, and that its picture is drawn for it, for whoever says so to the compositor.
import { useEffect, useRef, type RefObject } from "react";
import { controller, useViewSize, type HostNode, type ViewSize } from "@rouge-kit/react";

//
// Types.
//

export interface DrawnSizeController {
  /** For the element that fills the surface. */
  readonly box: RefObject<HostNode | null>;
  /** Undefined: not known yet, and nothing is drawn. */
  readonly size: ViewSize | undefined;
}

//
// Controller.
//

/** `surface`: its name. `onDrawn` is told with true once it is drawn, and with false as it goes. */
export const useDrawnSize = controller(function useDrawnSize(surface: string, onDrawn: (surface: string, isDrawn: boolean) => void): DrawnSizeController {
  const box = useRef<HostNode>(null);
  const size = useViewSize(box);
  const isSized = size !== undefined;

  useEffect(() => {
    if (!isSized) {
      return undefined;
    }
    onDrawn(surface, true);
    return () => onDrawn(surface, false);
  }, [surface, isSized, onDrawn]);

  return { box, size };
});

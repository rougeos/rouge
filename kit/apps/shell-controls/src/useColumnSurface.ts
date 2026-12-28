// Whether the column's surface is there: its controller (kit/docs/app-structure.md).
//
// A surface that is kept, also one nobody sees, keeps a thread of the graphics driver waking for as
// long as it lasts (T2289). So the column has one only while it is asked for or in, and for a moment
// after: what is in it leaves with its animation while the edge goes back (0.3 s, kit/docs/motion.md),
// and a surface that goes at the word of it would cut that short. Asked for again in that moment, it
// is the same surface. The compositor waits for the surface's first picture before it moves the edge,
// so one that is made at the press is not seen without it.
import { useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";

//
// Constants.
//

/** How long the surface stays after the column is shut: past the edge's way back and what leaves in it. */
const LEAVING_MS = 1000;

//
// Controller.
//

export const useColumnSurface = controller(function useColumnSurface(isOpen: boolean): boolean {
  const [isLeaving, setIsLeaving] = useState(false);

  useEffect(() => {
    if (isOpen) {
      setIsLeaving(true);
      return undefined;
    }
    const timer = setTimeout(() => setIsLeaving(false), LEAVING_MS);
    return () => clearTimeout(timer);
  }, [isOpen]);

  return isOpen || isLeaving;
});

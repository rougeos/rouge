// Whether a component has been on the screen for a frame. What is there from its start comes with it,
// as a whole or at once, and only what is added later has an entrance of its own: the column's
// notices (notificationCenter.tsx), and the column itself when the desktop opens with it (desktop.tsx).
import { useEffect, useState } from "react";

//
// Hook.
//

export const useIsSettled = (): boolean => {
  const [isSettled, setIsSettled] = useState(false);
  useEffect(() => setIsSettled(true), []);
  return isSettled;
};

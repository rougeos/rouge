// The width a section's row has for a picture: measured once the row is laid out, and before that
// (the first render, and an off-screen picture) the one the window's own width gives (settings.tsx).
import { createContext, useContext, type RefObject } from "react";
import { useViewSize, type HostNode } from "@rouge-kit/react";

export const RowWidthContext = createContext(548);

export const useRowWidth = (ref: RefObject<HostNode | null>): number => {
  const given = useContext(RowWidthContext);
  return useViewSize(ref)?.width ?? given;
};

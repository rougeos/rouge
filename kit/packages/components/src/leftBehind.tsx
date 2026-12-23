// NEVER LANDS: what a closed menu leaves behind it, by the fault KIT_BREAK names, to see the checks
// of menu_exit.py fail. `backdrop`: a clear modal layer for half a second. `residue`: a tint that
// stays.
import { tiwi } from "@rouge-kit/style";
import { useEffect, useRef, useState, type FC } from "react";

const FAULT = process.env["KIT_BREAK"];

//
// Props.
//

interface LeftBehindProps {
  readonly isOpen: boolean;
}

//
// Style.
//

const Clear = tiwi.view`
  absolute
  top-0
  start-0
  w-full
  h-full
`;

const Tint = tiwi.view`
  absolute
  top-0
  start-0
  w-full
  h-full
  bg-fill-2
`;

//
// Component.
//

export const LeftBehind: FC<LeftBehindProps> = props => {
  const { isOpen } = props;
  const wasOpen = useRef(false);
  const [isLeft, setIsLeft] = useState(false);
  useEffect(() => {
    if (wasOpen.current && !isOpen && (FAULT === "backdrop" || FAULT === "residue")) {
      setIsLeft(true);
      if (FAULT === "backdrop") setTimeout(() => setIsLeft(false), 500);
    }
    wasOpen.current = isOpen;
  }, [isOpen]);
  if (!isLeft) return undefined;
  return FAULT === "backdrop"
    ? <Clear overlay={{ modal: true, outside: false }} role="group" aria-label="Left" />
    : <Tint overlay={{ passive: true }} role="none" />;
};

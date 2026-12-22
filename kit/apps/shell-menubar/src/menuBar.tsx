// The menu bar's surface (T430): a black band along the top edge of the screen, above the windows,
// with its space kept free of them, never taking the keyboard. A piece of the shell, started by
// the compositor from a file in shell.d (kit/docs/shell-surfaces.md); its look is the Desktop
// prototype's black bar (apps/prototypes/desktop/desktop.tsx, T133), which the owner tried in the
// canvas. What it shows is in topBar.tsx.
//
// Its thickness is declared (T390), so that its space is reserved from the surface's first
// commit, before anything is drawn: the session's first windows are placed under it.
//
// The surface is taller than the bar (T555): under the bar's 28 points it has the room for what
// grows out of its middle (barCenter.tsx), which windows are not kept out of. It takes the
// pointer by regions: only the bar takes it (topBar.tsx), and a press or the pointer anywhere
// under the bar reaches the window there, the overlay's pill included. Where nothing is drawn,
// the surface is clear.
//
// And it says what it draws (T573): the bar and the middle's largest box, the same two at every
// moment (overlay.ts, `barDrawnAreas`), so that the compositor never blends the clear rest. They
// are placed from the screen's width, read once laid out and again each time the middle shows
// something (a screen of another width since); until it is read, the whole surface is drawn.
import { useEffect, useRef, useState, type FC } from "react";
import { native, ShellSurface } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { BarCenter } from "./barCenter.tsx";
import { BAR_SURFACE_HEIGHT, barDrawnAreas } from "./overlay.ts";
import { BAR_HEIGHT, TopBar } from "./topBar.tsx";

//
// Constants.
//

/** How often, and how many times, the width is read again until the surface is laid out. */
const MEASURE_RETRY_MS = 50;
const MEASURE_TRIES = 40;

//
// Style.
//

// Across the top of the surface, with no height: what the screen's width is read from.
const Span = tiwi.view`
  absolute
  top-0
  inset-x-0
  h-0
`;

//
// Component.
//

export const MenuBar: FC = () => {
  const [screenWidth, setScreenWidth] = useState<number | undefined>(undefined);
  const span = useRef<any>(null);

  const measure = () => {
    const r = span.current ? native.rect(span.current) : null;
    if (r && r[2] > 0) {
      setScreenWidth(r[2]);
      return true;
    }
    return false;
  };

  useEffect(() => {
    let tries = 0;
    let again: ReturnType<typeof setTimeout> | undefined;
    const read = () => {
      if (!measure() && ++tries < MEASURE_TRIES) {
        again = setTimeout(read, MEASURE_RETRY_MS);
      }
    };
    read();
    return () => clearTimeout(again);
  }, []);

  return (
    <ShellSurface
      name="menu-bar"
      level="aboveWindows"
      edge="top"
      isSpaceReserved
      thickness={BAR_SURFACE_HEIGHT}
      reservedThickness={BAR_HEIGHT}
      keyboard="never"
      pointer="regions"
      drawnAreas={screenWidth === undefined ? undefined : barDrawnAreas(screenWidth)}
    >
      <Span role="none" ref={span} measure />
      <TopBar />
      <BarCenter screenWidth={screenWidth} onOverlayShow={measure} />
    </ShellSurface>
  );
};

// The desktop's painter (T258; docs/painter.md): the shell process that paints the pieces of every
// frame the compositor draws (bars, controls, titles, shadows, corner masks), from the same
// components and design tokens as the window frame our apps draw for themselves (windowFrame.tsx),
// so that a window whose frame is the compositor's has the same bar as one that draws its own.
// It has nothing on screen (kit.hasSurfaces false in package.json): the compositor starts it as
// one of the shell's processes and asks it for each piece by kind, state, size, scale and
// appearance. It paints at whatever size is asked: the compositor's geometry is its own.
import { painter } from "@rouge-kit/react";
import { paint } from "./paint.tsx";

//
// Constants.
//

/** The set's name: the compositor keeps pieces by it, so a new look is a new name. */
const SET = "rouge-1";

painter.serve(SET, paint);

// The desktop's background (T242): one surface under every window, filling the display, started
// by the compositor as one of the shell's processes (desktop/compositor/README.md, `--shell`).
// It draws the desktop prototypes' wallpaper (apps/prototypes/desktop/desktop.tsx), a gradient of
// three colors, over the first of them as a plain color. The wallpaper will be a picture once kit
// has an image element; the plain color is what shows while it loads and when it is missing.
// The hand-over from the start-up picture (spec 35) will attach here: the surface's first frame.
import type { FC } from "react";
import { render, ShellSurface } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Style.
//

const Plain = tiwi.view`
  w-full
  h-full
  bg-[#3d4a5c]
`;

const Wallpaper = tiwi.view`
  w-full
  h-full
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]
`;

//
// Component.
//

const Background: FC = () => (
  <ShellSurface name="background" level="background">
    <Plain role="none">
      <Wallpaper role="none" testID="wallpaper" />
    </Plain>
  </ShellSurface>
);

render(<Background />);

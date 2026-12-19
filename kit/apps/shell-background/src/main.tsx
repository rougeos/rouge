// The desktop's background (T242, T252): one surface under every window, filling the display,
// started by the compositor as one of the shell's processes (desktop/compositor/README.md,
// `--shell`). It draws a wallpaper from a file covering the display (`--wallpaper PATH` on its
// command line, before any `--`, or ROUGE_WALLPAPER), over the first of its gradient's colors as a
// plain color, which shows while the picture loads. With no file given, or one that cannot be
// drawn, it draws the desktop prototypes' wallpaper (apps/prototypes/desktop/desktop.tsx), a
// gradient of three colors. The hand-over from the start-up picture (spec 35) will attach here:
// the surface's first frame.
import { useState, type FC } from "react";
import { Image, render, ShellSurface } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

/** The wallpaper's path: `--wallpaper PATH` among the app's arguments (those before `--`), else
 *  ROUGE_WALLPAPER. */
const WALLPAPER = (() => {
  const args = process.argv.slice(0, process.argv.includes("--") ? process.argv.indexOf("--") : undefined);
  const at = args.indexOf("--wallpaper");
  return (at >= 0 ? args[at + 1] : undefined) || process.env.ROUGE_WALLPAPER || undefined;
})();

//
// Style.
//

const Plain = tiwi.view`
  w-full
  h-full
  bg-[#3d4a5c]
`;

const Picture = tiwi(Image)`
  w-full
  h-full
`;

const Gradient = tiwi.view`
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

const Background: FC = () => {
  const [hasFailed, setHasFailed] = useState(false);
  return (
    <ShellSurface name="background" level="background">
      <Plain role="none">
        {WALLPAPER && !hasFailed ? (
          <Picture source={{ path: WALLPAPER }} fit="cover" isDecorative testID="wallpaper" onError={() => setHasFailed(true)} />
        ) : (
          <Gradient role="none" testID="wallpaper" />
        )}
      </Plain>
    </ShellSurface>
  );
};

render(<Background />);

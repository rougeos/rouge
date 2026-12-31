// The sign's stand-in where the bar is not seen (D87): an orange dot in the screen's top right corner, over
// a full-screen window. The compositor draws the surface of this name only on a screen whose front window is
// full screen (desktop/compositor, "The recording dot"), so that in every frame the person sees the bar's
// sign or the dot, never both and never neither. It takes no press.
import type { FC } from "react";
import { ShellSurface } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { PLAIN_BAR } from "./barShape.ts";
import { useRecording } from "./useRecording.ts";

//
// Style.
//

const Corner = tiwi.view`
  p-1.5
`;

const Dot = tiwi.view`
  w-2
  h-2
  rounded-full
  bg-orange-500
`;

//
// Component.
//

export const RecordingDot: FC = () => {
  const { state } = useRecording();
  if (state !== "recording") {
    return undefined;
  }
  return (
    // (Up by the bar's height: the bar keeps that room also while a full-screen window covers it.)
    <ShellSurface name="recording-dot" level="aboveAll" edge="top" align="end" offset={-PLAIN_BAR.height} keyboard="never" pointer="none">
      <Corner role="none" testID="recording-dot">
        <Dot role="none" />
      </Corner>
    </ShellSurface>
  );
};

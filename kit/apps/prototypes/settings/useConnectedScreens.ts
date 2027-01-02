// Which screens are connected when the window opens: the controller the canvas entries fake to have
// one, two or three.
import { controller } from "@rouge-kit/react";
import { ONE_SCREEN, type ScreenInfo } from "./screens.ts";

export const useConnectedScreens = controller(function useConnectedScreens(): readonly ScreenInfo[] {
  return ONE_SCREEN;
});

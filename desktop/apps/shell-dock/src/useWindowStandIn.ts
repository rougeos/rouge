// What a preview shows where the compositor draws a minimized window's picture: the dock's controller of that
// (kit/docs/app-structure.md). The compositor gives a picture to nobody, so on the desktop there is none here.
import { controller, type DecodedImage } from "@rouge-kit/react";

//
// Types.
//

export interface WindowStandInController {
  readonly standIn: DecodedImage | undefined;
}

//
// Controller.
//

export const useWindowStandIn = controller(function useWindowStandIn(_window: number): WindowStandInController {
  return { standIn: undefined };
});

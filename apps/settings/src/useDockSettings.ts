import { controller } from "@rouge-kit/react";

//
// Types.
//

export interface DockSettingsController {
  /** The size chosen for the Dock, in whole points. */
  readonly size: number;
  readonly smallest: number;
  readonly largest: number;
  /** Whether the Dock stays out of sight until the pointer is at the screen's edge. */
  readonly isHiding: boolean;
  /** Whether the Dock is shown smaller than chosen because it is full. */
  readonly isFull: boolean;
  readonly onSize: (size: number) => void;
  readonly onHiding: (isHiding: boolean) => void;
}

//
// Controller.
//

// A stand-in until the Dock offers its size to other apps (T3183). The running app has no way to
// this page yet; the canvas fakes this controller.
export const useDockSettings = controller(function useDockSettings(): DockSettingsController {
  return { size: 48, smallest: 32, largest: 72, isHiding: false, isFull: false, onSize: () => {}, onHiding: () => {} };
});

// Dark Mode, read and set: the Dark Mode tile's controller (kit/docs/app-structure.md). With
// nothing set it is off, as apps then draw light; a press sets one or the other.
import { useCallback } from "react";
import { controller } from "@rouge-kit/react";
import { appearance, useSystemValue, useSystemWrite } from "@rouge-kit/system";

//
// Types.
//

export interface DarkModeController {
  /** Undefined with no settings to read. */
  readonly isDark: boolean | undefined;
  readonly setDark: (isDark: boolean) => void;
}

//
// Controller.
//

export const useDarkMode = controller(function useDarkMode(): DarkModeController {
  const settings = useSystemValue(appearance.settings);
  const { set } = useSystemWrite(appearance.settings);
  const isDark = settings.kind === "value" ? settings.value.colorScheme === "dark" : undefined;
  const setDark = useCallback((next: boolean) => set({ colorScheme: next ? "dark" : "light" }), [set]);

  return { isDark, setDark };
});

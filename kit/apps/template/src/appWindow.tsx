// The app's window on the screen, at the size the person left it (useWindowSize.ts), with the app
// in it. The canvas draws the app alone (template.canvas.tsx).
import type { FC } from "react";
import { Window } from "@rouge-kit/react";
import { Template } from "./template.tsx";
import { useWindowSize } from "./useWindowSize.ts";

//
// Constants.
//

/** The app ends with its window: there is nothing left to do. */
const onClose = () => {};

//
// Component.
//

export const AppWindow: FC = () => {
  const { size, keep } = useWindowSize();

  return (
    <Window initialSize={size} onClose={onClose} onResizeEnd={keep}>
      <Template isAppWindow testID="template" />
    </Window>
  );
};

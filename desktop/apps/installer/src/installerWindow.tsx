// The installer's window: the stick has this program alone, which the person cannot close.
import { useEffect, type FC } from "react";
import { addKeyListener, Window } from "@rouge-kit/react";
import { Installer } from "./installer.tsx";

//
// Constants.
//

const SIZE = { width: 720, height: 600 };

const onClose = () => {};

// Command-Q is kept and does nothing, as the close does: with this program gone the screen would be empty.
const keepQuitKey = () => addKeyListener(e => e.cmd && e.key.toLowerCase() === "q");

//
// Component.
//

export const InstallerWindow: FC = () => {
  useEffect(keepQuitKey, []);

  return (
    <Window initialSize={SIZE} onClose={onClose}>
      <Installer isAppWindow />
    </Window>
  );
};

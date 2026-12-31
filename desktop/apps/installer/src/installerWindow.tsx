// The installer's window: the stick has this program alone, which the person cannot close.
import type { FC } from "react";
import { Window } from "@rouge-kit/react";
import { Installer } from "./installer.tsx";

//
// Constants.
//

const SIZE = { width: 720, height: 600 };

const onClose = () => {};

//
// Component.
//

export const InstallerWindow: FC = () => (
  <Window initialSize={SIZE} onClose={onClose}>
    <Installer isAppWindow />
  </Window>
);

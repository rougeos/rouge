// What the folder access round shares (folderFlowProvider.tsx).
import { createContext } from "react";
import type { AskedFolder } from "@rouge-kit/system";
import type { FolderAccessController } from "./useFolderAccess.ts";

export interface FolderFlow {
  /** What the new app asks for; undefined: no files. */
  readonly asks: readonly AskedFolder[] | undefined;
  /** Who published the new app, as its first dialog says it. */
  readonly publisher: string;
  /** It has been answered: it is not asked again. */
  readonly isOpened: boolean;
  readonly isRunning: boolean;
  readonly hasNotifications: boolean;
  readonly accessOf: (appId: string) => FolderAccessController;
  /** `allowed`: the folders whose switch was on. */
  readonly onAnswer: (allowed: readonly AskedFolder[], isNotifying: boolean) => void;
  readonly onStart: () => void;
  readonly onQuit: () => void;
  readonly onNotifications: (isOn: boolean) => void;
}

export const FolderFlowContext = createContext<FolderFlow>(undefined as unknown as FolderFlow);

// The desktop of the folder access round (T2891), in the dock prototype's terms (dock/useDockDesktop.ts):
// the apps in the dock and their windows. Photos asks at its first start and then opens its window;
// Settings opens its own. The other icons do nothing.
import { useContext, useState } from "react";
import type { AskedFolder } from "@rouge-kit/system";
import { APPS, type AppId } from "../dock/dock-apps.ts";
import type { DockDesktopState, DockWindow } from "../dock/useDockDesktop.ts";
import { FolderFlowContext } from "./folder-flow-context.ts";

const KEPT: readonly AppId[] = ["files", "browser", "mail", "photos", "settings"];

const WINDOW: DockWindow = { id: "photos-1", app: "photos", title: APPS.photos.name, at: [36, 64], size: [440, 320], isMinimized: false, isZoomed: false };

export function useFolderDesktop() {
  const { isOpened, isRunning, onStart, onQuit, onAnswer } = useContext(FolderFlowContext);
  const [isAsking, setIsAsking] = useState(false);
  const [isSettingsOpen, setIsSettingsOpen] = useState(false);
  const [at, setAt] = useState(WINDOW.at);
  const states: DockDesktopState["desktop"]["states"] = { photos: isRunning ? "running" : "closed", settings: isSettingsOpen ? "running" : "closed" };

  const dock: DockDesktopState = {
    desktop: { kept: KEPT, states, windows: isRunning ? [{ ...WINDOW, at }] : [], front: isRunning ? WINDOW.id : undefined, waiting: {} },
    stateOf: (app) => states[app] ?? "closed",
    pressApp: (app) => {
      if (app === "settings") {
        setIsSettingsOpen(true);
      } else if (app === "photos" && !isRunning) {
        if (isOpened) {
          onStart();
        } else {
          setIsAsking(true);
        }
      }
    },
    onClose: onQuit,
    onQuit: (app) => (app === "settings" ? setIsSettingsOpen(false) : onQuit()),
    onMove: (_, next) => setAt(next),
    onFocusWindow: () => {},
    onMinimize: () => {},
    onRestore: () => {},
    onZoom: () => {},
    onCenter: () => {},
    onNewWindow: () => {},
    onToggleKept: () => {},
  };

  return {
    dock,
    isAsking,
    isSettingsOpen,
    onCloseSettings: () => setIsSettingsOpen(false),
    onAnswer: (allowed: readonly AskedFolder[], isNotifying: boolean) => {
      setIsAsking(false);
      onAnswer(allowed, isNotifying);
    },
    onRefuse: () => setIsAsking(false),
  };
}

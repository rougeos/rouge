// The desktop still handles the keys. Its setup line sends only the resulting levels.
import { useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";
import { overlayStay, type SystemChange } from "@rouge-kit/shell-menubar/overlay";
import { watchDisplays, watchLevel } from "@rouge-kit/shell-menubar/setupLine";

//
// Types.
//

export interface PersonalDisplaysController {
  readonly displays: readonly string[];
  readonly change: SystemChange | undefined;
  readonly isShown: boolean;
}

//
// Controller.
//

export const usePersonalDisplays = controller(function usePersonalDisplays(): PersonalDisplaysController {
  const [displays, setDisplays] = useState<readonly string[]>([]);
  const [change, setChange] = useState<SystemChange>();
  const [isShown, setShown] = useState(false);

  useEffect(() => {
    const screens = watchDisplays(setDisplays);
    if (screens.now) {
      setDisplays(screens.now);
    }
    let timer: ReturnType<typeof setTimeout> | undefined;
    const stop = watchLevel(next => {
      setChange(next);
      setShown(true);
      clearTimeout(timer);
      timer = setTimeout(() => setShown(false), overlayStay(next));
    });
    return () => {
      clearTimeout(timer);
      stop();
      screens.stop();
    };
  }, []);

  return { displays, change, isShown };
});

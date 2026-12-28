// A surface on each display, as the compositor names them: the main one has the time, the person and the
// bar, the others the background alone (desktop/compositor/docs/proposals/several-screens.md, section 7).
import { useCallback, useState, type FC } from "react";
import { LockDisplay } from "./lockDisplay.tsx";
import { LockScreen } from "./lockScreen.tsx";
import { useLock } from "./useLock.ts";

//
// Component.
//

export const LockProgram: FC = () => {
  // The displays whose size is known, so that their picture is drawn.
  const [drawn, setDrawn] = useState<ReadonlySet<string>>(new Set());
  const setIsDrawn = useCallback((display: string, isDrawn: boolean) => setDrawn(was => {
    const is = new Set(was);
    if (isDrawn) {
      is.add(display);
    } else {
      is.delete(display);
    }
    return is;
  }), []);
  const { state, submit, choose } = useLock(({ screens }) => screens.every(s => drawn.has(s)));

  if (state === undefined) {
    return undefined;
  }
  return state.screens.map((display, i) => (
    <LockDisplay key={display} name={display} onDrawn={setIsDrawn}>
      {(w, h) => <LockScreen w={w} h={h} state={state} isMain={i === 0} onSubmit={submit} onChoose={choose} />}
    </LockDisplay>
  ));
};

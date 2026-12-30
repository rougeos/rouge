// A surface on each display, as the compositor names them: the main one has the time, the person and the
// bar, the others the background alone (desktop/compositor/docs/proposals/several-screens.md, section 7). And
// one more for a question for a password, over the open desktop (T2380, T2530).
import { useCallback, useState, type FC } from "react";
import { LockDisplay, lockSurface } from "./lockDisplay.tsx";
import { LockScreen } from "./lockScreen.tsx";
import { QUESTION, QuestionDisplay } from "./questionDisplay.tsx";
import { useLock } from "./useLock.ts";

//
// Component.
//

export const LockProgram: FC = () => {
  // The surfaces whose size is known, so that their picture is drawn.
  const [drawn, setDrawn] = useState<ReadonlySet<string>>(new Set());
  const setIsDrawn = useCallback((surface: string, isDrawn: boolean) => setDrawn(was => {
    const is = new Set(was);
    if (isDrawn) {
      is.add(surface);
    } else {
      is.delete(surface);
    }
    return is;
  }), []);
  const { state, submit, choose } = useLock(({ screens, question }) =>
    screens.every(s => drawn.has(lockSurface(s))) && (question === undefined || drawn.has(QUESTION)));

  if (state === undefined) {
    return undefined;
  }
  const { screens, question } = state;
  return (
    <>
      {screens.map((display, i) => (
        <LockDisplay key={display} display={display} isDesktopOpen={state.stage === "open"} onDrawn={setIsDrawn}>
          {(w, h) => <LockScreen w={w} h={h} state={state} isMain={i === 0} onSubmit={submit} onChoose={choose} />}
        </LockDisplay>
      ))}
      {question ? <QuestionDisplay key={question.screen} question={question} onDrawn={setIsDrawn} onSubmit={submit} /> : undefined}
    </>
  );
};

// The time and the date on the locked screen, as the person writes them. Nothing while nobody sees them:
// then no timer runs, and no picture has a time that would be an old one when the screen comes back.
import { useEffect, useReducer } from "react";
import { controller } from "@rouge-kit/react";
import { onMinute } from "@rouge-kit/system";
import { lockTimeAt, type LockTime } from "./lockTimeAt.ts";

//
// Controller.
//

export const useLockTime = controller(function useLockTime(isShown: boolean): LockTime | undefined {
  const [, drawAgain] = useReducer((n: number) => n + 1, 0);
  useEffect(() => (isShown ? onMinute(drawAgain) : undefined), [isShown]);

  // Read as it is drawn, so that the first picture after a rest has the time of that moment.
  return isShown ? lockTimeAt(new Date()) : undefined;
});

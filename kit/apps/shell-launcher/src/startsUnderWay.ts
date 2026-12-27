// The apps that the person's press is starting and that have not answered yet. The program's own
// start of the last session's apps (apps/shell, startAppsAgain.ts) takes that answer instead of
// starting such an app a second time: until its unit is seen, nothing else says that it is coming.
import type { StartResult } from "@rouge-kit/apps";

const underWay = new Map<string, Promise<StartResult>>();

export function noteStart(appId: string, started: Promise<StartResult>): void {
  underWay.set(appId, started);
  const over = () => {
    if (underWay.get(appId) === started) {
      underWay.delete(appId);
    }
  };
  started.then(over, over);
}

export const startUnderWay = (appId: string): Promise<StartResult> | undefined => underWay.get(appId);

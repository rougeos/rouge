// The controller of `<OpenWithFiles>` (kit/docs/app-structure.md): what openWithFlow.ts reads and does,
// with the installed apps' icons. The paths are those it came with: another `key` asks about others.
import { useEffect, useMemo, useRef, useState } from "react";
import { appsForFiles, appsForKind, openFilesWith, saveDefaultApp, type FilePath } from "@rouge-kit/apps";
import { controller } from "@rouge-kit/react";
import { apps, useSystemValue } from "@rouge-kit/system";
import type { OpenWithFile } from "./openWith.ts";
import { openChosen, readQuestion, type OpenWithCalls, type OpenWithQuestion } from "./openWithFlow.ts";
import type { OpenWithOutcome } from "./outcome.ts";

//
// Types.
//

export interface OpenWithFilesController {
  /** What the dialog shows; undefined while there is none to be seen. */
  readonly asked: OpenWithFile | undefined;
  readonly open: (appId: string, isAlways: boolean) => void;
  readonly cancel: () => void;
}

//
// Constants.
//

const CALLS: OpenWithCalls = { appsForFiles, appsForKind, openFilesWith, saveDefaultApp };

//
// Controller.
//

export const useOpenWithFiles = controller(function useOpenWithFiles(
  paths: readonly FilePath[], onChosen: (appId: string) => void, onDone: (outcome: OpenWithOutcome) => void,
): OpenWithFilesController {
  const [asking] = useState(() => paths);
  const [question, setQuestion] = useState<OpenWithQuestion>();
  const isOver = useRef(false);
  const done = useRef(onDone);
  done.current = onDone;
  const tell = (outcome: OpenWithOutcome) => done.current(outcome);

  useEffect(() => {
    // Taken away before an answer, it says nothing.
    let isHere = true;
    void readQuestion(asking, CALLS).then((read) => {
      if (!isHere) {
        return;
      }
      if (read.kind === "ask") {
        setQuestion(read);
      } else {
        isOver.current = true;
        tell(read);
      }
    });
    return () => {
      isHere = false;
    };
  }, [asking]);

  const installed = useSystemValue(apps.names);
  const icons = installed.kind === "value" ? installed.value.icons : undefined;
  // The dialog waits for the icons' first word, so that it does not come without them.
  const isRead = installed.kind !== "unknown";
  const asked = useMemo<OpenWithFile | undefined>(
    () => question && { ...question.asked, suggested: question.asked.suggested.map((app) => ({ ...app, icon: icons?.get(app.id) })) },
    [question, icons],
  );

  const open = (appId: string, isAlways: boolean) => {
    if (isOver.current || !question) {
      return;
    }
    isOver.current = true;
    void openChosen(asking, question.fileKind, appId, isAlways, CALLS, onChosen, tell);
    setQuestion(undefined);
  };
  const cancel = () => {
    if (isOver.current) {
      return;
    }
    isOver.current = true;
    setQuestion(undefined);
    tell({ kind: "canceled" });
  };

  return { asked: isRead ? asked : undefined, open, cancel };
});

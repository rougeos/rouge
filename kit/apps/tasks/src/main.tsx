// The Tasks app, run for real: the folder named by TASKS_DIR (dev/open passes --dir as it), else
// the tasks/ folder of the main checkout of the repository it runs from, read before the first
// frame and watched from then on.
import { render, log } from "@rouge-kit/react";
import { LiveDb, setDb } from "@rouge-kit/live-query";
import { openSqliteSync } from "@rouge-kit/react/platform";
import { useEffect, useState } from "react";
import { answerWith, createWith, defaultFolder, FolderWatch } from "./folder.ts";
import { localOffset } from "./format.ts";
import { TasksView } from "./Tasks.tsx";

const folder = defaultFolder();
const db = new LiveDb(openSqliteSync(":memory:"));
setDb(db);
const watch = new FolderWatch(db, folder, {
  onApplied: (changes) => log(`[tasks] ${changes.map((c) => `${c.text == null ? "-" : "+"}${c.file}`).join(" ")}`),
}).loadSync();
watch.start();
log(`[tasks] showing ${folder}`);
// The owner's answers to choices are written by tools/task (one writer, one set of rules).
const onAnswer = answerWith(folder);
const onCreate = createWith(folder);

/** The clock the times in the window are read against, moved on every 20 seconds. */
function useClock(): Date {
  const [now, setNow] = useState(() => new Date());
  useEffect(() => {
    const t = setInterval(() => setNow(new Date()), 20_000);
    return () => clearInterval(t);
  }, []);
  return now;
}

function App() {
  const now = useClock();
  return (
    <view className="flex flex-col w-full h-full bg-surface-1">
      <TasksView folder={folder} now={now} offset={localOffset(now)} onAnswer={onAnswer} onCreate={onCreate} />
    </view>
  );
}

render(<App />);

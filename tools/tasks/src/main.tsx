// The Tasks app, run for real: the folder named by TASKS_DIR (dev/open passes --dir as it), else
// the tasks/ folder of the main checkout of the repository it runs from, read before the first
// frame and watched from then on; the same for the reports/ folder beside it (REPORTS_DIR).
import { render, log } from "@rouge-kit/react";
import { LiveDb, setDb } from "@rouge-kit/live-query";
import { openSqliteSync } from "@rouge-kit/react/platform";
import { useEffect, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { dirname } from "node:path";
import { answerWith, createWith, defaultFolder, FolderWatch, replyWith, reportsFolder, ReportsWatch, thenRead } from "./folder.ts";
import { previewerFor } from "./preview.ts";
import { localOffset } from "./format.ts";
import { TasksView } from "./tasksView.tsx";

const folder = defaultFolder();
const db = new LiveDb(openSqliteSync(":memory:"));
setDb(db);
const watch = new FolderWatch(db, folder, {
  onApplied: (changes) => log(`[tasks] ${changes.map((c) => `${c.text == null ? "-" : "+"}${c.file}`).join(" ")}`),
}).loadSync();
watch.start();
log(`[tasks] showing ${folder}`);
// The coordinators' reports, beside the tasks (the Reports section).
const reports = reportsFolder(folder);
new ReportsWatch(db, folder, reports, {
  onApplied: (changes) => log(`[tasks] reports ${changes.map((c) => `${c.text == null ? "-" : "+"}${c.file}`).join(" ")}`),
}).loadSync().start();
// The owner's answers to choices are written by tools/task (one writer, one set of rules).
const onAnswer = thenRead(watch, answerWith(folder));
const onCreate = thenRead(watch, createWith(folder));
// A design round: the owner's messages through tools/task thread owner; the previews of the
// checkout that holds the folder (its build/preview/ and its kit/apps/canvas/dev/preview-mac).
const onReply = thenRead(watch, replyWith(folder));
const onPreview = previewerFor(dirname(folder));

/** The clock the times in the window are read against, moved on every 20 seconds. */
function useClock(): Date {
  const [now, setNow] = useState(() => new Date());
  useEffect(() => {
    const t = setInterval(() => setNow(new Date()), 20_000);
    return () => clearInterval(t);
  }, []);
  return now;
}

//
// Style.
//

const Shell = tiwi.view`
  flex
  flex-col
  w-full
  h-full
  bg-chrome
`;

//
// Component.
//

const App: FC = () => {
  const now = useClock();
  return (
    <Shell>
      <TasksView folder={folder} now={now} offset={localOffset(now)} onAnswer={onAnswer} onCreate={onCreate} onReply={onReply} onPreview={onPreview} />
    </Shell>
  );
};

render(<App />);

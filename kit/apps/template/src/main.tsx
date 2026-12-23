// The app, run for real: its window over a database in memory, empty at each start (an app's
// data folder is not designed yet: kit/docs/making-an-app.md, "What is not there yet").
import { render } from "@rouge-kit/react";
import { LiveDb, setDb } from "@rouge-kit/live-query";
import { openSqliteSync } from "@rouge-kit/react/platform";
import { AppWindow } from "./appWindow.tsx";
import { NOTES_TABLE } from "./useNotes.ts";
import { WINDOWS_TABLE } from "./useWindowSize.ts";

const db = new LiveDb(openSqliteSync(":memory:"));
db.raw.exec(NOTES_TABLE);
db.raw.exec(WINDOWS_TABLE);
setDb(db);

render(<AppWindow />);

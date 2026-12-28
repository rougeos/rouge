import { join } from "node:path";
import { LiveDb, setDb } from "@rouge-kit/live-query";
import { render } from "@rouge-kit/react";
import { appFolders } from "@rouge-kit/system";
import { AppStore } from "./appStore.tsx";
import { createStoreIndex } from "./useStoreIndex.ts";

if (process.platform !== "linux") throw new Error("Use the Software canvas on this platform.");

const { cache } = appFolders();
const db = await LiveDb.open(cache ? join(cache, "catalog.sqlite") : ":memory:");
createStoreIndex(db);
setDb(db);
render(<AppStore isAppWindow testID="software" />);

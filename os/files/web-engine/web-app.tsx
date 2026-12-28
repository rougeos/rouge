// TEST only (task T1662): the whole of the TEST app com.rougeos.TestWeb
// (os/elements/delivery/web-test-app.bst): a window that is one web page, and
// what the page said, written to web.json in the app's own data folder for
// the delivery's tests to read.
import { renameSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { render, Window } from "@rouge-kit/react";
import { appFolders } from "@rouge-kit/system";
import { WebView } from "@rouge-kit/web";

// A page of one colour, so that the screen says whether it was drawn.
const PAGE = "data:text/html,<title>web page drawn</title><body style='margin:0;background:rgb(200,60,40)'>";
const data = appFolders().data!;
const said: Record<string, unknown> = {};

// Written whole and then named, so that the test never reads half of it.
function say(what: Record<string, unknown>) {
  Object.assign(said, what);
  writeFileSync(join(data, "web.tmp"), JSON.stringify(said));
  renameSync(join(data, "web.tmp"), join(data, "web.json"));
}

say({ isStarted: true });
render(
  <Window onClose={() => {}}>
    <WebView
      src={PAGE}
      onStateChange={state => say({ title: state.title, isLoading: state.isLoading })}
      onFirstFrame={ms => say({ firstFrameMs: ms })}
      onLoadError={(...error) => say({ error: String(error) })}
    />
  </Window>,
);

// A stand-in for the apps service, for apps_window.py: at the socket of XDG_RUNTIME_DIR it answers
// List with the file it is given, and tells a job at every change of that file. A file that holds
// "fail" makes List fail. Every call's name is a line in `<file>.calls`.
import { appendFileSync, readFileSync, statSync } from "node:fs";
import { appsService } from "@rouge-kit/system";
import { startFakeService } from "@rouge-kit/system/testing";

const file = process.argv[2];
let turn = 0;
await startFakeService(appsService.list.service, call => {
  appendFileSync(`${file}.calls`, `${call.method}\n`);
  if (call.method === "Watch") {
    let seen = statSync(file).mtimeMs;
    call.progress({ jobs: [], updates: "on" });
    const timer = setInterval(() => {
      const now = statSync(file).mtimeMs;
      if (now === seen) return;
      seen = now;
      turn += 1;
      call.progress({
        jobs: [{ job: `job-${turn}`, kind: "remove", id: "org.example.Changed", source: "flathub", by: "person", step: "done", changed: true, restart: false }],
        updates: "on",
      });
    }, 100);
    void call.left.then(() => clearInterval(timer));
    return;
  }
  const text = readFileSync(file, "utf8");
  if (call.method === "List" && text !== "fail") call.answer(JSON.parse(text));
  else call.fail("Failed");
}, process.env.XDG_RUNTIME_DIR);
console.log("ready");

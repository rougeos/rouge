// T2032. Exercise the approved scenes and a real Files browser on a test disk service.
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { onClosing, render, Window } from "@rouge-kit/react";
import { startFakeDisks } from "@rouge-kit/system/testing";
import { Browse, Busy, Matching } from "../src/files.canvas.tsx";
import { openFilesDb } from "../src/openFilesDb.ts";
import { startFiles } from "../src/startFiles.tsx";

const scene = process.env.FILES_DISK_SCENE;
if (process.platform !== "linux") throw new Error("Expected a Linux test session");
if (scene === "service") {
  const root = process.env.FILES_TRIAL;
  if (!root || root !== process.env.HOME) throw new Error("Expected a generated Home");
  const fake = await startFakeDisks();
  onClosing(() => { void fake.stop(); });
  // A card stays connected after eject, and Files must leave it out all the same.
  const attachment = fake.plugIn({ kind: "card", name: "Field Card", volumes: [{ name: "Studio" }, { name: "Archive" }] });
  const opened = await fake.disks.open(attachment + "-p1");
  if (opened.kind !== "opened") throw new Error("Could not prepare the sample volume");
  await opened.folder.use(async directory => {
    await mkdir(join(directory, "Photos"));
    await writeFile(join(directory, "Photos", "Harbor.jpg"), "sample");
  });
  await opened.folder.close();
  await startFiles(join(root, "files"), await openFilesDb(), undefined, undefined, undefined, undefined, undefined, fake.disks);
} else {
  if (scene !== "browse" && scene !== "matching" && scene !== "busy") throw new Error("Expected a generated disk scene");
  const entry = { browse: Browse, matching: Matching, busy: Busy }[scene];
  render(<Window onClose={() => {}}>{entry.render()}</Window>);
}

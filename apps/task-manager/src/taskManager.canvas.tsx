import { useState } from "react";
import { entry } from "@rouge-kit/canvas";
import { approvedIconFakes, approvedIconFile, type ApprovedApp } from "@rouge-kit/components/canvas-icons";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { useTaskManager, type TaskManagerData } from "./useTaskManager.ts";
import { TaskManager } from "./taskManager.tsx";

//
// Constants.
//

// All readings represent the same interval. Times and identifiers are invented.
const launch = (id: string, hour: number, minute: number, cpu: number, mb: number) => ({
  id, starts: [id], startedAt: new Date(2026, 0, 15, hour, minute).getTime(), cpu, memoryBytes: mb * 1_000_000,
});

const group = (id: string, name: string, icon: ApprovedApp | undefined, ...launches: ReturnType<typeof launch>[]) => ({
  app: { id, name, icon: icon && approvedIconFile(icon) },
  launches: launches.map(copy => ({ ...copy, name })),
});

const APPS = [
  group("splice-room", "Splice Room", "Videos", launch("s1", 8, 12, 0.93, 720), launch("s2", 9, 7, 0.32, 280)),
  group("browser", "Horizon", "Browser",
    launch("h1", 7, 32, 0.212, 1410), launch("h2", 8, 50, 0.11, 530), launch("h3", 9, 8, 0.06, 200)),
  group("layers", "Lightbox", undefined, launch("l1", 7, 51, 0.147, 984)),
  group("sound", "Waveform", "Music", launch("w1", 7, 33, 0.062, 320)),
  group("camera", "Viewfinder", undefined, launch("v1", 8, 18, 0.021, 176)),
  group("atlas", "Atlas", undefined, launch("a1", 8, 44, 0.009, 248)),
  group("post", "Postbox", "Mail", launch("p1", 8, 40, 0.006, 416)),
  group("chat", "Relay", "Messages", launch("r1", 7, 36, 0.005, 168)),
  group("photos", "Gallery", "Photos", launch("g1", 9, 21, 0.003, 520)),
  group("sketch", "Sketchbook", undefined, launch("k1", 9, 0, 0.002, 96)),
  group("calendar", "Almanac", "Calendar", launch("m1", 8, 49, 0, 84)),
  group("journal", "Journal", "Notes", launch("j1", 7, 54, 0, 56)),
];

export const RUNNING: readonly Fake[] = [
  ...approvedIconFakes(),
  fake(useTaskManager, function useSample(): TaskManagerData {
    const [groups, setGroups] = useState(APPS);
    const rows = groups.map(({ app, launches }) => ({
      app, launches,
      cpu: launches.reduce((sum, copy) => sum + copy.cpu, 0),
      memoryBytes: launches.reduce((sum, copy) => sum + copy.memoryBytes, 0),
    }));
    return {
      activity: { kind: "value", value: rows },
      isSample: true,
      onQuit: ({ app, launches: selected }) => setGroups(current => {
        const group = current.find(row => row.app.id === app.id);
        if (!group || !selected.every(copy => group.launches.some(live => live.id === copy.id))) {
          return current;
        }
        const remaining = group.launches.filter(live => !selected.some(copy => copy.id === live.id));
        return remaining.length
          ? current.map(row => row === group ? { app: row.app, launches: remaining } : row)
          : current.filter(row => row !== group);
      }),
    };
  }),
];

//
// Entries.
//

export const Running = entry("Running apps", () => (
  <Fakes fakes={RUNNING}>
    <TaskManager testID="taskManager" />
  </Fakes>
), { group: "Apps/Task Manager", size: [688, 508], padding: 24, background: "sunken" });

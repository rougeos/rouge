// Throwaway (T3075): the real Task Manager over apps that come, go and change, on a timer.
import { useEffect, useState } from "react";
import { approvedIconFakes, approvedIconFile, type ApprovedApp } from "@rouge-kit/components/canvas-icons";
import { fake, Fakes, render, type Fake } from "@rouge-kit/react";
import { useTaskManager, type TaskManagerData } from "./useTaskManager.ts";
import { TaskManager } from "./taskManager.tsx";

const row = (id: string, name: string, icon: ApprovedApp, cpu: number | undefined, mb: number, start = id) => ({
  app: { id, name, icon: approvedIconFile(icon) }, cpu, memoryBytes: mb * 1e6,
  launches: [{ id: start, starts: [start], name, startedAt: 0, cpu, memoryBytes: mb * 1e6 }],
});

const states = (n: number) => {
  const tm = row("tm", "Monitor", "Browser", 0.02 + (n % 3) / 1000, 100);
  const files = row("files", "Files", "Videos", n % 2 ? 0.001 : 0.002, 46);
  const notes = (cpu: number | undefined) => row("notes", "Notes", "Notes", cpu, 55, `notes-${Math.floor(n / 4)}`);
  return [[tm, notes(0.005), files], [tm, files], [tm, files, notes(undefined)], [tm, notes(0.005), files]][n % 4]!;
};

const RUNNING: readonly Fake[] = [
  ...approvedIconFakes(),
  fake(useTaskManager, function useSample(): TaskManagerData {
    const [n, setN] = useState(0);
    useEffect(() => {
      const timer = setInterval(() => setN((value) => value + 1), 900);
      return () => clearInterval(timer);
    }, []);
    return { activity: { kind: "value", value: states(n) }, isSample: false, onQuit: () => {} };
  }),
];

render(<Fakes fakes={RUNNING}><TaskManager isAppWindow testID="taskManager" /></Fakes>);

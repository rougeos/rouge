// The disposable installer pauses between changes. Keep old hits so rollback
// to identical content also has to reject the original Mail hit.
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";
import { useEffect, useState } from "react";
import { controller, onClosing } from "@rouge-kit/react";
import { receive } from "./lines.mjs";
import { TrialIndex } from "./search.mjs";

interface Snapshot {
  readonly rows: string[];
  readonly isChecked: boolean;
  readonly result?: string;
  readonly advance: () => void;
}

export const useDeployment = controller(function useDeployment() {
  const [snapshot, setSnapshot] = useState<Snapshot>();
  const [isFinished, setFinished] = useState(false);
  useEffect(() => {
    const tools = process.env.TRIAL_TOOLS;
    const bundle = fileURLToPath(new URL("./child.mjs", import.meta.url));
    const installer = spawn("bash", [process.env.TRIAL_INSTALLER!, "--observe", ...(tools ? [tools] : []), "--bundle", bundle],
      { stdio: ["pipe", "pipe", "inherit"] });
    const index = new TrialIndex();
    const hits: unknown[] = [];
    const close = () => { installer.kill(); };
    const dispose = onClosing(close);
    receive(installer.stdout, ({ commit, rows, reply }) => {
      index.replace(commit, rows);
      if (hits.some(hit => index.resolve(hit) !== undefined)) {
        console.error("Stale search hit for a replaced deployment");
        close();
        return;
      }
      const [calendar] = index.search("Cal");
      const [mail] = index.search("Ma");
      hits.push(...index.search(""));
      setSnapshot({
        rows,
        isChecked: reply?.isChecked ?? false,
        result: index.resolve(calendar ?? mail),
        advance: () => installer.stdin.write("next\n"),
      });
    }, close);
    installer.once("close", code => setFinished(code === 0));
    return () => {
      dispose();
      close();
    };
  }, []);
  return { snapshot, isFinished };
});

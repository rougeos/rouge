// An app that says what a program it starts is given (packages/cli/test/launcher_pools.py, T522): one
// line in POOLS_OUT once its window is there, with the limit on the C library's memory pools as the
// program sees it, and as the app does.
import { execFileSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import { useEffect, type FC } from "react";
import { render, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Text } from "../../src/index.ts";

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  p-4
  bg-surface-1
`;

//
// Component.
//

const App: FC = () => {
  useEffect(() => {
    const program = execFileSync("/bin/sh", ["-c", "printf %s \"${MALLOC_ARENA_MAX-none}\""], { encoding: "utf8" });
    writeFileSync(process.env.POOLS_OUT ?? "", JSON.stringify({ program, app: process.env.MALLOC_ARENA_MAX ?? "none" }));
  }, []);
  return (
    <Window onClose={() => process.exit(0)}>
      <Page><Text>Started</Text></Page>
    </Window>
  );
};

render(<App />);

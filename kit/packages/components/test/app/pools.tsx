// An app that says what a program it starts is given (packages/cli/test/launcher_pools.py, T522): one
// line in POOLS_OUT once its window is there, with the limit on the C library's memory pools as the
// program sees it, and as the app does. For the kernel's time slices (T1578) it also says which
// thread runs its code, and leaves a program running until the check ends the app. A press of its
// button leaves a file beside POOLS_OUT.
import { execFileSync, spawn } from "node:child_process";
import { readlinkSync, writeFileSync } from "node:fs";
import { useEffect, type FC } from "react";
import { render, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Text } from "../../src/index.ts";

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
    const sleeper = spawn("/bin/sleep", ["60"], { stdio: "ignore" }).pid;
    const thread = Number(readlinkSync("/proc/thread-self").split("/").at(-1));
    writeFileSync(process.env.POOLS_OUT ?? "", JSON.stringify({ program, app: process.env.MALLOC_ARENA_MAX ?? "none", thread, sleeper }));
  }, []);
  return (
    <Window onClose={() => process.exit(0)}>
      <Page>
        <Text>Started</Text>
        <Button testID="press" onPress={() => writeFileSync(`${process.env.POOLS_OUT}.pressed`, "")}>Press</Button>
      </Page>
    </Window>
  );
};

render(<App />);

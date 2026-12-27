// An ordinary window that starts other apps at a press (launch_token.py). Its button sh-press starts
// the program SHELL_TEST_START gives as JSON (`file`, `args`, `cwd`, `env`) with nothing passed on,
// as a child of this app. The others start it detached (`setsid -f`, nobody's child), so that only a
// launch token brings it forward: sw-open with what `launchEnvironment` gives. sw-app starts the app
// whose id the file SHELL_TEST_APP holds (`startApp`), sw-file opens the file SHELL_TEST_FILE names
// (`openFile`). sw-later takes the press (`takePress`) and starts that app once the file
// SHELL_TEST_GO is there. Return in the field and the item of the menu on a secondary press on sw-area are as
// sw-app. sw-more opens
// a second window, whose button sw-closes starts that app and closes the window in the same turn;
// sw-leaves starts that app and, once it has its answer, ends this one (`quit`).
// With SHELL_TEST_LEAVE it asks and quits by itself (quit_start.py).
// What became of an app's start is a line on standard error ("shell-started: JSON").
import { spawn } from "node:child_process";
import { existsSync, readFileSync, rmSync } from "node:fs";
import { useEffect, useState, type FC } from "react";
import { openFile, openSettings, startApp, takePress } from "@rouge-kit/apps";
import { ContextMenu } from "@rouge-kit/components";
import { launchEnvironment, quit, render, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  p-4
  gap-4
  bg-white
`;

const Field = tiwi.input`
  h-[28px]
  border
`;

const Button = tiwi.view`
  h-[32px]
  w-[200px]
  bg-[#c0c0c0]
`;

const Area = tiwi.view`
  h-[32px]
  w-[200px]
  bg-[#e0e0e0]
`;

//
// Component.
//

const program = () => JSON.parse(process.env.SHELL_TEST_START ?? "{}");

const startChild = () => {
  const { file, args, cwd, env } = program();
  spawn(file, args, { cwd, env, stdio: "ignore" });
};

const startDetached = async () => {
  const given = await launchEnvironment();
  const { file, args, cwd, env } = program();
  spawn("setsid", ["-f", file, ...args], { cwd, env: { ...env, ...given }, stdio: "ignore" });
};

const said = (result: unknown) => console.error(`shell-started: ${JSON.stringify(result)}`);

const startNamed = async () => said(await startApp(readFileSync(process.env.SHELL_TEST_APP ?? "", "utf8")));

const open = async () => said(await openFile(readFileSync(process.env.SHELL_TEST_FILE ?? "", "utf8")));

const startLater = async () => {
  const press = takePress();
  const go = process.env.SHELL_TEST_GO ?? "";
  console.error("shell-took");
  while (!existsSync(go)) await new Promise(done => setTimeout(done, 20));
  rmSync(go);
  said(await startApp(readFileSync(process.env.SHELL_TEST_APP ?? "", "utf8"), { press }));
};

const openPage = async () => said(await openSettings({ page: "apps.defaults", kind: "application/pdf" }));

const LEAVES: Record<string, (() => Promise<void>) | undefined> = { app: startNamed, file: open, settings: openPage };

// SHELL_TEST_LEAVE: asks for another app as the window is first rendered, and quits in the same
// turn (quit_start.py); with SHELL_TEST_STAYS it goes on.
const leave = () => {
  const ask = LEAVES[process.env.SHELL_TEST_LEAVE ?? ""];
  if (!ask) return;
  void ask();
  console.error("shell-left");
  if (!process.env.SHELL_TEST_STAYS) quit();
};

const Starter: FC = () => {
  const [hasMore, setHasMore] = useState(false);
  const startAndClose = () => {
    void startNamed();
    setHasMore(false);
  };

  useEffect(leave, []);

  const startAndLeave = async () => {
    await startNamed();
    quit();
  };

  return (
    <>
      <Window id="starter" initialSize={{ width: 600, height: 500 }} onClose={quit}>
        <Page>
          <Field testID="sh-field" onSubmit={startNamed} />
          <Button testID="sh-press" role="button" aria-label="command" onPress={startChild} />
          <Button testID="sw-open" role="button" aria-label="open" onPress={startDetached} />
          <Button testID="sw-app" role="button" aria-label="app" onPress={startNamed} />
          <Button testID="sw-file" role="button" aria-label="file" onPress={open} />
          <ContextMenu label="Starts" entries={[{ value: "app", label: "Start the app" }]} onAction={startNamed} testID="sw-area">
            <Area />
          </ContextMenu>
          <Button testID="sw-later" role="button" aria-label="later" onPress={startLater} />
          <Button testID="sw-more" role="button" aria-label="more" onPress={() => setHasMore(true)} />
          <Button testID="sw-leaves" role="button" aria-label="start and leave" onPress={startAndLeave} />
        </Page>
      </Window>
      {hasMore && (
        <Window id="more" initialSize={{ width: 300, height: 120 }} onClose={() => setHasMore(false)}>
          <Page>
            <Button testID="sw-closes" role="button" aria-label="start and close" onPress={startAndClose} />
          </Page>
        </Window>
      )}
    </>
  );
};

render(<Starter />);

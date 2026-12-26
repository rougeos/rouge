// An app that fails around its first frame, where KIT_TEST_FAILS says (packages/cli/test/
// start_failures.py, T306):
// - `render`: its first render throws;
// - `effect`: an effect of its first render throws;
// - `start`: what it awaits before it renders is rejected, and nothing of its own catches it;
// - `exit`: it gives up before it renders, with a status of its own;
// - `wait`: it renders nothing yet, and then a timer throws;
// - `update`: a later render throws, once its first frame is on screen.
import { useEffect, useState, type FC } from "react";
import { render, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Text } from "../../src/index.ts";

//
// Constants.
//

const FAILS = process.env.KIT_TEST_FAILS;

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
  const [isUpdated, setIsUpdated] = useState(false);
  useEffect(() => {
    if (FAILS === "effect") {
      throw new Error("thrown in the first effect");
    }
    if (FAILS === "wait") {
      setTimeout(() => { throw new Error("thrown while it had nothing to show"); }, 300);
    }
    if (FAILS === "update") {
      setTimeout(() => setIsUpdated(true), 1000);
    }
  }, []);
  if (FAILS === "render") {
    throw new Error("thrown in the first render");
  }
  if (isUpdated) {
    throw new Error("thrown in a later render");
  }
  if (FAILS === "wait") {
    return null;
  }
  return (
    <Window onClose={() => process.exit(0)}>
      <Page><Text>Started</Text></Page>
    </Window>
  );
};

const start = async () => {
  if (FAILS === "start") {
    await Promise.reject(new Error("rejected before the first render"));
  }
  if (FAILS === "exit") {
    process.exit(3);
  }
  render(<App />);
};

void start();

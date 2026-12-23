// The desktop's one program with faults on demand (test/program.py): the menu bar as it ships in
// its part, and a second part beside it that draws nothing. The file FAULTS_STATE, read again
// every 50 ms, says what fails:
//   {"bar": true}      something in the menu bar's part throws as it draws, for as long
//   {"second": true}   the same in the second part
//   {"timer": N}       a new N: an error is thrown from a timer
//   {"exit": N}        a new N: the program's thread ends, with `process.exit`
// What the file says as the program starts is not new: started again, it does not end again.
import { readFileSync } from "node:fs";
import { useSyncExternalStore, type FC } from "react";
import { Part, render } from "@rouge-kit/react";
import { MenuBar } from "@rouge-kit/shell-menubar";

//
// Constants.
//

const STATE = process.env.FAULTS_STATE ?? "";

//
// Props.
//

interface FaultProps {
  /** What the state file calls the part it is in. */
  readonly of: "bar" | "second";
}

//
// The state file.
//

const listeners = new Set<() => void>();
let state: Readonly<Record<string, unknown>> = {};

function read(): Readonly<Record<string, unknown>> {
  try {
    return JSON.parse(readFileSync(STATE, "utf8"));
  } catch {
    return state; // not written yet, or half written
  }
}

state = read();

setInterval(() => {
  const next = read();
  if (JSON.stringify(next) === JSON.stringify(state)) return;
  const isNewTimer = next.timer !== state.timer;
  const isNewExit = next.exit !== state.exit;
  state = next;
  listeners.forEach(listener => listener());
  if (isNewExit) process.exit(0);
  if (isNewTimer) setTimeout(() => { throw new Error("a timer's error, on purpose"); }, 0);
}, 50);

function watch(listener: () => void) {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

//
// Component.
//

const Fault: FC<FaultProps> = props => {
  const { of } = props;

  if (useSyncExternalStore(watch, () => state[of] === true)) throw new Error(`the ${of}'s error, on purpose`);
  return null;
};

render(
  <>
    <Part name="menu-bar"><Fault of="bar" /><MenuBar /></Part>
    <Part name="second"><Fault of="second" /></Part>
  </>,
);

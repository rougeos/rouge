import { render } from "@rouge-kit/react";
import { connectTerminal, listEnvironments, newSession } from "./sessions.ts";
import { Terminal } from "./terminal.tsx";
import { openWindowState } from "./windowState.ts";

render(<Terminal service={{ list: listEnvironments, create: newSession, connect: connectTerminal }} saved={await openWindowState()} />);

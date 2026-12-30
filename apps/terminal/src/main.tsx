import { render } from "@rouge-kit/react";
import { connectTerminal, newSession } from "./sessions.ts";
import { Terminal } from "./terminal.tsx";

render(<Terminal service={{ create: newSession, connect: connectTerminal }} />);

import { render } from "@rouge-kit/react";
import { developmentEnvironments, developmentEnvironmentsService } from "@rouge-kit/system/environments";
import { connectTerminal, listEnvironments, newSession } from "./sessions.ts";
import { Terminal } from "./terminal.tsx";
import { openWindowState } from "./windowState.ts";

const { waitForSetup } = developmentEnvironmentsService;
const service = { list: listEnvironments, create: newSession, connect: connectTerminal, waitForSetup, setups: developmentEnvironments };

render(<Terminal service={service} saved={await openWindowState()} />);

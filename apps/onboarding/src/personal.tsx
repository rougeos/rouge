import { join } from "node:path";
import { render } from "@rouge-kit/react";
import { accounts, accountsService } from "@rouge-kit/system";
import { PersonalSetup } from "./personalSetup.tsx";

// The compositor supplies the display list and stops this program after the last fade.
render(<PersonalSetup accounts={accounts} service={accountsService} directory={join(import.meta.dirname, "../wallpapers")} />);

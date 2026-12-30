// The "Tabs" canvas entry as an app, for test/tabs_drive.py (T2814: the design's driven run).
import { render } from "@rouge-kit/react";
import { Column } from "../../src/index.ts";
import { TabsEntry } from "../../src/Tabs.canvas.tsx";

render(<Column className="p-0">{TabsEntry.render()}</Column>);

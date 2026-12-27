// The minimize animation's design round (T1941), in the canvas only. The first entry is live. The held
// ones are one way at a share of its path, for pictures.
import { entry } from "@rouge-kit/canvas";
import { Preview } from "@rouge-kit/components";
import { SCREEN_H, SCREEN_W } from "../dock/dock-geometry.ts";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";
import { MinimizeTry } from "./minimizeTry.tsx";

//
// Constants.
//

const SCREEN = { group: "Prototypes/Dock", size: [SCREEN_W + 48, SCREEN_H + 112] as [number, number], padding: 24, db: `${FILES}\n${MESSAGES}`, now: NOW };

//
// Entries.
//

export const DockMinimizing = entry("Dock: minimizing (try)", () => <MinimizeTry />, SCREEN);

export const DockMinimizingHeld = entry("Dock: minimizing, held: pulled in, halfway", () => <Preview><MinimizeTry initialWay="pulled" heldAt={0.5} /></Preview>, SCREEN);

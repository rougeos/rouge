// An app that starts programs one after the other from its first line, as Tasks starts git, while
// the framework opens the graphics libraries (test/graphics_drivers.py, T1887). After SPAWN_MS it
// says how many it started and what one of them saw of the loader's switch.
import { spawnSync } from "node:child_process";
import { log, render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const SPAWN_MS = 3000;
const SWITCH = "VK_LOADER_DISABLE_DYNAMIC_LIBRARY_UNLOADING";

//
// Style.
//

const Screen = tiwi.view`
  w-full
  h-full
  bg-chrome
`;

//
// Component.
//

render(<Screen />);

const until = Date.now() + SPAWN_MS;
let started = 0;
const startOne = () => {
  spawnSync("true");
  started += 1;
  if (Date.now() < until) {
    setTimeout(startOne, 2);
    return;
  }
  const child = spawnSync("sh", ["-c", `echo "\${${SWITCH}-unset}"`], { encoding: "utf8" }).stdout.trim();
  log(JSON.stringify({ event: "spawned", started, child }));
};
startOne();

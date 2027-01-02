// Whether the canvas's native module has the terminal's engine. Without it the terminal control runs on a
// scripted stand-in, which reads no escape codes, and Terminal's panes are blank: the desktop leaves the
// app out then. There is nothing to ask the module, so a terminal of its own is asked to set its title.
import { useEffect, useState } from "react";
import { useTerminal } from "@rouge-kit/components";
import { controller } from "@rouge-kit/react";

//
// Constants.
//

const TITLE = "engine";
/** The escape code that sets a terminal's title: the engine reads it, the stand-in does not. */
const ASK = new TextEncoder().encode(`\x1b]0;${TITLE}\x07`);

//
// Controller.
//

export const useTerminalEngine = controller(function useTerminalEngine(): boolean {
  const [hasEngine, setHasEngine] = useState(false);
  const terminal = useTerminal({
    onInput: async () => "written",
    onTitleChange: title => {
      if (title === TITLE) {
        setHasEngine(true);
      }
    },
    onBell: () => {},
  });

  useEffect(() => {
    void terminal.write(ASK).then(terminal.goLive);
  }, [terminal]);

  return hasEngine;
});

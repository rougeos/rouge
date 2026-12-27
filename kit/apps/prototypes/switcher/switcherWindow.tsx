// One window of the switcher's desktop: Files and Messages as their prototypes draw them, any
// other app as the library's frame with a few lines of its own. The window of an app that does
// not answer is darkened, with a spinner (D202).
import type { FC } from "react";
import { Icon, WindowFrame } from "@rouge-kit/components";
import { loaderCircle } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Files } from "../files/files.tsx";
import { Messages } from "../messages/messages.tsx";
import type { SwitchMark, SwitchWindow } from "./switch-apps.ts";

//
// Props.
//

interface SwitcherWindowProps {
  readonly window: SwitchWindow;
  readonly isActive: boolean;
  readonly mark: SwitchMark | undefined;
}

//
// Style.
//

const Place = tiwi.view`
  absolute
`;

const Sheet = tiwi.view`
  grow
  flex
  flex-col
  gap-3
  p-6
  bg-window-content
`;

const Heading = tiwi.text`
  text-lg
  font-semibold
  text-primary
`;

const Line = tiwi.text`
  text-xs
  text-primary
`;

const Turning = tiwi.view`
  animate-spin
`;

const Veil = tiwi.view`
  absolute
  inset-0
  flex
  items-center
  justify-center
  rounded-window
  corner-continuous
  bg-black/45
  text-white
`;

//
// Component.
//

export const SwitcherWindow: FC<SwitcherWindowProps> = props => {
  const { window, isActive, mark } = props;
  const [x, y, w, h] = window.rect;
  const testID = `switcher-window-${window.id}`;

  return (
    <Place role="none" style={{ abs: [x, y], w, h }}>
      {window.id === "files" ? (
        <Files width={w} height={h} isActive={isActive} testID={testID} />
      ) : window.id === "messages" ? (
        <Messages start={4} width={w} height={h} isActive={isActive} testID={testID} />
      ) : (
        <WindowFrame title={window.title} width={w} height={h} isActive={isActive} testID={testID}>
          <Sheet role="none">
            <Heading>{window.title}</Heading>
            {window.lines.map((line, i) => <Line key={i}>{line}</Line>)}
          </Sheet>
        </WindowFrame>
      )}
      {mark === "stuck" ? <Veil role="none"><Turning role="none"><Icon icon={loaderCircle} size={32} stroke={2.25} /></Turning></Veil> : null}
    </Place>
  );
};

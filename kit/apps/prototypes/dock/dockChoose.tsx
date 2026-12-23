// The dock's round in one view (T780): the switches, and the screen they change.
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "@rouge-kit/components";
import { FIRST_CHOICES, type DockChoices } from "./dock-choices.ts";
import { DockControls } from "./dockControls.tsx";
import { DockDesktop } from "./dockDesktop.tsx";
import { useDockDesktop } from "./useDockDesktop.ts";

//
// Props.
//

interface DockChooseProps {
  /** The choices it starts from; the agent's picks for what is left out. */
  readonly initial?: Partial<DockChoices>;
  /** Previews only: windows minimized at the start, and what is open (dockDesktop.tsx). */
  readonly minimizedAtStart?: readonly string[];
  readonly zoomedAtStart?: string;
  readonly initialFolder?: string;
  readonly initialMenu?: string;
  readonly shownName?: string;
  readonly isInitiallyCalled?: boolean;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-4
`;

//
// Component.
//

export const DockChoose: FC<DockChooseProps> = props => {
  const { initial, minimizedAtStart, zoomedAtStart, initialFolder, initialMenu, shownName, isInitiallyCalled } = props;
  const [choices, setChoices] = useState<DockChoices>({ ...FIRST_CHOICES, ...initial });
  const change = (part: Partial<DockChoices>) => setChoices(c => ({ ...c, ...part }));
  const state = useDockDesktop(choices, { minimized: minimizedAtStart, zoomed: zoomedAtStart });

  return (
    <Layout>
      <DockControls choices={choices} onChange={change} />
      <DockDesktop choices={choices} state={state} initialFolder={initialFolder} initialMenu={initialMenu} shownName={shownName} isInitiallyCalled={isInitiallyCalled} onFolderLayout={folder => change({ folder })} />
    </Layout>
  );
};

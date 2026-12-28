// What the typed text finds: the apps, then the answer to a sum or a conversion, then the commands of the
// app in front, never more than a screenful (launcherPanel.tsx), so they are plain rows. The focus stays
// in the field.
import type { FC } from "react";
import { AppIcon, Column } from "@rouge-kit/components";
import { Tr, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { AnswerRow } from "./answerRow.tsx";
import { CommandRow } from "./commandRow.tsx";
import { ResultRow } from "./resultRow.tsx";
import { ResultTitle } from "./resultTitle.tsx";
import type { Answer } from "./sums.ts";
import type { AppCommand } from "./useAppCommands.ts";
import type { LauncherApp } from "./useLauncherApps.ts";

//
// Props.
//

interface LauncherResultsProps {
  readonly apps: readonly LauncherApp[];
  /** The answer, where the text is a sum or a conversion. */
  readonly answer: Answer | undefined;
  readonly isCopied: boolean;
  /** The app in front, whose commands these are. */
  readonly commandsApp: LauncherApp | undefined;
  readonly commands: readonly AppCommand[];
  /** The selected one's place: the apps, the answer, the commands. */
  readonly selected: number;
  readonly testID: string;
  readonly onOpen: (app: LauncherApp) => void;
  readonly onRun: (command: AppCommand) => void;
  readonly onCopy: (answer: Answer) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  px-1.5
  py-1.5
`;

const Name = tiwi.text`
  grow
  w-0
  text-sm
  truncate
`;

//
// Component.
//

export const LauncherResults: FC<LauncherResultsProps> = props => {
  const { apps, answer, isCopied, commandsApp, commands, selected, testID, onOpen, onRun, onCopy } = props;
  const firstCommand = apps.length + (answer ? 1 : 0);

  return (
    <Layout role="listbox" aria-label={t`Results`} testID={`${testID}-results`}>
      {apps.length > 0 ? <ResultTitle><Tr>Apps</Tr></ResultTitle> : null}
      {apps.map((app, i) => (
        <ResultRow key={app.id} label={app.name} size="regular" isSelected={i === selected} testID={`${testID}-${app.id}`} onPress={() => onOpen(app)}>
          <AppIcon icon={app.icon} size={22} />
          <Name role="none">{app.name}</Name>
        </ResultRow>
      ))}
      {answer ? <ResultTitle>{answer.kind === "sum" ? <Tr>Calculation</Tr> : <Tr>Conversion</Tr>}</ResultTitle> : null}
      {answer ? <AnswerRow answer={answer} isSelected={selected === apps.length} isCopied={isCopied} testID={testID} onCopy={onCopy} /> : null}
      {commandsApp && commands.length > 0 ? <ResultTitle><Tr>In {commandsApp.name}</Tr></ResultTitle> : null}
      {commands.map((command, i) => (
        <CommandRow key={command.id} command={command} app={commandsApp} isSelected={firstCommand + i === selected} testID={testID} onRun={onRun} />
      ))}
    </Layout>
  );
};

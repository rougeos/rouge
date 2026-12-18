// What failed, on the stage: an entry that threw, its fixture, or an entry file that did not load.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface ErrorViewProps {
  readonly error: { message: string; stack?: string };
  readonly title?: string;
}

//
// Style.
//

const Panel = tiwi.view`
  flex
  flex-col
  self-stretch
  gap-2
  p-3
  rounded-xl
  bg-surface-1
  border
  border-danger
`;

const Title = tiwi.text`
  text-sm
  font-semibold
  text-danger
`;

const Message = tiwi.text`
  text-xs
  text-primary-solid
`;

const Stack = tiwi.text`
  font-mono
  text-code-xs
  text-secondary-solid
`;

//
// Component.
//

export const ErrorView: FC<ErrorViewProps> = props => {
  const { error, title = "This entry failed" } = props;
  // The frames that matter: the framework's own (node_modules) are left out, paths are shortened
  // to the file's name, and the message (the stack's first line) is shown once.
  const stack = (error.stack ?? "").split("\n").slice(1)
    .filter((l) => !l.includes("node_modules") && l.trim())
    .map((l) => l.replace(/(?:file:\/\/)?\/[^\s()]*\/([^/\s()]+:\d+:\d+)/g, "$1").trim())
    .slice(0, 10).join("\n");
  return (
    <Panel testID="canvas-error" role="alert" aria-label={error.message}>
      <Title>{title}</Title>
      <Message>{error.message}</Message>
      {stack ? <Stack>{stack}</Stack> : null}
    </Panel>
  );
};

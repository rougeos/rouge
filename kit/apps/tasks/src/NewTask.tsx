// New Task (D78): the owner asks for a task from the window. A title, the area (preset to the list
// shown, when it is an area) and, if wanted, a goal. Create runs tools/task new with
// `--owner unassigned` (folder.ts), and the area's coordinator picks it up. Nothing is drawn ahead
// of the file: from the press, the controls are disabled until the watch brings the new file in;
// then the dialog closes with the task selected. A failure shows the tool's one-line reason, and
// the form can be sent again.
//
// A gap for the component library: Dialog cannot disable its Cancel button (or Escape) while a
// request runs; here Cancel does nothing until the task is in or the request failed.
import { tiwi } from "@rouge-kit/style";
import { Dialog, Icon, Select, TextArea, TextInput } from "@rouge-kit/components";
import { triangleExclamationPoint } from "@rouge-kit/icons";
import { useEffect, useRef, useState } from "react";
import type { Creator } from "./folder.ts";
import type { AreaRow } from "./store.ts";
import { strings } from "./strings.ts";

const Form = tiwi.view`flex flex-col w-full gap-3`;
const Field = tiwi.view`flex flex-col w-full gap-1`;
const Label = tiwi.text`text-xs text-secondary`;
const Problem = tiwi.view`flex flex-row items-start w-full gap-2 text-danger`;
const ProblemText = tiwi.text`grow w-0 whitespace-normal text-xs text-primary`;

export interface NewTaskDialogProps {
  areas: readonly AreaRow[];
  /** The area preset: the list shown, when it is an area; else the first area. */
  area: string | null;
  /** Every file of the folder with its task id: the dialog closes when the new one is in. */
  files: readonly { file: string; tid: string | null }[];
  onCreate?: Creator;
  /** The new task is in the folder (its file and area). */
  onDone: (file: string, area: string) => void;
  onCancel: () => void;
  testID: string;
}

export function NewTaskDialog({ areas, area: preset, files, onCreate, onDone, onCancel, testID }: NewTaskDialogProps) {
  const [title, setTitle] = useState("");
  const [area, setArea] = useState(() => (preset && areas.some((a) => a.aid === preset) ? preset : areas[0]?.aid ?? ""));
  const [goal, setGoal] = useState("");
  // Running: the tool has not answered yet; then the id it gave, until the watch brings it in.
  const [running, setRunning] = useState(false);
  const [waitFor, setWaitFor] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const busy = running || waitFor != null;
  // Return in the title field and the dialog's default button may both press Create in one tick.
  const sent = useRef(false);

  const arrived = waitFor != null ? files.find((f) => f.tid === waitFor)?.file ?? null : null;
  useEffect(() => {
    if (arrived != null) onDone(arrived, area);
  }, [arrived]);

  const create = () => {
    if (busy || sent.current || !onCreate || !title.trim() || !area) return;
    sent.current = true;
    setError(null);
    setRunning(true);
    onCreate({ title: title.trim(), area, goal }).then(
      (tid) => { setRunning(false); setWaitFor(tid); },
      (e: unknown) => { sent.current = false; setRunning(false); setError(e instanceof Error ? e.message : String(e)); },
    );
  };

  return (
    <Dialog
      title={strings.newTask}
      description={strings.newTaskHint}
      confirmLabel={strings.create}
      isConfirmDisabled={busy || !onCreate || !title.trim() || !area}
      onConfirm={create}
      onCancel={() => { if (!busy) onCancel(); }}
      isWide
      testID={testID}
    >
      <Form role="none">
        <Field role="none">
          <Label>{strings.taskTitle}</Label>
          <TextInput label={strings.taskTitle} placeholder={strings.taskTitleHint} value={title} onChange={setTitle} onSubmit={create}
            isDisabled={busy} shouldAutoFocus testID={`${testID}-title`} />
        </Field>
        <Field role="none">
          <Label>{strings.area}</Label>
          <Select label={strings.area} options={areas.map((a) => ({ value: a.aid, label: a.name }))} value={area} onChange={setArea}
            isDisabled={busy} testID={`${testID}-area`} />
        </Field>
        <Field role="none">
          <Label>{strings.goal}</Label>
          <TextArea label={strings.goal} placeholder={strings.goalHint} value={goal} onChange={setGoal} minLines={3} maxLines={8}
            isDisabled={busy} testID={`${testID}-goal`} />
        </Field>
        {error != null ? (
          <Problem role="status" testID={`${testID}-error`}>
            <Icon icon={triangleExclamationPoint} size={14} />
            <ProblemText>{error}</ProblemText>
          </Problem>
        ) : null}
      </Form>
    </Dialog>
  );
}

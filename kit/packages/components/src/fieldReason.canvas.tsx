// Why a value is refused, in a form of three fields (T1900): today's look, the red ring and the bubble
// that the refused name in a table has (T887), and a form to try. Over made-up people.
import { useRef, useState, type FC, type ReactNode, type RefObject } from "react";
import { entry } from "@rouge-kit/canvas";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button } from "./button.tsx";
import { Column } from "./column.tsx";
import { FieldReason } from "./fieldReason.tsx";
import { Preview } from "./preview.tsx";
import { Row } from "./row.tsx";
import { useMetrics } from "./scale.ts";
import { TextArea } from "./textArea.tsx";
import { TextInput } from "./textInput.tsx";

//
// Constants.
//

const NO_AT = "An address needs an @.";
const TAKEN = "This address is already with another person. Choose another one.";
const NO_NAME = "Enter a name.";
const NOTHING = () => {};

//
// Props.
//

interface LabeledProps {
  readonly label: string;
  readonly fieldRef?: RefObject<HostNode | null>;
  readonly children: ReactNode;
}

interface CaseProps {
  readonly title: string;
  readonly note: string;
  readonly children: ReactNode;
}

//
// Style.
//

const Cases = tiwi(Row)`
  flex-wrap
  items-start
  gap-16
  w-[848px]
`;

const CaseLayout = tiwi(Column)`
  gap-4
  w-60
`;

const Heading = tiwi(Column)`
  gap-1
  h-[70px]
`;

const Title = tiwi.text`
  font-medium
  text-primary
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

const Form = tiwi(Column)`
  gap-3
`;

const LabeledLayout = tiwi(Column)`
  gap-1
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

const Problem = tiwi.text`
  text-xs
  text-danger
`;

const Buttons = tiwi(Row)`
  items-center
  justify-end
  gap-2
`;

const Done = tiwi.text`
  grow
  text-xs
  text-secondary
`;

//
// Component.
//

const Labeled: FC<LabeledProps> = props => {
  const { label, fieldRef, children } = props;

  return (
    <LabeledLayout ref={fieldRef}>
      <Label>{label}</Label>
      {children}
    </LabeledLayout>
  );
};

const Case: FC<CaseProps> = props => {
  const { title, note, children } = props;

  return (
    <CaseLayout>
      <Heading>
        <Title>{title}</Title>
        <Note>{note}</Note>
      </Heading>
      {children}
    </CaseLayout>
  );
};

const Today: FC = () => (
  <Form>
    <Labeled label="Name"><TextInput label="Name" value="Ada Moreau" /></Labeled>
    <Labeled label="Email">
      <TextInput label="Email" value="ada.example.com" spelling="off" isInvalid invalidRing="accent" forceState={["focus"]} />
      <Problem>{NO_AT}</Problem>
    </Labeled>
    <Labeled label="Phone"><TextInput label="Phone" value="555 0134" spelling="off" /></Labeled>
    <Buttons><Button onPress={NOTHING}>Cancel</Button><Button variant="primary" onPress={NOTHING}>Add</Button></Buttons>
  </Form>
);

const AtTheField: FC<{ readonly error: string; readonly testID: string }> = props => {
  const { error, testID } = props;

  return (
    <Form>
      <Labeled label="Name"><TextInput label="Name" value="Ada Moreau" /></Labeled>
      <Labeled label="Email"><TextInput label="Email" value="ada.example.com" spelling="off" error={error} forceState={["focus"]} testID={testID} /></Labeled>
      <Labeled label="Phone"><TextInput label="Phone" value="555 0134" spelling="off" /></Labeled>
      <Buttons><Button onPress={NOTHING}>Cancel</Button><Button variant="primary" onPress={NOTHING}>Add</Button></Buttons>
    </Form>
  );
};

const TabbedOn: FC = () => (
  <Form>
    <Labeled label="Name"><TextInput label="Name" value="Ada Moreau" /></Labeled>
    <Labeled label="Email"><TextInput label="Email" value="ada.example.com" spelling="off" error={NO_AT} testID="reason-left" /></Labeled>
    <Labeled label="Phone"><TextInput label="Phone" value="555 0134" spelling="off" forceState={["focus"]} /></Labeled>
    <Buttons><Button onPress={NOTHING}>Cancel</Button><Button variant="primary" onPress={NOTHING}>Add</Button></Buttons>
  </Form>
);

// A canvas stage is not the window, so the side the window's edge would choose is given.
const AtTheEdge: FC = () => {
  const metrics = useMetrics("regular");

  return (
    <Form>
      <Labeled label="Name"><TextInput label="Name" value="Ada Moreau" /></Labeled>
      <Labeled label="Phone"><TextInput label="Phone" value="555 0134" spelling="off" /></Labeled>
      <Labeled label="Email"><TextInput label="Email" value="ada.example.com" spelling="off" isInvalid forceState={["focus"]} testID="reason-edge" /></Labeled>
      <FieldReason anchor="reason-edge" text={NO_AT} metrics={metrics} said={0} isShown side="top" />
    </Form>
  );
};

const Trial: FC = () => {
  const [name, setName] = useState("");
  const [email, setEmail] = useState("ada.example.com");
  const [notes, setNotes] = useState("");
  const [errors, setErrors] = useState<{ readonly name?: string; readonly email?: string }>({});
  const [done, setDone] = useState("");
  const nameField = useRef<HostNode>(null);
  const emailField = useRef<HostNode>(null);

  const add = () => {
    const found = { name: name.trim() === "" ? NO_NAME : undefined, email: email.includes("@") ? undefined : NO_AT };
    setErrors(found);
    const first = found.name ? nameField : found.email ? emailField : undefined;
    setDone(first ? "" : "Added.");
    if (first) {
      void native.focusFirst(first);
    }
  };

  return (
    <Form>
      <Labeled label="Name" fieldRef={nameField}>
        <TextInput label="Name" value={name} error={errors.name} testID="reason-try-name" onSubmit={add}
          onChange={next => { setName(next); setErrors(now => ({ ...now, name: undefined })); }} />
      </Labeled>
      <Labeled label="Email" fieldRef={emailField}>
        <TextInput label="Email" value={email} spelling="off" error={errors.email} testID="reason-try-email" onSubmit={add}
          onChange={next => { setEmail(next); setErrors(now => ({ ...now, email: undefined })); }} />
      </Labeled>
      <Labeled label="Notes"><TextArea label="Notes" value={notes} minLines={2} testID="reason-try-notes" onChange={setNotes} /></Labeled>
      <Buttons><Done role="status">{done}</Done><Button variant="primary" testID="reason-try-add" onPress={add}>Add</Button></Buttons>
    </Form>
  );
};

//
// Entries.
//

export const RefusedFields = entry("Text input: why a value is refused", () => (
  <Cases>
    <Preview>
      <Case title="Today" note="A red border in the yellow ring. The reason has a line of its own, which moves the rest down.">
        <Today />
      </Case>
      <Case title="In the Field" note="Red ring, and the reason under it, as for a name in a table. It covers the next label.">
        <AtTheField error={NO_AT} testID="reason-short" />
      </Case>
      <Case title="On to the Next Field" note="The reason goes. The red border and a warning sign stay; rest the pointer there, or go back, to read it.">
        <TabbedOn />
      </Case>
      <Case title="A Reason on Two Lines" note="It covers the next field while you are in this one.">
        <AtTheField error={TAKEN} testID="reason-long" />
      </Case>
      <Case title="At the Window’s Lower Edge" note="With no room below, the reason goes above the field.">
        <AtTheEdge />
      </Case>
    </Preview>
    <Case title="To Try" note="Press Add. The first field that is refused gets the keyboard. Tab on, come back, correct it.">
      <Trial />
    </Case>
  </Cases>
), { group: "Components/Text input", size: "content", padding: 24 });

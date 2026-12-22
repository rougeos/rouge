// example:start
import { useState, type FC } from "react";
import { Button, Column, Dialog } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";

//
// Style.
//

const Layout = tiwi(Column)`
  items-start
  gap-2
`;

const Status = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

export const DeleteConfirmation: FC = () => {
  const [isOpen, setIsOpen] = useState(false);
  const [deleted, setDeleted] = useState(0);

  return (
    <Layout>
      <Button onPress={() => setIsOpen(true)}>Delete Report…</Button>
      <Status>Deleted {deleted} times</Status>
      {isOpen ? (
        <Dialog
          title="Delete File?"
          description="“Report” will be deleted. You can't undo this."
          confirmLabel="Delete"
          isDestructive
          onConfirm={() => {
            setDeleted(deleted + 1);
            setIsOpen(false);
          }}
          onCancel={() => setIsOpen(false)}
        />
      ) : undefined}
    </Layout>
  );
};
// example:end

import { useState } from "react";
import { Button, Column, Dialog, Text } from "@rouge-kit/components";

export function DeleteConfirmation() {
  const [open, setOpen] = useState(false);
  const [deleted, setDeleted] = useState(0);
  return (
    <Column $gap="2" $align="start">
      <Button onPress={() => setOpen(true)}>Delete Report…</Button>
      <Text $tone="secondary">Deleted {deleted} times</Text>
      {open ? (
        <Dialog
          title="Delete “Report”?"
          description="This cannot be undone."
          confirmLabel="Delete"
          destructive
          onConfirm={() => {
            setDeleted(deleted + 1);
            setOpen(false);
          }}
          onCancel={() => setOpen(false)}
        />
      ) : null}
    </Column>
  );
}

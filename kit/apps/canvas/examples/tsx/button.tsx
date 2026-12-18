import { useState } from "react";
import { Button, ButtonGroup, Column, Text } from "@rouge-kit/components";
import { trash } from "@rouge-kit/icons";

export function Buttons() {
  const [count, setCount] = useState(0);
  const save = () => setCount(count + 1);
  return (
    <Column $gap="3" $align="start">
      <ButtonGroup>
        <Button onPress={save}>Save</Button>
        <Button variant="primary" onPress={save}>Save</Button>
        <Button variant="light" onPress={save}>Save</Button>
        <Button icon={trash} disabled>Delete</Button>
      </ButtonGroup>
      <ButtonGroup>
        <Button size="small">Small</Button>
        <Button size="regular">Regular</Button>
        <Button size="large">Large</Button>
      </ButtonGroup>
      <Text $tone="secondary">Saved {count} times</Text>
    </Column>
  );
}

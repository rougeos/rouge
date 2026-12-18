// example:start
import { useState, type FC } from "react";
import { Button, ButtonGroup, Column } from "@rouge-kit/components";
import { trash } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";

//
// Style.
//

const Layout = tiwi(Column)`
  items-start
  gap-3
`;

const Status = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

export const Buttons: FC = () => {
  const [count, setCount] = useState(0);
  const save = () => setCount(count + 1);

  return (
    <Layout>
      <ButtonGroup>
        <Button onPress={save}>Save</Button>
        <Button variant="primary" onPress={save}>Save</Button>
        <Button variant="light" onPress={save}>Save</Button>
        <Button icon={trash} isDisabled>Delete</Button>
      </ButtonGroup>
      <ButtonGroup>
        <Button size="small">Small</Button>
        <Button size="regular">Regular</Button>
        <Button size="large">Large</Button>
      </ButtonGroup>
      <Status>Saved {count} times</Status>
    </Layout>
  );
};
// example:end

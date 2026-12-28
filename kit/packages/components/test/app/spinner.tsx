// The spinner as a screen mounts it (test/spinner.py, T1609): a button starts a wait, which mounts
// a mark drawn at once beside a spinner with its own name and one with a name of the caller's.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, Spinner, Text } from "../../src/index.ts";

//
// Style.
//

const Page = tiwi(Column)`
  items-start
  gap-2
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Item = tiwi.view`
  p-2
  bg-fill-2
`;

//
// Component.
//

const App: FC = () => {
  const [isLoading, setIsLoading] = useState(false);
  return (
    <Page>
      <Item role="button" aria-label="Load" onPress={() => setIsLoading(true)} testID="load">
        <Text>Load</Text>
      </Item>
      {isLoading && (
        <>
          <Item testID="mark">
            <Text>Waiting</Text>
          </Item>
          <Spinner testID="spin" />
          <Spinner label="Getting files" testID="named" />
        </>
      )}
    </Page>
  );
};

render(<App />);

// The spinner as a screen mounts it (test/spinner.py, T1609): a button starts a wait, which mounts
// a mark drawn at once beside a spinner with its own name, one with a name of the caller's and one
// that does not wait. With the tab `share`, one large spinner that shows how far something is, and
// a button for each share it is told (T1925).
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row, Spinner, Text } from "../../src/index.ts";

//
// Constants.
//

/** The shares a button gives, in percent; `none` is a total that is not known. */
const SHARES = ["none", 0, 0.4, 10, 25, 42, 58, 75, 99, 99.6, 100] as const;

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

const Shares = tiwi(Row)`
  gap-2
`;

//
// Component.
//

const Share: FC = () => {
  const [isShown, setIsShown] = useState(false);
  const [share, setShare] = useState<(typeof SHARES)[number]>("none");
  return (
    <Page>
      <Item role="button" aria-label="Show" onPress={() => setIsShown(true)} testID="show">
        <Text>Show</Text>
      </Item>
      <Shares>
        {SHARES.map(to => (
          <Item key={to} role="button" aria-label={`${to}`} onPress={() => setShare(to)} testID={`to-${to}`}>
            <Text>{`${to}`}</Text>
          </Item>
        ))}
      </Shares>
      {isShown && <Spinner size={32} value={share === "none" ? undefined : share / 100} testID="share" />}
    </Page>
  );
};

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
          <Spinner isImmediate testID="now" />
        </>
      )}
    </Page>
  );
};

render(process.env.DEMO_TAB === "share" ? <Share /> : <App />);

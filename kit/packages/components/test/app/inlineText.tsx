// Runs inside a text (test/inline_text.py, kit/docs/proposals/inline-text.md): a sentence with a
// bold word, a link and an icon; a second whose link wraps across two lines; a third whose run
// carries padding, which the core must refuse with a warning; and an output that counts each
// link's presses.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import * as icons from "@rouge-kit/icons";
import { Icon, Link } from "../../src/index.ts";

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly value: number;
}

//
// Style.
//

const Layout = tiwi.view`
  flex
  flex-col
  gap-4
  p-6
  w-full
  h-full
  bg-surface-1
`;

const Narrow = tiwi.view`
  w-[140px]
`;

const Hint = tiwi.text`
  text-sm
  text-secondary
  whitespace-normal
`;

const Key = tiwi.text`
  font-semibold
  text-primary
`;

const Padded = tiwi.text`
  px-2
  font-semibold
`;

const Output = tiwi.text`
  text-xs
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;

  return <Output testID={id} role="status" aria-label={`${id}=${value}`}>{`${id}=${value}`}</Output>;
};

const App: FC = () => {
  const [help, setHelp] = useState(0);
  const [wrapped, setWrapped] = useState(0);

  return (
    <Layout>
      <Hint testID="sentence">Press <Key>Return</Key> to save, or <Link testID="help" onPress={() => setHelp(n => n + 1)}>read the help</Link>. Tap <Icon icon={icons.share} label="Share" /> to share.</Hint>
      <Narrow>
        <Hint testID="wrapped">Or <Link testID="wrap-link" onPress={() => setWrapped(n => n + 1)}>read the whole help page</Link> first.</Hint>
      </Narrow>
      <Hint testID="refused">A <Padded>padded</Padded> run.</Hint>
      <Out id="out-help" value={help} />
      <Out id="out-wrapped" value={wrapped} />
    </Layout>
  );
};

render(<App />);

// The code view: TSX and Rust, with and without a header and line numbers, and a long line
// that scrolls sideways. The pictures check reads the ink of known tokens in these entries
// (test/code-view.mjs). The sample texts are the entry's own; the code examples' pages show real
// files (apps/canvas/examples).
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { CodeView } from "./codeView.tsx";

//
// Constants.
//

const TSX = `import { useState } from "react";
import { Button, Column, Text } from "@rouge-kit/components";

// A press counts; the label says how many.
export function Counter({ start = 0 }: { start?: number }) {
  const [count, setCount] = useState(start);
  return (
    <Column className="items-start gap-2">
      <Button variant="primary" onPress={() => setCount(count + 1)}>Add one</Button>
      <Text $tone="secondary">{\`Pressed \${count} times\`}</Text>
    </Column>
  );
}`;

const RUST = `use kit_macros::tiwi;

/// A card, declared with classes.
tiwi! {
    pub Card = view "p-4 rounded-xl corner-continuous bg-surface-1" {
        size: { regular: "p-4", compact: "p-2.5" },
        defaults: { size: regular },
    }
}

#[derive(Debug, Clone, Copy)]
struct Point<'a> { x: f32, name: &'a str }

fn main() {
    let s = Card::new().size(CardSize::Compact).style();
    let c = 'x';
    println!("{s:?} {} {}", 42u8, c);
}`;

const LONG = `const message = "A line much longer than the view is wide scrolls sideways rather than wrapping, so the code keeps its shape and its indentation reads true.";`;

const copied = () => true;

//
// Style.
//

const Pair = tiwi.view`
  flex
  flex-row
  items-start
  gap-6
`;

const CodeBox = tiwi.view`
  w-[600px]
`;

const Stack = tiwi.view`
  flex
  flex-col
  gap-6
  w-[520px]
`;

//
// Entries.
//

export const Languages = entry("Code view: TSX and Rust", () => (
  <Pair>
    <CodeBox><CodeView code={TSX} language="tsx" title="TSX" onCopy={copied} testID="code-tsx" /></CodeBox>
    <CodeBox><CodeView code={RUST} language="rust" title="Rust, compiled" hasLineNumbers onCopy={copied} testID="code-rust" /></CodeBox>
  </Pair>
), { group: "Components/Code view", size: [1280, 520] });

export const Labeled = entry("Code view: badge, note, long line", () => (
  <Stack>
    <CodeView code={RUST.split("\n").slice(0, 9).join("\n")} language="rust" title="Rust, proposed (not built)" badge="Proposed"
      note="This interface does not exist yet; this is the design in spec 13 written out." testID="code-proposed" />
    <CodeView code={LONG} language="tsx" testID="code-long" />
  </Stack>
), { group: "Components/Code view", size: [600, 480] });

# @rouge-kit/components

The component library (specs/13-app-framework.md, step 5): native controls in our look
(`kit/design/`), written with Tiwi-style components on the kit's elements. Every component has a
`*.canvas.tsx` file next to it showing each variant, size and state, in light and dark.

| Component | File | Notes |
| --- | --- | --- |
| Row, Column, Text | `layout.tsx` | Text is 13 / 18 primary ink by default; the ladder, ink roles, truncation |
| Icon | `Icon.tsx` | Draws an icon of `@rouge-kit/icons` at the size and stroke its control sets (`IconContext`); `filled` only for icons with a twin (a type error otherwise) |
| Button, IconButton, ButtonGroup, ToolbarGroup | `Button.tsx` | The shared pressable behaviour is `pressable()` |
| Switch, Checkbox, RadioGroup, SegmentedControl | `toggles.tsx` | The checkbox, radio group and segmented control are ours (the reference has none) |
| TextInput, TextArea | `fields.tsx` | Focus shown by the border; Escape stops at the field |
| Shortcut | `Shortcut.tsx` | Key caps or text, in the platform's notation |

## States

No control changes on hover (D63). A press changes the fill (and the ink where the design says
so), never the size or the position. Keyboard focus shows a 2 px ring that follows the control's
corners; open looks pressed; disabled fades to 40%.

## Forced states, for previews

Pressed, keyboard focus and open come from input. A preview may force them: wrap it in
`<Preview>` and pass `forceState={["press"]}` (or `"focus"`, `"open"`) to a control. Outside a
`<Preview>` the prop is ignored. Underneath, it is one host prop, `force` (`docs/protocol.md`),
which any tool can set on an element.

## Tests

- `npm test -w @rouge-kit/components`: unit tests of the pure parts (shortcut notation).
- `test/behaviour.sh` (Linux, headless): activation, keyboard, focus movement, selection,
  toggling, field editing and the accessibility tree, with real pointer and keyboard input.
- `test/checks.mjs <snapshot folder>`: optical centring of labels and icons and the evenness of
  focus rings, measured in `kit-canvas snapshot packages/components --scale 2` pictures.
- `test/icons-vs-resvg.mjs <snapshot folder> <resvg>`: our icon rendering against resvg's.
- `test/perf.sh`: mount time and memory of 500 buttons and 500 switches against plain boxes.

# How a component is written

Every component in `kit/` is written to one structure: the library's (`packages/components`), the
apps', the prototypes', the canvas's own, and the code examples. The owner decided it on
2026-12-18 (D94), after seeing code examples that called components with props and styled nothing
through Tiwi: "It was part of the design to have tiwi in both TSX [and] rust."

This file is the rule. A reviewer sends back a component that does not follow it. Where a rule here
and a file disagree, the file is wrong, unless the difference is a measured exception (see Style).
Where an app's logic lives, apart from its components (controller hooks, and fakes of them on the
canvas), is in [app-structure.md](app-structure.md); the rules of both, one line each for a
reviewer to answer, are in [review-checklist.md](review-checklist.md).

## The structure

```tsx
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Row } from "./row.tsx";

//
// Props.
//

interface SwitchRowProps {
  readonly label: string;
  readonly isChecked: boolean;
  readonly isDisabled?: boolean;
  readonly onChange: (isChecked: boolean) => void;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  gap-2
`;

const Label = tiwi.text`
  text-xs
  text-primary

  ${{
    disabled: `text-disabled`,
  }}
`;

//
// Component.
//

export const SwitchRow: FC<SwitchRowProps> = props => {
  const { label, isChecked, isDisabled, onChange } = props;

  return (
    <Layout>
      <Label $disabled={isDisabled}>{label}</Label>
      <Switch label={label} isChecked={isChecked} isDisabled={isDisabled} onChange={onChange} />
    </Layout>
  );
};
```

- Three sections, in this order, each under its three-line separator: `// Props.`, `// Style.`,
  `// Component.`. A file with types or constants of its own puts them in a `// Types.` or
  `// Constants.` section before the props. A section a file does not need is left out.
- The component is a `const` typed `FC<Props>`, taking `props` and destructuring it on its first
  line. A component that needs a type parameter is a function declaration with the same body
  shape.
- Declarations run top-down: anything used appears above its use.

## Style

- **Spaces come from the recipes.** A padding, a margin or a gap is what [spacing.md](spacing.md)
  says for its place (`gap-controls`, `p-panel`), never a new number; `yarn test` refuses one off
  the set.
- **Every style is a Tiwi component.** An element's look is declared once, in the Style section,
  as `tiwi.view`, `tiwi.text`, `tiwi.scroll` and so on, or `tiwi(Base)` to extend a component,
  and is given a name that says what the element is (`Track`, `Thumb`, `Header`, `Layout` for the
  outermost arranging element).
- **No class strings in JSX.** `className` is not how an element gets its look. Its one use is a
  single adjustment at the call site of a component from another module (`<Table
  className="grow" />`); if the same adjustment is written twice, it becomes a Tiwi component or
  a variant.
- **An exception to a rule** exists only where a measurement requires it. It is named in the
  structure check (`MEASURED` in `packages/components/test/component-structure.test.mjs`) with
  the task that measured it and an exact count, so that it cannot grow, and listed here. The
  first: the code view's token runs and lines are plain `<text>` elements with whole class
  strings (`codeView.tsx`, ten of them), because a page of code is a thousand runs or more. With
  a styled component per run, the first visit of a code page took 131 ms against a budget of 6
  frames, and 40 ms with plain elements (T148); with a paragraph per line, the smallest example
  is 304 elements instead of 1258, and its switch 29 ms instead of 38 (T190). The owner accepted
  it on 2026-12-21, answering T161: "Ok sure."
- **One utility per line** in the template, related ones grouped by a blank line. Variants come
  last, in a `${{ … }}` block.
- **Variants are `$` props.** A group (`size: { small: …, large: … }`) is set with `$size="small"`;
  a single class string (`selected: …`) is a boolean, `$selected`. Defaults are declared with
  `$defaultVariants`. A variant's key is a style word (`selected`, `disabled`, `compact`), not a
  predicate: it names the look, and the prop that drives it carries the predicate
  (`$selected={isSelected}`). A number is refused as a key: `two: "line-clamp-2"`, not `2: …`.
- **A value made of parts is written in one variant.** A transition's time and curve, a position's
  edges, a border's widths, the corners, a shadow or ring and its color, a gradient, an offset and a
  line height may have parts in the base and in one variant, not in two that can both be on (two
  `$` variants, or `dark:` and `sm:`): only one variant's value would be drawn, so the build refuses
  the two and names them. The values of one group are never on together.
- **`Row` and `Column`** are what an arranging element starts from: `flex`, a direction and
  `min-w-0`, nothing else. A component extends them with what it adds, ``tiwi(Row)`items-center
  gap-2` ``; conflicting utilities resolve by intent. A plain `tiwi.view` is for an element that
  is not a flex container or that wants its content's minimum width.
- **`grow` or `flex-auto`.** `grow` (and `flex-1`) shares the room without looking at the content;
  `flex-auto` starts from the content, which is what a box in a `flex-wrap` row needs to take a line
  of its own when its content does not fit.
- **Motion names its purpose.** Something that moves takes the standard set's class for what it is
  doing (`motion-appear`, `motion-move`, `motion-resize`, `motion-state`, `motion-follow`,
  `motion-dismiss`, with `-out` for the way away), and something that appears or leaves takes
  `enter-standard` and `exit-standard`, or the two with `-blur`; never a spring, a duration or an
  entrance of its own; the set
  and its rules are in [motion.md](motion.md) (D229). The switch's thumb is the one exception. A test
  holds it for `kit/` and `apps/` (`packages/components/test/motion-one-offs.test.mjs`).
- **Inline `style`** is for values computed at run time only (a measured size, a position that
  follows a drag, a metric from the control scale). A constant is a class.
- **A style is private to its file.** A file never exports a piece of a component's styling for
  another file to assemble. What is shared is a real component.
- Classes name start and end, never left and right; a class is written whole, never built from
  pieces of strings (`kit/packages/style/README.md`).

## Props

- An `interface` named after the component, `…Props`, every field `readonly`.
- **Required by default.** A prop is optional only when a call site truly has nothing to pass. A
  value that can be absent is written `readonly icon: Icon | undefined`, so that forgetting it
  cannot look like a choice. Booleans are the exception: they may be optional, absence reading as
  false, which keeps `<Button isDisabled>` short. A group of props that only make sense together
  is one optional object with required fields.
- **Every boolean is a predicate** beginning with a conjugated verb: `isDisabled`, `isChecked`,
  `isOpen`, `hasSubmenu`, `shouldTruncate`. Never a bare adjective or participle (`disabled`,
  `checked`, `open`, `selected`), in props, locals, parameters and fields alike. The platform's
  spelling is kept where it is written onto a host element (`<view disabled={isDisabled}
  aria-checked={isChecked} />`) and in a Tiwi variant's key.
- **Order from general to specific** by what the value is about, with every handler after every
  value. At a call site, `key` first, then the props in the order of the interface.
- `undefined`, not `null`, for an absent value.
- **A starting value that the component then keeps** (an uncontrolled prop) is named
  `default…` (`defaultValue`, `defaultSelected`), and a starting boolean `isInitially…`
  (`isInitiallyOpen`, `isInitiallyChecked`). The names were written in the conversion (T161) and
  the owner accepted them on 2026-12-21: "Yes."
- **No spreading.** `{...props}` and `{...rest}` are not written: a spread is an untyped hole in
  a component's interface. One exception, inside the library only: a pressable control's own
  element takes what `usePressable` returned, `<ButtonFrame … {...host}>` (D212). Decided by the
  owner on 2026-12-21, answering T161: "Could we build a standard "pressable context" that menus
  use (but that could be used for other things) and we replace pressable with a usePressable.
  This way we only keep the B spread, and all the core components by default support a parent
  wanting to inject things." The structure check accepts that spread in `packages/` and nothing
  else.
- **What a parent gives a pressable control** goes through `PressableContext` (`usePressable.ts`),
  never through props the caller spreads. A menu takes its trigger as an element,
  `<Menu label="Edit" entries={EDIT} onAction={setChosen} trigger={<Button>Edit</Button>} />`,
  and a menu bar its titles as `title={(m) => <Button>{m.title}</Button>}`: the button takes the
  press that opens the menu, its open state, the popup's kind and its key by itself. The first
  pressable control below the context takes it and provides nothing to its own children, so a
  trigger is one control (a group of options gives none of its options anything). The merge:
  the control's own press runs, then the parent's (the same for a held pointer); disabled by
  either, neither runs; open by either; the popup's kind and the key are the parent's; the name,
  the role, pressed, default and cancel are the control's own.
- **An element of an app's own** that must press (a menu bar title in its own look, a tile)
  starts from the library's `Pressable`, as an arranging element starts from `Row`:
  `const DockTile = tiwi(Pressable)`…``, then `<DockTile label="Files" onPress={open} />`. It
  takes what a parent gives as every control does, so app code neither spreads nor lists the
  hook's props. `usePressable` itself is for an element that cannot be a `Pressable`, one that is
  not a view (Link, a run of text), which passes what it needs by name. A `Pressable` that also
  arranges its children writes `Row`'s or `Column`'s classes first (`flex flex-row min-w-0`).
- **A short click shows:** a `Pressable` is drawn pressed for a moment at least; one that shows
  its click another way passes `hasPressHold={false}`.
- A component that wraps another one names its own props and maps them; it does not re-export
  the wrapped component's props.

## Text

New text is written localized (D95, D217; how, in
[`packages/intl/README.md`](../packages/intl/README.md)).

- **Text an element draws** is written in it as `<Tr>…</Tr>`. **Text given as a prop**
  (`label`, `title`, `placeholder`, `aria-label`) is `` t`…` ``. **Plain text needed at once**
  (a row of a template list, an error's message, a part of a longer text) is `` t.string`…` ``.
- **No table of strings, and no English put together by hand.** A count is
  `plural(n, { one: "# task", other: "# tasks" })`, a choice of words `select(kind, { … })`,
  never `n === 1 ? … : …` or a sentence joined from pieces: the whole sentence is one message.
- **A value inside a message has a name**: a plain identifier or a field (`{task.owner}`).
  Anything computed is given a name first (`const line = i + 1`); the build stops on it with
  that advice otherwise.
- **A prop that takes text is typed `Text`** (from `@rouge-kit/intl`: a string or a message),
  never `string`; a component hands it on as it is.
- **The library's own words are messages too**, each a `t` at its use, as the prop's default
  (`` closeLabel = t`Close` ``). Text outside a message is an error in the library and a warning
  in an app (`unwrappedLevel` in `packages/intl/src/transform.mjs`); a canvas entry and a test
  keep their own text.
- **Translations are files** beside the package (`locales/<language>.json`): after adding or
  changing a text, `kit-react intl extract` and fill what it leaves
  ([making-an-app.md](making-an-app.md), "Languages").
- **A long word in a translation is given its place to break** with a soft hyphen, written `\u00ad`
  so that a review can see it: between the parts of a compound ("Wiederherstellungs\u00adpunkte"),
  nowhere else, and only where the word is long for its place. The line that ends there shows a
  hyphen; anywhere else nothing is drawn, and a screen reader hears the word whole. A button's label
  stays on one line: one that does not fit is shortened.
- **An id or a key is never made from what is shown**: `sourceOf(text)` gives a text's English
  as written, the same in every language (a menu's test id, a menu item's value).
- **An app's own name is a message** (the owner, 2026-12-22, answering T170: "An app's name is a
  message: our own apps' names can be translated, as macOS does"): a first-party app writes its
  name as `` t`Tasks` `` in its window title and wherever else it shows it, so that a language may
  give it its own word. Another maker's app decides for itself; nothing translates a name its
  app wrote as plain text.

## Names and descriptions

What a screen reader says of an element is its name (`aria-label`; a control's `label`), then its
role and state, then its description (`aria-description`). T544.

- **The name is short, and says what the element is.** It is what the reader hears each time it
  comes by, and what a person says to press it by voice.
- **An element that holds a title and more is named by the title alone,** and described by the rest:
  an empty state, a notice, a card. Its texts stay texts inside it, to be read one by one.

  ```tsx
  <Empty role="status" aria-label={t`No Tasks`} aria-description={t`Task files in this folder show here as they are written.`}>
  ```

- **Describe only what helps after the name:** what an empty place is for, what a setting does, why
  a button cannot be pressed. Never the name again, nor the role or the state, which are said
  already.
- **A menu's row is described by the heading over it** (`{ group }`), by itself. The section ends at the next
  heading or at a separator (T1912).
- **An element given no name takes one from its texts** if it is of a kind that has one (a button, an
  option, a status). That is right for a button with one word in it.
  - The name of a status, an alert, a heading, a tab, an option, a switch, an item, a row or a cell
    then stops at 400 bytes, at the end of a character, with nothing to say that it was cut.
  - The name of a button, a link, a check box, a radio button or a plain menu item is all of its
    texts, however long.
  - So an element that may hold more than a few words is given a name.
- **A window's name is the app's,** as its `package.json` declares it (`kit.name`). An app that a test
  starts in another app's folder has that one's name (T376).

## Files and parts

- **One component a file; the file is named after it,** in lower camel case: `switch.tsx`
  exports `Switch`, `iconButton.tsx` exports `IconButton`. Types and small private helpers that
  serve only that component live in the same file.
- **Parts are standalone, prefixed exports** (`DialogTitle`, `MenuItem`, `ToolbarGroup`), each in
  the component's file when they are only used with it. Never a static property (`Dialog.Title`).
- **Fewer files, less indirection.** No helper, wrapper component, local variable or file that
  is used once, unless it names something that is not obvious. JSX is returned in place, not
  bound to a local first. A constant sits beside its only user.
- **Children before slots.** A component takes `children` where it can, not a prop per region.
- **Leaf components know nothing of the app.** A row, a cell, a bubble takes data and handlers;
  it does not import commands, services or app state. Large blocks of JSX do not sit in a
  window's or an app's root file: they are components of their own.
- **Match the siblings.** Before naming, ordering or styling something, read the nearest
  component that does the same kind of thing and do it the same way. A rename is finished in one
  change: identifiers, props, types, files, strings and tests.
- Braces on every `if`, `else`, `for` and `while`. `map`, `filter` and `flatMap` rather than
  loops. American spelling.

## The buttons of a dialog

Cancel is never the default and never the main button (the owner, 2027-01-01); Escape presses it.
This holds in a `Dialog` and in a row of buttons drawn by hand: never `isCancel` with `isDefault`.
A `Dialog` whose main button loses something says which kind of loss it is
([components](../design/components.md#13-dialog)):

- `loss="chosen"` for an action the person asked for by name (Empty the Trash, Force Quit, Remove):
  its button stays the default.
- `loss="warned"` for a loss they did not ask for (replacing a file, closing an app to update it):
  no button is the default, and the button is red.

Without `loss` nothing is lost. `isDestructive` is a button's, for the first click in a window behind
(D213); a `Dialog` sets it itself.

## In Rust

The same three parts in the same order: the props (a struct, booleans as predicates), the style
(one `tiwi!` block declaring the same named elements with the same class strings and variants as
the TypeScript would), the component (a function). One block for the whole style section, not one macro
per element: the owner weighed the two on 2026-12-18 ("Isn't it a little overkill to have the tiwi
expression be the entire block, instead of each variable using a tiwi macro?") and, shown both
forms, kept this one ("let's keep the single macro then"). A declaration generates a type, so its
name stays inside the macro either way. `tiwi!` is the only part of the Rust interface
that exists today (`crates/kit-macros`); the rest is designed in spec 13, section 5, and the code
examples show it as proposed. When it is built, it is built to this structure.

## Open, for the owner

- **The accessible name** is `label`; the web's spelling would be `ariaLabel`. Ours is kept
  because nothing in our interface is the web's.
- **`Text`** keeps variants for size, tone and weight (`<Text $tone="secondary">`), where the
  rules would have a file declare its own `tiwi.text`.
- **Class order inside a template** is not enforced by a tool yet.

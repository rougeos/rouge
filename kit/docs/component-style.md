# How a component is written

Every component in `kit/` is written to one structure: the library's (`packages/components`), the
apps', the prototypes', the canvas's own, and the code examples. The owner decided it on
2026-12-18 (D94), after seeing code examples that called components with props and styled nothing
through Tiwi: "It was part of the design to have tiwi in both TSX [and] rust."

This file is the rule. A reviewer sends back a component that does not follow it. Where a rule here
and a file disagree, the file is wrong, unless it is listed under "Not converted yet" at the end.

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
    disabled: `text-tertiary`,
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
  is 304 elements instead of 1258, and its switch 29 ms instead of 38 (T190).
- **One utility per line** in the template, related ones grouped by a blank line. Variants come
  last, in a `${{ … }}` block.
- **Variants are `$` props.** A group (`size: { small: …, large: … }`) is set with `$size="small"`;
  a single class string (`selected: …`) is a boolean, `$selected`. Defaults are declared with
  `$defaultVariants`. A variant's key is a style word (`selected`, `disabled`, `compact`), not a
  predicate: it names the look, and the prop that drives it carries the predicate
  (`$selected={isSelected}`).
- **`Row` and `Column`** are what an arranging element starts from: `flex`, a direction and
  `min-w-0`, nothing else. A component extends them with what it adds, ``tiwi(Row)`items-center
  gap-2` ``; conflicting utilities resolve by intent. A plain `tiwi.view` is for an element that
  is not a flex container or that wants its content's minimum width.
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
- **No spreading.** `{...props}` and `{...rest}` are not written: a spread is an untyped hole in
  a component's interface. A helper that returns a set of host props for a behaviour (the
  pressable's role, name and activation) is one existing case; it is listed under "Not
  converted yet" until the owner has said whether it stays. The other is a menu's trigger: the
  menu hands its button its props as one object (`trigger={(t) => <Button {...t}>…}`), so a
  caller has no other way to write it; the check accepts that one spread, once, onto one element
  inside the function given as `trigger` or `title`, and nothing wider, while the menu's trigger
  interface is as it is.
- A component that wraps another one names its own props and maps them; it does not re-export
  the wrapped component's props.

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

- **The accessible name** is `label` in our components; the web's spelling would be `ariaLabel`.
  Ours is kept for now because nothing in our interface is the web's.
- **`Text`** has variants for size, tone and weight (`<Text $tone="secondary">`). By the rules
  above a file would declare its own text elements with `tiwi.text` instead. Kept for now.
- **Class order inside a template** is not enforced by a tool yet.
- **The pressable helper's spread** (see Props).
- **A menu's trigger props, spread** (see Props). Accepted by the check while the menu's trigger
  interface hands them over as one object. The proposal (T161's log): the menu gives its trigger
  through a context and a `useMenuTrigger()` hook, and the button reads it, so nothing is spread;
  the exception goes when the interface changes.

## Not converted yet

On 2026-12-18, measured: in `packages/components/src` 13 of 17 component files declare Tiwi
components (129 of them) and 54 elements are styled with a class string in JSX; in `apps/` 34 of
66 files use Tiwi, with 235 Tiwi components against 520 class strings in JSX; 2 of the 15 code
examples use Tiwi. Booleans are bare adjectives (`disabled`, `open`, `invalid`), several files
hold more than one component (`toggles.tsx`, `fields.tsx`, `menus.tsx`, `overlays.tsx`,
`layout.tsx`), and `Row` and `Column` take `$gap` and `$align`.

The conversion is task T161, in stages, each proven to change no picture; the audit and the plan
are in `docs/records/component-structure-audit.md`. The rules a machine can judge are checked in
the unit job (`packages/components/test/component-structure.test.mjs`), which lists the files not
converted yet; the list only shrinks. This section is removed when nothing is left.

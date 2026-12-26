# Inline runs in a text element (a proposal)

**State: built** in TSX (T169), and still described here. The Rust form is not.

A text element held one string before this. This note proposes how a text element holds a
sentence whose parts are styled differently, pressed (a link) or drawn (an icon), wrapping and
truncating as one paragraph. Localization depends on it (D95; `localization.md`, sections 3.3 and
6.5), and spec 13 lists rich text among the gaps.

The kit coordinator read it on 2026-12-18, and the
answers are folded in (hover, the focus ring, the Rust form). The questions left at the
end are the owner's.

## 1. What exists

**The path of text today.** The reconciler sends a `text` element whose children are all strings
and numbers as one prop, `text` (`packages/react/src/reconciler.ts`, `toWire`). Any other
children are created as nodes: strings become `raw` nodes (`["c", id, "raw", {text}]`), and a
`text` inside a `text` becomes a second `text` node. The core keeps them in its tree
(`crates/core/src/tree.rs`); the backend draws a `text` or `raw` node as one renderer text from
its own `text` prop and ignores its children (`crates/backend-rune/src/view.rs`). So
`<Hint>Press <Key>Return</Key></Hint>` draws an empty string today, and the `text` prop it sends
is the children joined (`"Press [object Object]"`), which nothing shows.

**What the renderer offers** (read at the pinned commit `94b58ee`):

| Need | In the renderer | Limits |
| --- | --- | --- |
| Styled runs | One text element with ranges (`rich`, `spans`): weight, size, colour, italic, monospace, underline colour, a padded rounded background; through a second call, letter spacing, a named family, OpenType features. Unset fields fall back to the element's. Ranges are UTF-8 byte offsets; overlapping ranges merge, the later winning. | No per-range opacity and no per-range line height (a larger run grows its own line). |
| Wrapping, truncation | `wrap`, `max_lines`, `truncate` work across ranges. The ellipsis takes the style of the range it cuts. | Inline boxes in the cut part are hidden from paint, hit-testing, focus and accessibility. |
| A pressable range | A link: a byte range with an id, a Tab stop of its own (Tab walks from link to link, then leaves the text), pressed by a click, Return or Space, a hand cursor, a paint per state (hover, pressed, keyboard focus: colour, a rounded background, a ring inset in it, an underline), drawn once per line when it wraps; an accessibility node of its own (role link, its words as its name, the union of its line boxes as its bounds). | The focus paint shows only for keyboard focus (what we want). No ring outside the glyphs: a ring is drawn inside a rounded box around each line (2 pt beyond the glyphs, 4 pt corners). No per-link disabled state (the whole text only). No hit-testing for ranges that are not links. |
| An inline icon | Two ways. `inline_icon` attaches an icon to the next word, from SVG markup, at a fixed size, centred on the word: unsuited. `inline(at, box, element)` lays any element out in the line like CSS's inline-block, before a byte offset, with no character, aligned on the baseline at a given distance from its top: this is the one to use, with our own icon element inside. | Copy skips it. It has its own accessibility node (our icon's role and label). |
| Selection and copy | `selectable` works with ranges and links; copy also writes HTML (bold, italic, code, links). | An inline element copies nothing. |

Nothing has to change in the renderer for the first version.

## 2. What a developer writes

**TSX.** A text element inside a text element is a run of the same paragraph, as in React Native;
it is never a box. The look of each run is a named Tiwi component, as for any element:

```tsx
const Hint = tiwi.text`
  text-xs
  text-secondary
`;
const Key = tiwi.text`
  font-semibold
  text-primary
`;

<Hint>Press <Key>Return</Key> to save, or <Link onPress={openHelp}>read the help</Link>. Tap <Icon icon={share} /> to share.</Hint>
```

- A paragraph may hold strings, numbers, text elements (runs, nested to any depth), icons and
  `Link`. Anything else (`view`, `input`, `scroll`, a list) inside a text element is an error at
  run time, named with the file and line of the element (development builds).
- `Link` is a library component (`packages/components/src/link.tsx`, design section 16: primary
  ink, underlined, no change under the pointer, the secondary ink while pressed). Underneath, any
  text element with `onPress` is a pressable run: a link component is only its look and its
  role.
- A text element with no text-element children is drawn as today; nothing changes for existing
  code.

**Rust (proposed, not built).** `tiwi!` declares the same named looks; a text element takes
children, strings or runs, as the React one does:

```rust
tiwi! {
    Hint = text "text-xs text-secondary"
    Key = text "font-semibold text-primary"
}

Hint::new()
    .child("Press ")
    .child(Key::new().child("Return"))
    .child(" to save, or ")
    .child(Link::new().on_press(open_help).child("read the help"))
    .child(". Tap ")
    .child(Icon::new(share))
    .child(" to share.")
```

It produces the same operations as the TSX. This is the unlocalized case: a sentence in Rust will
normally come from the localization macro over one string (D95; `localization.md`, section 4),
`t!("Press <Key>Return</Key> to save", Key = Key::new())`, which builds the same runs, named by
their tags as slots.

## 3. What a run may carry

A run inherits everything from the run or paragraph around it, as CSS's inherited properties do,
and overrides what its own classes set.

- **Allowed:** size (`text-*`), weight (`font-*`), colour (`text-<color>`), italic, monospace
  (`font-mono`), letter spacing (`tracking-*`), ligatures, tabular digits, underline (`underline`,
  `no-underline`, new classes in both resolvers), and for a pressable run the colour while
  pressed (`active:text-*`) and the keyboard focus ring
  (`focus-visible:ring-*`). No class sets a colour under the pointer: nothing changes on hover
  (D63), and the renderer could draw it for a link only.
- **Paragraph only:** alignment, truncation, line clamp, wrapping, selectability, line height.
  Set on a run, they are refused.
- **Refused:** everything that makes a box: sizes, padding, margins, gaps, positions, borders,
  corners, shadows, backgrounds, opacity, transforms, blur, motion. A run is a stretch of glyphs,
  not a box; a background behind words (an inline code chip) is a real need, but the renderer's
  is a fixed padded shape that does not follow our tokens, so it waits for a decision (question
  3).
- **How it is refused.** The class compiler sees one Tiwi component at a time and cannot know
  that `Key` will sit inside a sentence: the same component may be a paragraph elsewhere. So the
  refusal happens where the nesting is known: the core ignores the refused properties of a run
  and reports each, once per element, as a warning naming the property and the element's source
  (`kit: a run inside a text ignores padding (Settings.tsx:42, n12)`) on the app's standard
  error, which is a developer's terminal. A build-time check is possible for the
  common case, a sentence written in the same file as its looks (the style compiler sees both the
  JSX and the classes): a follow-up task. The warnings are also printed as `WARN` lines by the
  behaviour suite's app runner (`tests/lib/kitapp.py`), so an entry that triggers one cannot
  hide it in a log.

## 4. A pressable run (a link)

- **Under the pointer:** the hand; the look does not change (the owner's rule: nothing changes
  on hover). The secondary ink the design once named is a compare in the canvas entry (the knob
  `linkHover`), question 1.
- **Pointer:** a press on its glyphs presses it (the `press` event, with the run's own id); the
  rest of the paragraph stays transparent to input. The pointer is the hand over it. A run that
  wraps is one link on two lines: both parts press it, hover it and draw its focus.
- **Keyboard:** each pressable run is a Tab stop, in reading order, inside the paragraph's place
  in the window's Tab order. Return and Space press it (a link takes Return itself; the window's
  default button does not get it while a link has focus, as for a menu item).
- **Focus ring:** keyboard focus only (the owner, 2026-12-16: rings come from the keyboard), the
  one focus treatment's colour and width (`focus-visible:ring-2 ring-focus-ring`), drawn around
  each line of the run with 4 pt corners, 2 pt beyond the glyphs on each side and 1 pt above and
  below the line's glyph box (where the renderer draws a range's ring), not with our controls'
  zero offset: a ring flush with the glyphs would cut through descenders. Decided by the kit
  coordinator, 2026-12-18; the canvas entry shows it on one line and wrapped across two.
- **Accessibility:** the paragraph is one text node whose value is the whole sentence; each
  pressable run is a child node with role `link` (or the run's `role`), its words as its name
  (or its `label`), its id (`testID`), and press and focus actions. A screen reader reads the
  paragraph as one sentence and stops on the link.
- **Disabled:** a pressable run with `disabled` is drawn in its disabled look and is not pressable
  or focusable. The renderer has no per-link disabled state: the backend leaves the range out of
  the links (it then reads as plain words to assistive technology, which is how a disabled link
  reads on the web).
- **Known limits:** a paragraph that is italic cannot have an upright run (the renderer adds
  italic to a range, it does not remove it); a pressable run inside a pressable run is part of
  the outer one; template list rows do not take runs yet.

## 5. An inline icon

- **Size:** one em of the run it sits in (13 pt in 13 pt text). Its own box size, if any, is
  ignored inside a paragraph (`Icon` sets one from its control's context, which a sentence does
  not have).
- **Baseline:** centred on the capitals of its run (the middle of the interface font's cap
  height, 0.727 em for Inter), as the icon beside a label is in our controls; the line grows only if the
  icon is taller than the line.
- **Colour:** the colour of the run it sits in, so an icon inside a link takes the link's colour.
  (While the link is pressed, its pressed colour does not reach the icon: the renderer paints
  the icon as an element of its own. Recorded as a known difference.)
- **Accessibility:** an icon with a `label` is an image node with that name, and its label is part
  of the sentence the paragraph reads (the paragraph's accessible name is the sentence with the
  label in the icon's place); an icon without a label is decoration and is not read.
- Selection and copy skip it.

## 6. Wrapping, truncation, selection

The paragraph wraps as one text: runs break where words break, whatever their style. `truncate`
and `line-clamp-*` on the paragraph cut across runs; the ellipsis takes the style of the run it
cuts, and an icon or link after the cut is gone from paint, hit-testing, focus and accessibility.
`select-text` on the paragraph selects across runs; copy gives the words.

## 7. What the protocol and the core carry

**The protocol** does not change shape: runs are nodes (`text` inside `text`, `raw`, `icon`), as
React already creates them. Two things change in what the reconciler sends: a `text` with node
children carries no `text` prop (its children are its content), and a run may carry `slot`, a
name for its place in a message (section 8).

**The core** gains `paragraph.rs`: from a `text` node and the style it inherits, one renderer-
neutral `Paragraph`: the whole sentence as one string, its runs as byte ranges (each with its
node, its key, its resolved text look, whether it is pressed, its role and name), and its icons
(each at a byte offset, with its glyph, size, colour and label). Nested runs are flattened
(the innermost wins). The refused properties are dropped there, with the warnings. The backend
turns a `Paragraph` into the renderer's ranges, links and inline elements; nothing outside
`backend-rune` names them.

**Updates (D76).** A run is a node like any other: a commit that changes a word, a style or a
handler changes nodes under the paragraph, which marks the paragraph changed; the backend
rebuilds that one paragraph from its `Paragraph` in the frame that draws the batch. One commit
is one batch, applied whole before a frame (as now), so a frame never shows half a sentence.
A paragraph with no changed node is reused as before (the version of its subtree is unchanged).
The renderer reshapes only when the text or a property that moves glyphs changes; a colour-only
change (a hover, a theme) does not reshape.

## 8. For localization

What section 6.5 of the localization proposal needs: React renders each element of a sentence
once, with its style and handlers and an empty slot for its words, and the core fills the slots
with the current language's words in that language's order, with no React render.

This design allows it, and the core's side is **built** and tested in the core alone:

- A run may be named by a `slot` prop (the tag name the message uses: `key`, `link`, `icon`).
- The core can be given, for a paragraph, an **arrangement**: a sequence of words and slots, each
  slot naming a run and holding its own words (`Press {#key}Return{/key} to save` in French is
  `Appuyez sur`, slot `key` holding `Entrée`, `pour enregistrer`). With an arrangement, the core
  builds the paragraph's sentence from it: the words from the arrangement, in its order, and each
  slot's look, handlers, role and id from the run React rendered under that name. The words React
  sent are not used. Setting or changing an arrangement is a change to the paragraph inside the
  core; no event goes to the app.
- So a change of language is: the core formats each message, sets each paragraph's arrangement,
  and draws, between two frames. React renders nothing.

The core's unit tests (`crates/core/src/paragraph.rs`) cover an arrangement that translates the
words and keeps each slot's look and link, one that reorders two slots, one that leaves a slot
out (its run is not drawn), and one that names a slot no run was rendered for: its words are
drawn plainly in the look around them, nothing fails, and a warning names the slot.

What remains for the localization work: the `<Tr>` element that sends the message's id and
values and names the slots, the catalog and the formatter in the core, and putting a formatted
message into an arrangement. The fallback, if this proves awkward, is the one the proposal
names: only messages with elements re-render through React on a change of language.

## 9. Questions for the owner

1. **The link's look under the pointer.** Built with none, by the rule that nothing changes on
   hover; the canvas entry's knob `linkHover` shows the secondary ink the design once named
   beside it. The owner's to confirm.
2. **A background behind words** (inline code, a highlighted term). Refused in a run for now.
   What the renderer would need: its range background takes one horizontal padding and a corner
   radius per text element (`span_radius`), and draws 1 pt above and below the glyph box; a run's
   background from our tokens needs padding on each side and corners per range, which its padded
   box for chips (`span_box`) has but only on static ranges that cannot overlap a link. A small
   patch: per-range radius and vertical padding on the range background.

Follow-ups, not questions: the same-file build check for refused classes (section 3); runs in
template list rows.

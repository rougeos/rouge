// Types for the intrinsic elements. They replace React DOM's: there is no <div> here.
//
// Names are lower-case like React Native's core components in spirit, but short, because they are
// host primitives, not components: <view> (a box: a flex column unless a class says `flex`/`flex-row`),
// <text>, <input>, <scroll>, and <vlist> (a virtualised list; use <VirtualList> rather than this).
// <image> draws a picture; use <Image> (image.tsx) rather than this.
import type { Key, ReactNode, Ref } from "react";
import type { DecodedImage } from "./decodedImage.ts";
import type { DragEvent, DraggableSpec } from "./drag.ts";
import type { Password } from "./password.ts";
import type { RecoveryKey } from "./recoveryKey.ts";
import type { HostNode, KeyPress } from "./reconciler.ts";
import type { WindowProps } from "./window.tsx";

/** Text a host prop takes: a string, or a message value (@rouge-kit/intl, D217), which the
 *  reconciler makes a string where it is sent. */
export interface MessageText {
  readonly message: string;
  toString(): string;
}
export type HostText = string | MessageText;

/** The compiled form of `className`, produced at build time by @rouge-kit/style. */
export type CompiledStyle = Readonly<Record<string, unknown>>;

export type Role =
  | "button" | "checkbox" | "switch" | "list" | "listitem" | "heading" | "link" | "tab" | "tablist" | "tabpanel"
  | "textbox" | "status" | "dialog" | "window" | "toolbar" | "region" | "main" | "navigation" | "alert" | "separator" | "image"
  | "radio" | "option" | "listbox" | "group" | "none" | "radiogroup" | "slider" | "progressbar" | "menu" | "menuitem" | "tooltip"
  | "tree" | "treeitem" | "grid" | "row" | "columnheader" | "gridcell";

/** A property evaluated on the drawing thread every frame from a named shared value (Q74). */
export interface Binding {
  /** The bound property; `rotate` is in degrees, `x`, `y` and `blur` in points; `w` and `h`
   *  are the element's width and height in points, laid out again in the frame. */
  p: "opacity" | "x" | "y" | "scale" | "rotate" | "blur" | "w" | "h";
  /** Name of a shared value: a <scroll scrollValue="..."> offset or a drag's travel. */
  src: string;
  /** Input range of the source, output range of the property (clamped unless `extend`). */
  i: [number, number];
  o: [number, number];
  extend?: boolean;
}

/** What an element offers to a drag: one thing, in each form it has. */
export interface Offer {
  /** Absolute paths. */
  readonly files?: readonly string[];
  readonly text?: string;
}

/** What was let go over an element: files, or a text. A path that is not UTF-8 is a `Buffer`, as a
 *  launch gives it. */
export interface Dropped {
  readonly files?: readonly (string | Buffer)[];
  readonly text?: string;
}

export interface BaseProps {
  key?: Key | null;
  ref?: Ref<HostNode>;
  children?: ReactNode;
  /** Tailwind classes, compiled away at build time into `tw`. */
  className?: string;
  /** Inline style in our style properties (points), the same shape as compiled classes. */
  style?: CompiledStyle;
  /** Stable id for agents, tests and accessibility (the node's key in the inspect tree). */
  testID?: string;
  id?: string;
  role?: Role;
  /** The accessible name: short, what the element is. */
  "aria-label"?: HostText;
  /** The accessible description: a longer text that assistive technology offers after the name. */
  "aria-description"?: HostText;
  /** Assistive technology presses nothing inside and moves the focus to nothing inside: what it asks
   *  leaves all as it is, and this is said. For what only a key or a pointer may answer, as the
   *  system's question. The `accessibleActions` inside are not offered; a link in a text is not
   *  covered. Given from the element's first commit on. */
  assistiveRefusal?: AssistiveRefusal;
  /** `"mixed"`: neither on nor off (reported as mixed; selects `checked:` styles). */
  "aria-checked"?: boolean | "mixed";
  "aria-disabled"?: boolean;
  /** Leaves the element and everything inside it out of what assistive technology and agents are
   *  told: decoration, or a second copy of what another element says. It still draws. Nothing in
   *  it may take the keyboard's focus: a screen reader would land on nothing (the log names it). */
  "aria-hidden"?: boolean;
  /** A toggle button's state (reported as checked; selects `checked:` styles). */
  "aria-pressed"?: boolean;
  /** A popup or region this element controls is open (selects `open:` styles). */
  /** Absent for an element that does not expand; false when collapsed (reported as such). */
  "aria-expanded"?: boolean;
  /** Selected, in a list or a set of options (selects `selected:` styles). */
  "aria-selected"?: boolean;
  /** The value is not valid (selects `invalid:` styles). */
  "aria-invalid"?: boolean;
  /** A column header's sort order (reported to assistive technology); `none` or absent: not sorted by it. */
  "aria-sort"?: "ascending" | "descending" | "none";
  /** Several options or rows inside may be selected at once. */
  "aria-multiselectable"?: boolean;
  /** Draw this element and its contents as in a window that is not the active one (selects
   *  `inactive:` styles inside it), as a preview of an inactive window does. A real window
   *  needs nothing: the backend follows its activation. */
  inactive?: boolean;
  /** Draw this element and its contents in this appearance, whatever the window's (selects or
   *  leaves out `dark:` styles and the matching value of every colour inside it, in the popovers
   *  and menus opened from inside too; the innermost that says wins): content on a surface that
   *  is black in both appearances, or a light island in a dark window. Absent: the window's. */
  appearance?: "dark" | "light";
  /** Shown against the row (the nearest `group`) around it: `hover`, hidden at rest and shown
   *  while the pointer is over the row or the row is the selected one of a list focused from the
   *  keyboard (a sidebar row's disclosure chevron); `rest`, the other way round (what the
   *  revealed control takes the place of). Opacity only: it keeps its place and takes presses. */
  reveal?: "hover" | "rest";
  /** The kind of popup this element opens. */
  "aria-haspopup"?: boolean | "menu" | "listbox" | "dialog" | "tree" | "grid";
  /** The `testID` of the element inside that is the active one while this one has the focus: the
   *  highlighted row of a menu whose rows take no focus. A screen reader follows it. */
  "aria-activedescendant"?: string;
  /** A screen reader is told that this element has the focus, wherever the keyboard's is: the
   *  highlighted row of a submenu, whose keys come through the menu it opened from. One element of a
   *  window at a time. */
  readerFocus?: boolean;
  /** The item pointer or keyboard tracking is on, in a menu or list (selects `highlighted:` styles). */
  highlighted?: boolean;
  /** Arrow keys move focus among the focusable elements inside; Tab enters at the selected one. */
  focusGroup?: boolean;
  /** In a focus group, moving focus also presses the element focused (selection follows focus). */
  focusFollows?: boolean;
  /** The window's default action: Return presses it unless the focused control uses Return. */
  defaultAction?: boolean;
  /** The window's cancel action: Escape presses it unless a popup or the focused field uses Escape. */
  cancelAction?: boolean;
  /** Keys this element handles while it or a descendant has focus (`onKeyDown`); each does nothing else. */
  keys?: string[];
  onKeyDown?: (e: KeyDownEvent) => void;
  /** While this element has the focus: a key that neither it (`keys`), the default button nor anything
   *  else in the renderer took, before the window's commands hear it. True: used. */
  onUnusedKey?: (e: KeyPress) => boolean;
  /** Option (Alt) goes down or up while this element has the focus. For what shows something else while it is held (a menu's alternate). */
  onAltKey?: (isHeld: boolean) => void;
  /** Paint as if in these interaction states, whatever input does: previews and snapshots only. */
  forceState?: ("press" | "focus")[];
  /** The shortest time, in seconds, this element is drawn pressed: a click or a key press over
   *  sooner still shows. `onPress` runs when it always did. */
  pressHold?: number;
  disabled?: boolean;
  focusable?: boolean;
  /** Takes the keyboard focus as it appears when nothing in the window has it: a field (T353),
   *  or a focusable element such as a list, the panel a window starts in (T094). The first
   *  element of a change that asks takes it, never inside `ignoresAutoFocus`. */
  autoFocus?: boolean;
  /** Spring for layout and paint changes: [duration in s, bounce]. */
  spring?: [number, number];
  /** Animate layout changes (position and size) on a default spring. */
  layout?: boolean;
  /** Shared-element transition id: an element leaving and one arriving with the same id morph into each other. */
  matched?: string;
  bind?: Binding[];
  /** Drawn, and passed through by the pointer, the keyboard and assistive tools. */
  inert?: boolean;
  /** Drag this element; it springs back on release and publishes its travel as `value`. */
  drag?: { axis?: "x" | "y" | "xy"; value?: string; spring?: [number, number] };
  /** The user drags this element (docs/drags.md): the interface thread draws it where its
   *  constraints put it, in the frame of each pointer input, and the app, told that place
   *  (`onDrag`), places it there. A component starts from `Draggable` (@rouge-kit/components). */
  draggable?: DraggableSpec;
  /** With `draggable`: the press, each move and the release. */
  onDrag?: (e: DragEvent) => void;
  /** Publish the drawn rect so `native.rect(ref)` can read it synchronously. */
  measure?: boolean;
  /** Row index inside a <vlist> (set by <VirtualList>). */
  index?: number;
  /** `shift`, `cmd` (Command on macOS, Control elsewhere) and `alt`: the modifiers held for a
   *  press by the pointer; all false for a key or assistive technology. `count`: 2 for the
   *  second press of a double press by the pointer, 1 otherwise. */
  onPress?: (e: PressEvent) => void;
  onDoublePress?: (e: unknown) => void;
  /** Never called by a key or assistive technology: give the same action a shortcut, a button or a
   *  menu item too. The pointer was held still on the element for half a second and is still
   *  down; the press ends there, so `onPress` is not called when it lifts. A scroll or a move off
   *  the element calls neither, and a move of more than 4 pt inside it leaves an ordinary press.
   *  Of nested elements that listen, the innermost is called. */
  onLongPress?: (e: PressEvent) => void;
  /** What a person using assistive technology can do with the element beside pressing it: opening a
   *  list's row, which a press only selects. VoiceOver lists them under Actions. The pointer and the
   *  keyboard do not reach them, so give each another way too. None while the element is disabled. */
  accessibleActions?: readonly AccessibleAction[];
  /** A press only selects the element: a list's row. Assistive technology then hears whether it is
   *  selected (`aria-selected`), and is offered the press only while it is not, because the
   *  platforms ask to take an element out of a selection by pressing it. */
  pressSelects?: boolean;
  onFocus?: (e: FocusEvent) => void;
  onBlur?: (e: FocusEvent) => void;
  /** The focus entered this element or a descendant (true), or left them all (false): moved
   *  elsewhere in the window, or the focused descendant went away. A move between two
   *  descendants sends nothing, nor does the window losing the keyboard (the focus stays where it
   *  is in the window). The element does not become focusable. */
  onFocusWithin?: (isWithin: boolean) => void;
  onHoverChange?: (hovered: boolean) => void;
  onHoverIn?: () => void;
  onHoverOut?: () => void;
  /** A zoom asked for over this element: a pinch, or Control with the wheel. */
  onZoom?: (e: ZoomEvent) => void;
  /** PROTOTYPE (T973, docs/proposals/back-swipe.md): the ways a sideways stroke of two fingers over
   *  this element is told to it (`onBackSwipe`), when nothing under the pointer can scroll that way. */
  backSwipe?: "back" | "forward" | "both";
  onBackSwipe?: (e: BackSwipeEvent) => void;
  /** Drawn in the window's overlay layer, above the content, placed against an anchor
   *  (docs/overlays.md). */
  overlay?: OverlaySpec;
  /** An overlay asks to close: Escape, unless what is over it or the focused field uses that, and for a
   *  modal one a press outside it. Remove it to close it. */
  onDismiss?: () => void;
  /** What a drag that begins on the element carries out of its window: to another app's window.
   *  None while the element is disabled. */
  offer?: Offer | null;
  /** What of a drag from outside the window the element takes, told by `onDrop`. */
  takes?: readonly ("files" | "text")[];
  /** Something `takes` names was let go over the element. */
  onDrop?: (dropped: Dropped) => void;
  /** A drag from outside the window that the element would take (`takes`, with `onDrop`) came
   *  over it (`true`), or left it (`false`): it moved away, was dropped, was ended by Escape or ended
   *  elsewhere. To show that it would take it. Nothing is said of what is dragged before the drop. */
  onDragOver?: (isOver: boolean) => void;
  /** A drag that carries an `offer` began, here or on a row of the list. `offer` is exactly what
   *  it carries, `drag` numbers it. Called before any receiver can have it; only this app hears it. */
  onOfferStart?: (offer: Offer, drag: number) => void;
  /** The drag numbered `drag` ended: a receiver took what it carried (`true`), or it was canceled
   *  (`false`: Escape, let go where nothing takes it, refused, or its row or window went away). */
  onOfferEnd?: (isDropped: boolean, drag: number) => void;
  /** A secondary press (right-click, Control-click) over the element, at a point in the window. Of
   *  nested elements that listen, the innermost is called; a disabled one is passed over. The menu key
   *  and Shift F10 call it too, at the bottom of the focused element inside, where no `keys` claim
   *  `ContextMenu`. */
  onContextMenu?: (at: { x: number; y: number }) => void;
  /** A range control's value and bounds, for assistive technology (a slider's); `text` is what is
   *  said in place of the number, localized. */
  range?: { v: number; min: number; max: number; step?: number; text?: string };
  /** A range control's keys and assistive technology ask to change its value: arrows step by 1,
   *  Page keys by 10 (toward the end of the reading direction is up), Home and End go to a
   *  limit. The element becomes focusable, with the slider role unless it has another. */
  onAdjust?: (e: AdjustEvent) => void;
  /** The pointer pressed on the element, followed until it is released. */
  onTrack?: (e: TrackEvent) => void;
  /** Two fingers on a trackpad swiped sideways along the element: the stroke began over it, and is
   *  its until they lift (it then scrolls nothing). A mouse's wheel is none, and what coasts after
   *  the lift is told to no one. */
  onSwipe?: (e: SwipeEvent) => void;
  /** The pointer moved over the element, to a point in the window (window points). */
  onPointerMove?: (at: { x: number; y: number }) => void;
  /** In a window opened without its title bar (`titleBar: "hidden"`, docs/protocol.md, "The
   *  window's title bar"): pressing and dragging this element moves the window, as a title bar
   *  does (an app's own bar); the controls and fields inside it keep their presses, and a double
   *  press does what the platform does on a title bar. Elsewhere it does nothing. */
  movesWindow?: boolean;
  /** With `onTrack`: the press of what is in the element becomes the element's once the pointer
   *  has travelled along this axis, and the inner element then hears no press: a sweep that begins
   *  on a list's row. An element that drags out by itself (`offer`) keeps its press. */
  claimsDrag?: "x" | "y";
  /** In a shell surface whose pointer is by regions (`<ShellSurface pointer="regions">`): this
   *  element's box takes presses and hovering; elsewhere they go through to what is under the
   *  surface (a bar taller than it draws). Elsewhere it does nothing. */
  takesPointer?: boolean;
  /** This view is a panel beside the work, such as Quick Look: a press anywhere on it stops there
   *  and never reaches what lies under it, and the keyboard focus stays where it was, also when a
   *  control in it that takes no focus (`focusable={false}`) is pressed. A field in it still takes
   *  the focus when pressed. It does not place the view, draw it above others, handle Escape or
   *  close it, and it is not modal: the rest of the window stays usable. */
  isFloatingPanel?: boolean;
  /** An element inside this one, at any depth, that asks for the focus at start (`autoFocus`: a
   *  field, a list) does not take it as it appears: for a preview of an app's screen (the
   *  canvas's stage).
   *  A press on the field takes the focus as everywhere. Tab moves it as everywhere. A focus
   *  the app asks for (`native.focus`) is given as everywhere. A dialog's own focus as it
   *  opens is given as everywhere. */
  ignoresAutoFocus?: boolean;
  /** In a window opened without its title bar: the window's own controls (macOS's three
   *  buttons) go here, the first one's start edge at `start` and their vertical center at
   *  `center`, in window points from the window's top and start edge. The element is as wide as
   *  they are, and takes no room when the window has none over its content (a title bar of the
   *  platform's, full screen, a platform where the request changes nothing). */
  windowControls?: { start: number; center: number };
  /** The element takes room only while the window has controls of its own over its content, so
   *  that where it has none (full screen, the platform's title bar) an app sees its window's title
   *  centered. The components' `WindowTitleRow` says it for the room that balances the controls;
   *  an app does not. */
  needsWindowControls?: boolean;
  /** In a window opened without its title bar: the window's corners are this round, in points,
   *  where the platform rounds and shades the window for the app. Elsewhere it does nothing. */
  windowRadius?: number;
  /** This element's background is the material of its window or shell surface: where the platform
   *  blurs what is behind it, it is asked to do so behind this element, and `translucent:` styles
   *  apply (so a translucent tint is painted only where the blur is). In a shell surface it has
   *  continuous corners of one radius, at most 32. Elsewhere it does nothing. */
  isWindowMaterial?: boolean;
  /** This element is the window's content, inside its bar and insets: what a `<Window>`'s
   *  `initialContentSize` is the size of. The components' `WindowFrame` and `WindowContent` say it
   *  in an app's own window; of one inside another, the inner counts. With none, the content is
   *  the whole window. */
  isWindowContent?: boolean;
  /** This element is what a window takes its height from, when its `<Window size>` says
   *  `height: "content"`: it is laid out at its own height. The components' `WindowFit` says it. */
  isWindowFit?: boolean;
  /** The room that one is given, around it: what the window draws outside it is added to its height. */
  isWindowFitRoom?: boolean;
  /** A press on it destroys something: the press that brings its window forward does nothing on
   *  it or inside it. The library's buttons and `Pressable` take `isDestructive` and set this. */
  isDestructive?: boolean;
}

/** A range control asked to change its value (protocol event `adjust`): exactly one field is set. */
export interface AdjustEvent {
  /** A number of the control's steps, negative toward the minimum. */
  step?: number;
  /** Home (`min`) or End (`max`). */
  limit?: "min" | "max";
  /** A value assistive technology set. */
  value?: number;
}

/** A sideways stroke of two fingers along an element (protocol event `swipe`). */
export interface SwipeEvent {
  phase: "down" | "move" | "up";
  /** The fingers' travel since the stroke began, in window points, rightward. */
  dx: number;
  /** The element's width. */
  w: number;
}

/** A pointer press followed until release (protocol event `track`), in the element's own points. */
export interface TrackEvent {
  phase: "down" | "move" | "up";
  /** From the element's start edge (the left, or the right in a right-to-left layout) and its top. */
  x: number;
  y: number;
  /** The element's size. */
  w: number;
  h: number;
  /** The pointer's travel since the press, in window points (toward the end edge for `dx`, as
   *  `x`), whatever the element does meanwhile: an element that moves under its own drag (a
   *  window by its title bar) goes to its place at the press plus the travel. */
  dx: number;
  dy: number;
  /** The modifiers held now, as {@link PressEvent}'s. */
  shift: boolean;
  cmd: boolean;
  /** On `down` and `up`: the press is the one that brought its window forward
   *  ({@link PressEvent.isActivating}). */
  isActivating: boolean;
  /** On `up`: the gesture was taken away (Escape, focus lost); put back what it moved. */
  canceled: boolean;
}

/** Where an overlay goes and how it behaves (docs/overlays.md). */
export interface OverlaySpec {
  /** The key (`testID`) of the element it is placed against. */
  anchor?: string;
  /** Or a point in the window, in points. */
  at?: [number, number];
  /** Default: bottom. `start` and `end` follow the reading direction. */
  side?: "top" | "bottom" | "start" | "end";
  /** Default: start. */
  align?: "start" | "center" | "end";
  /** Distance from the anchor, in points. */
  gap?: number;
  /** Distance kept from the window's edges (default 8). */
  margin?: number;
  /** At most as long as the room on its side; a long list inside scrolls. */
  fit?: boolean;
  /** The key (`testID`) of an element it stays inside, by `margin`, instead of the window: with
   *  `fit`, no longer than that either. It follows that element in the same frame. */
  within?: string;
  /** Focus moves inside and stays; what is below is inert; outside presses and Escape dismiss. */
  modal?: boolean;
  /** With `modal`: whether a press outside dismisses (default true). */
  outside?: boolean;
  /** Focus goes back to the anchor when it closes (default true). */
  restore?: boolean;
  /** The key of the control that opened it, where that is not its anchor: focus goes back to it. */
  opener?: string;
  /** Pointer and keyboard pass through it (a tooltip). */
  passive?: boolean;
}

/** PROTOTYPE (T973): a sideways stroke of two fingers (protocol event `back_swipe`). */
export interface BackSwipeEvent {
  /** `end`: the fingers lifted. `cancel`: the system took the stroke away. */
  phase: "begin" | "move" | "end" | "cancel";
  /** How far it has moved, in points, right and down: right is back. */
  x: number;
  y: number;
  /** How fast it moved right as the fingers lifted, in points a second. */
  speed: number;
}

/** A zoom step (protocol event `zoom`). */
export interface ZoomEvent {
  /** Multiplies the current zoom: above 1 zooms in. */
  scale: number;
  /** Where, in the element's own points. */
  x: number;
  y: number;
  /** A pinch begins, changes and ends; a wheel step is a lone `change`. */
  phase: "begin" | "change" | "end";
  /** It came from a wheel (Control with the wheel), not a pinch. */
  wheel: boolean;
}

/** What is said where assistive technology is refused (`assistiveRefusal`). */
export interface AssistiveRefusal {
  /** While the window or the shell surface has the keyboard: which key does it. */
  readonly withKeyboard: HostText;
  /** While it has not, and its keys go elsewhere. */
  readonly without: HostText;
}

/** An action of an element for assistive technology (`accessibleActions`). */
export interface AccessibleAction {
  /** What it does, as it is read out: "Open". */
  readonly name: HostText;
  /** It is not to be had now, and is not offered. In a list's row this may depend on a field. */
  readonly isDisabled?: boolean;
  readonly onInvoke: () => void;
}

/** A press: by the pointer, a key (Space, Return) or assistive technology; or a press the pointer
 *  holds (`onLongPress`). */
export interface PressEvent {
  type: "press";
  target: HostNode;
  shift: boolean;
  /** The platform's shortcut modifier: Command on macOS, Control elsewhere. */
  cmd: boolean;
  alt: boolean;
  /** The press's place in a run of quick presses by the pointer: 2 for the second press of a
   *  double press, 3 for a triple; 1 for a single press, a key or assistive technology. */
  count: number;
  /** An arrow key, Home or End moved to this element in a group whose choice follows the focus (tabs,
   *  radio buttons). `false` for the pointer, Return, Space and assistive technology. */
  isByArrow: boolean;
  /** The pointer's press that brought its window forward. It acts as any other, except on text
   *  and on what is marked destructive; `false` for a touch, a key or assistive technology, and
   *  on a shell surface. */
  isActivating: boolean;
}

/** The element got the focus (`onFocus`) or lost it (`onBlur`). */
export interface FocusEvent {
  readonly type: "focus" | "blur";
  readonly target: HostNode;
  /** The focus came by the keyboard, the one a ring is drawn for. False for a pointer's, and in
   *  `onBlur`. */
  readonly isFromKeyboard: boolean;
}

/** A key named in `keys`, pressed while the element or a descendant had focus. */
export interface KeyDownEvent {
  key: string;
  shift: boolean;
  /** The platform's shortcut modifier: Command on macOS, Control elsewhere. */
  cmd: boolean;
  alt: boolean;
  ctrl: boolean;
  /** The key was held down and came again by itself. */
  repeat: boolean;
  target: HostNode;
}

/** What an <icon> draws: path data on a square grid (SVG path syntax). */
export interface Glyph {
  /** The grid's size in units. Default 24. */
  v?: number;
  /** The outline, stroked with round caps and joins. Empty: the drawing is only filled, and `f`
   *  is drawn whether `filled` is set or not. */
  o: string;
  /** The filled twin, fill only (non-zero winding), when there is one. */
  f?: string;
  /** Parts filled under the drawing in the same color, faint: what is not lit. */
  faint?: string;
}

export interface IconProps extends BaseProps {
  glyph: Glyph;
  /** The outline's stroke width in grid units. Default 2. */
  stroke?: number;
  /** Draw the filled twin, when the glyph has one. */
  filled?: boolean;
}

/** A field's caret, or its selection: offsets into its text as JavaScript indexes it (UTF-16 code
 *  units), `start` never after `end`; equal for a caret. */
export interface TextSelection {
  readonly start: number;
  readonly end: number;
}

/** What is at the top of a multi-line field's text: the line that holds offset `at` (as a
 *  selection's), `into` of the line's height above the field's top edge (negative: that much room
 *  above it). It says the place in the text, so it holds at another width or text size. */
export interface TextTop {
  readonly at: number;
  readonly into: number;
}

/** Where a field's caret is, in its text and in the window (`native.caret`). */
export interface TextCaret extends TextSelection {
  /** The caret's line, `[x, y, width, height]` in the window's points, as last drawn. With a
   *  selection, the end that moves with Shift and an arrow. A caret scrolled out of the field keeps
   *  its true place, outside the field's own. `null` until a frame has drawn the field, and always for
   *  a field in a popup that is drawn in a surface of its own: open such a panel at the field's
   *  side instead. */
  readonly rect: readonly [number, number, number, number] | null;
}

export interface InputProps extends BaseProps {
  value?: string;
  defaultValue?: string;
  placeholder?: HostText;
  secure?: boolean;
  /** A field with a `password` draws its letters in the place of dots, and keeps all else that keeps
   *  them to itself: nothing is copied, told or spelled. On any other field it is refused. */
  revealed?: boolean;
  /** The field asks for this password (`usePassword`), which the app never has: no `onChangeText`,
   *  and an `onSubmit` with an empty text. It is secure and of one line, whatever else it is given,
   *  and takes no `value`. One field for one password, and for good: it keeps the first one it is given, so
   *  a field for another password, or an ordinary one in its place, is another element, with a `key` of
   *  its own. */
  password?: Password;
  multiline?: boolean;
  /** A multi-line field whose text is a document: its first line is drawn as the title, and the value
   *  carries its lists as marks at a line's start, two spaces before them for each level: `- `, `1. `,
   *  `- [ ] ` and `- [x] `. The field draws them, and typing one starts a list. A backslash before what
   *  looks like a mark says that it is text. The value is this field's own to read: it looks like
   *  Markdown and is not, so give it to no Markdown reader. Every offset (`initialSelection`,
   *  `onSelectionChange`) is the value's. */
  document?: boolean;
  /** A multi-line field where Return submits and Shift+Return or Option+Return starts a new line. */
  returnSubmits?: boolean;
  /** A multi-line field where Tab types a tab, as in a document, and Control-Tab goes on to the next
   *  control (Shift-Tab or Shift-Control-Tab to the one before). A person cannot guess that, so say
   *  it in `aria-description`. Nothing in a one-line or a secure field. */
  insertsTab?: boolean;
  /** What the field does with misspelled words, with the platform's spell checker: nothing
   *  (`off`, the default here), mark them (`check`), or also correct a typing slip when the
   *  correction is near certain (`correct`; until that rule exists it marks as `check` does). A
   *  secure field does nothing, whatever it is given. */
  spelling?: "off" | "check" | "correct";
  /** A part of the text the field selects before it first takes the focus: offsets into the
   *  string as JavaScript indexes it (UTF-16 code units, as `lastIndexOf` gives them), clamped to
   *  the text and widened to whole characters as a person sees them. Spent at that first focus:
   *  focus by code, Tab or `autoFocus` shows it, a click places its own caret, and nothing later
   *  (a render, a new object, a new value) sets it again. */
  initialSelection?: TextSelection;
  /** Where a multi-line field shows from when it is built, before its first frame is drawn. Read
   *  then only: `native.scrollTo` moves it later. `{ line }` is a place in its text, as
   *  `onTextTopChange` tells it. */
  initialScroll?: ScrollPlace | { readonly line: TextTop };
  /** What is at the top of a multi-line field's text changed, as it scrolled or was laid out anew;
   *  `undefined` where it is not scrolled at all. At most once a frame, never for the first frame,
   *  and never for a secure field. */
  onTextTopChange?: (top: TextTop | undefined) => void;
  /** The caret moved or the selection changed, however it did: typing, a key, a press, undo, a
   *  text the app gave. At most once a frame, after the `onChangeText` of the same edit; never for
   *  a secure field. What it gives, `initialSelection` takes back. */
  onSelectionChange?: (selection: TextSelection) => void;
  /** A multi-line field scrolled its text. */
  onScroll?: (pos: { x: number; y: number }) => void;
  onChangeText?: (text: string) => void;
  onChange?: (e: { target: { value: string } }) => void;
  onSubmit?: (text: string) => void;
}

/** A place in a list or scroll area: its start, its end (left and right for an area that scrolls
 *  sideways only, top and bottom for any other), a template list's row by its record's
 *  key (centred unless already in view), that row brought into view by the smallest move
 *  (`visible`: none if it is already fully visible; the keyboard moving a selection), that row
 *  as the first in view (`top`: a section's header), clear of the list's whole `scroll-fade`, or
 *  with its top `inset` points below the list's edge, or so many points from its start (`offset`:
 *  a document shown where the person left it): a number along the way it scrolls, or the
 *  `{ x, y }` that `onScroll` gave. Near its end, a list goes as far as it scrolls. A key that no
 *  item has moves nothing. */
export type ScrollPlace =
  | "start" | "end" | { row: string } | { visible: string } | { top: string; inset?: number }
  | { offset: number | { x: number; y: number } };

/** Where what has the keyboard's focus is (`native.focusPlace`): `[x, y, width, height]` in window
 *  points of all of it, and of what the areas it scrolls in leave in view. */
export interface FocusPlace {
  readonly rect: readonly [number, number, number, number];
  readonly visible: readonly [number, number, number, number];
}

/** What a zoomable area is zoomed to: all of its content in view, or points of the area for one of
 *  the content's. */
export type Zoom = "fit" | number;

/** A `Zoom`, or all of the content's width in view, for a column that is read downward. A type of
 *  its own, so that code that knows the two others still holds. */
export type ZoomOrWidth = Zoom | "fit-width";

/** The `zoomable` prop of a scroll area (docs/protocol.md). Its content is laid out once, at `size`. */
export interface Zoomable {
  readonly size: readonly [width: number, height: number];
  readonly zoom: ZoomOrWidth;
  readonly min: number;
  readonly max: number;
  readonly inset: number;
  readonly starts: "center" | "top";
  readonly place?: { readonly zoom: ZoomOrWidth; readonly center: readonly [x: number, y: number] };
  /** Where each part of the content begins, down it, and where one after the last would: a new size
   *  keeps what is at the top of the view. */
  readonly parts?: readonly number[];
  /** `onZoomMoved` is told. */
  readonly moves?: boolean;
}

/** What a zoomable area shows, at rest. Places are the content's own points. */
export interface ZoomShown {
  readonly zoom: ZoomOrWidth;
  readonly scale: number;
  readonly visible: readonly [x: number, y: number, width: number, height: number];
  readonly center: readonly [x: number, y: number];
}

/** Where a zoomable area is going, or stands (`native.zoom`). */
export interface ZoomTarget {
  readonly zoom: ZoomOrWidth;
  readonly scale: number;
  readonly fit: number;
  readonly fitWidth: number;
  readonly commands: number;
}

export interface ScrollProps extends BaseProps {
  /** Scrolls horizontally; with `vertical` too, both ways (alone, a scroll area scrolls vertically). */
  horizontal?: boolean;
  /** With `horizontal`: scrolls both ways. */
  vertical?: boolean;
  /** How a trackpad gesture moves a scroll area that scrolls both ways: along its dominant axis
   *  only (`"locked"`, the default, as lists and tables want), or along both at once, following
   *  the fingers in any direction (`"free"`: a canvas, a map, a large image). A mouse wheel and
   *  the keyboard are the same either way. */
  panning?: "locked" | "free";
  /** It zooms and pans what is in it: the library's `ZoomView`. */
  zoomable?: Zoomable;
  /** A `zoomable` area came to rest and shows something else than last told. */
  onZoomSettled?: (shown: ZoomShown) => void;
  /** What a `zoomable` area with `moves` has in view while it moves, at most once a frame. */
  onZoomMoved?: (visible: ZoomShown["visible"]) => void;
  /** Where it shows from when it is built, before its first frame is drawn. Without it, one built
   *  under the `testID` another just had starts where that one was left (docs/lists.md). */
  initialScroll?: ScrollPlace;

  /** `false`: no scroll bar. Every scrolling element draws the theme's overlay scroll bar by default. */
  scrollBar?: boolean;
  /** Publish the vertical offset as a shared value for `bind`. */
  scrollValue?: string;
  /** Ends shown by strips this many points high, as a long menu's: no bounce and nothing passed
   *  on; under a strip at an end with more, nothing is drawn; a row brought into view stops clear
   *  of them; and the points hidden at each end are the shared values `<scrollValue>.above` and
   *  `.below`. */
  endStrips?: number;
  /** It scrolled: how far its content is from its start, each way. `initialScroll` takes it back as
   *  `{ offset: pos }`. */
  onScroll?: (pos: { x: number; y: number }) => void;
}

export interface VListProps extends BaseProps {
  count: number;
  estimate: number;
  /** Where it shows from when it is built, before its first frame is drawn (`start` or `end`). */
  initialScroll?: ScrollPlace;
  /** `false`: no scroll bar. */
  scrollBar?: boolean;
  onRange?: (first: number, last: number) => void;
  /** A frame is waiting for these rows (`last` exclusive): render them now. Falls back to `onRange`. */
  onRows?: (first: number, last: number) => void;
}

/** A list whose rows the core builds from a template; use <TemplateList> rather than this. */
export interface TListProps extends BaseProps {
  template: object;
  keyField?: string;
  countedField?: string;
  /** The record fields by which rows are dragged into another order (TemplateList's `reorder`). */
  reorder?: { readonly block: string; readonly group: string; readonly movable: string };
  onReorder?: (key: string, before: string | null) => void;
  items: readonly unknown[];
  estimate: number;
  itemWidth?: number;
  keptKey?: string;
  /** Where it shows from when it is built, before its first frame is drawn: its start, its end,
   *  or a row by key (centred). */
  initialScroll?: ScrollPlace;
  /** Follows its end (a conversation, a log): opens there, and while at the end, records added
   *  there are drawn in view in their first frame; scrolled away, it stays put. */
  followEnd?: boolean;
  /** `false`: no scroll bar. */
  scrollBar?: boolean;
  onRange?: (first: number, last: number, columns: number) => void;
  onRowAction?: (key: string, action: number, mods: { shift: boolean; cmd: boolean; alt: boolean; count: number; isActivating: boolean }, at?: { x: number; y: number }) => void;
}

/** A picture another producer draws and replaces over time (a web view's page): `source` names it. */
export interface SurfaceProps extends BaseProps {
  source: string;
}

/** A terminal's screen: the grid of the terminal open under the name `source` (docs/terminal.md). */
export interface TerminalElementProps extends BaseProps {
  source: string;
  /** In points (docs/terminal.md, "Text size"). */
  textSize?: number;
}

/** A moving picture drawn on the GPU by one of the framework's built-in scenes (a lock screen's or
 *  a wallpaper's background), chosen by name with numbers by name; each scene documents the
 *  numbers it reads (docs/scenes.md). It takes no input; where there is no GPU it draws a still
 *  picture of itself. */
export interface SceneProps extends BaseProps {
  scene: string;
  params?: Readonly<Record<string, number>>;
  /** The id (`testID`) of another element whose shape the scene takes: the gold draws around it
   *  (docs/scenes.md). */
  shape?: string;
}

/** A surface of an app with no window, attached to the display (shellSurface.tsx): only at the
 *  top of the tree. `shell` is its place, on the wire as docs/protocol.md gives it. */
export interface ShellSurfaceElementProps extends BaseProps {
  shell: {
    name: string;
    level: string;
    edge?: string;
    align?: string;
    offset?: number;
    reserves?: boolean;
    keyboard?: string;
    pointer?: string;
    display?: string;
  };
}

/** A window of the app (window.tsx): at the top of the tree. `window` is what the app says of it, as
 *  `<Window>` has it. */
export interface WindowElementProps extends BaseProps {
  window?: Partial<Pick<WindowProps, "id" | "title" | "isClosable" | "isMinimizable" | "isLoading" | "initialSize" | "size" | "shouldAnimateResize" | "initialContentSize" | "minSize" | "parent" | "isModal" | "isRestorable" | "isHiddenFromCaptures">>;
}

/** A picture fitted to its box (image.tsx): `image` on the wire as docs/protocol.md gives it,
 *  its bytes already replaced by their number. */
/** Why a picture cannot be drawn (docs/images.md). */
export type ImageErrorKind = "notFound" | "unreadable" | "unsupported" | "corrupt" | "tooLarge";

export interface ImageElementProps extends BaseProps {
  image: {
    source: { path: string } | { bytes: Uint8Array } | { pixels: DecodedImage };
    fit?: string;
    align?: string;
  };
  onLoad?: (e: { width: number; height: number }) => void;
  onLoadFailed?: (e: { kind: ImageErrorKind; detail: string }) => void;
}

/** A text element. A text element inside another is a run of the same paragraph, not a box
 *  (docs/proposals/inline-text.md): it may carry text styles and handlers, and `slot`. */
export interface TextProps extends BaseProps {
  /** Draws this recovery key, which the app does not have, in the place of children (T1984). Use
   *  `RecoveryKeyText`. */
  recoveryKey?: RecoveryKey;
  /** The run's name for its place in a message: a translated arrangement of the paragraph gives
   *  this run its words by this name. */
  slot?: string;
}

export interface Intrinsics {
  surface: SurfaceProps;
  terminal: TerminalElementProps;
  scene: SceneProps;
  shell_surface: ShellSurfaceElementProps;
  window: WindowElementProps;
  image: ImageElementProps;
  /** `slot`: which part of its list a child of a <tlist> is (TemplateList's lift). */
  view: BaseProps & { slot?: string };
  text: TextProps;
  input: InputProps;
  scroll: ScrollProps;
  vlist: VListProps;
  icon: IconProps;
  tlist: TListProps;
}

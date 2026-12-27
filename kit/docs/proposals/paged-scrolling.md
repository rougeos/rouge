# A scroll area that moves by pages (T1605)

Status: the shape is agreed with the coordinator (2026-12-26). Nothing is built yet. The lift's
numbers wait for the owner's word in T629.

The owner, 2026-12-26, in T629: "Is paginated scrolling a standard property of the core scrollview
that we offer? If not, it should."

It is not offered today. This is the shape proposed for it.

## 1. In short

- One new prop on `<scroll>`: `stops`. It says where the area comes to rest: at pages, or at chosen
  items. Without it nothing changes.
- With pages, a stroke goes one page at most, and a weak one comes back.
- `onStop` tells the app which stop was chosen, and again when the area is at rest there.
- An app has nothing to tune. Every paged area answers the fingers the same way.

```tsx
// Pages: a grid of apps, with its dots.
<scroll horizontal stops="pages" onStop={stop => setPage(stop.index)}>…</scroll>

// Items: a row of cards that never rests with one cut at its start.
<scroll horizontal stops="items">
  {cards.map(c => <Card key={c.id} stop="start" … />)}
</scroll>

// One picture at a time, in the middle.
<scroll horizontal stops="items" perStroke="one">
  {pictures.map(p => <Picture key={p.id} stop="center" … />)}
</scroll>
```

## 2. The props

| Where | Prop | Values | Without it |
| --- | --- | --- | --- |
| `<scroll>` | `stops` | `"pages"`: every length of the area, and the end. `"items"`: where a marked item has its place. | Rests anywhere, as today |
| `<scroll>` | `perStroke` | `"one"`: the next stop at most. `"any"`: as far as the glide goes, to the stop nearest to its end. | `"one"` for pages, `"any"` for items |
| `<scroll>` | `onStop` | `(stop: { index, count, isAtRest }) => void` | |
| Any element in it | `stop` | `"start"`, `"center"` or `"end"`: the place in the area where this item rests | Not a stop |
| `ScrollPlace` | `{ stop: number }` | A place for `initialScroll` and `native.show` | |

- **Across and down.** The stops lie along the way the area scrolls: sideways with `horizontal`, down
  without it. An area that scrolls both ways takes no `stops`; the types refuse it.
- **A page** is the area's length, less its own padding. Pages with a gap between them are items: each
  as long as the area, with `stop="start"`.
- **Items may be at any depth,** and of any length. A long item, longer than the area, can be scrolled
  within, and the area stops at its two ends.
- **The area always rests at a stop.** "Only when one is near" is left out until an app needs it.
- **`index` counts from the start,** so it counts from the right in a right-to-left language.

In Rust the names are the same: `.stops(Stops::Pages)`, `.per_stroke(PerStroke::One)`, `.stop(Stop::Center)`,
`.on_stop(…)`.

## 3. What a stroke does

**While the fingers are down** the content follows them point for point, as today. With
`perStroke="one"` it resists past the next stop, as it does past the end of the content.

**At the lift** the area adds what the speed is worth to the way the fingers have gone:

- More than half a page: it goes to the next stop.
- Less: it comes back.
- A stroke that turns back before the lift counts for where it was going at the lift.

It counts from the stop where the stroke began, not from where the fingers lifted, so a hard stroke
never goes two pages. A second stroke that catches the area on its way counts from the stop it was
going to, so two quick strokes go two pages along.

**The numbers follow T629.** Its second iteration has half a page at 450 points, and the speed at the
lift counts for 0.25 s. They were tried there on one width only, 900 points. On a wider area half a
page may be too far to drag, so I would never ask for more than 450 points. That has to be felt on a
wide area and a narrow one before it is settled.

**If the owner's answer changes the numbers,** only the numbers change, not the rule. They live in
`kit/design/theme.css`, beside `--motion-follow`: the longest way for half a page, and the time the speed
counts for. The scroll area and the compositor's desktops each keep a copy in their code, and a test
holds the copies equal to that file, as one does for a window's outline today.

**With `perStroke="any"`** the area glides as today, and its end is moved to the nearest stop.

**A finger on a touch screen** follows the same rules.

**A stroke belongs to one area,** as today. A paged area that is at its last page gives the next stroke
to the area around it.

## 4. The wheel, the keys and the screen reader

| Input | Pages | Items |
| --- | --- | --- |
| A wheel's click along the way it scrolls | One page, from the page it is going to | The next stop |
| A wheel with fine steps | Adds them up to a click first | The same |
| Page Down, Page Up | One page | As many items as fit in the area |
| Space, Shift-Space (an area that scrolls down) | As Page Down, Page Up | The same |
| The arrow keys along the way it scrolls | One page | The next stop |
| Home, End | The first, the last | The same |
| Tab, or an arrow in a grid, to something out of view | Goes to its page | Goes to the stop that shows it |

- A plain wheel over an area that scrolls sideways goes on to the area around it, as today. With Shift
  it turns the pages. Sideways pages under an up-and-down wheel are the complaint heard most about
  GNOME's app grid ([app-grid.md](../../design/app-grid.md)). A mouse then needs the dots or the keys.
- With Tab, the page turns with the focus. The focus ring goes with its item and is never cut while the
  page turns, except where the item itself is still outside the area. This is a check of the build.
- The keys work where they work today: with the focus in the area, when nothing in it takes the key. A
  grid or a list keeps its arrows.
- **A screen reader** on macOS has "scroll by a page" as an action today, and it goes to the next stop.
  On Linux it has no such action; moving the reader to an item brings its page into view.
- After the reader's own action turns a page, it says "Page 2 of 5". Whether our areas can say this on
  both systems is not known yet.
- Everything on the other pages stays in the reader's tree, as what is scrolled away does today.

**With Reduce Motion** a stroke still follows the fingers and settles as usual, as the glide does (T469:
"the glide is the person's own gesture"). A key, a wheel's click and a command arrive at once.

## 5. What the app is told

`onStop` is called when the stop changes:

1. when it is chosen: at the lift, the key or the click, with `isAtRest: false`. The dots change here,
   so they answer at once.
2. when the area is at rest there, with `isAtRest: true`. Heavy work belongs here.

It is also called once when the area is first laid out, and when the number of stops changes. An area
that changes size stays at its stop.

The app goes to a page with `native.show(area, { stop: 3 })`, and opens at one with
`initialScroll={{ stop: 3 }}`. So the page can be kept in the app's database and come back with the
window. `show` is at once today; going there with the page's own motion needs one new option,
`{ isAnimated: true }`, and the dots want it.

## 6. What others do

| System | How it is asked for | How far a stroke goes |
| --- | --- | --- |
| UIKit | `isPagingEnabled` on the scroll view: stops "on multiples of the scroll view's bounds" [1] | The page does not say |
| SwiftUI | `.paging`, or `.viewAligned` for items [2] | `viewAligned` takes a limit: `never`, `always`, `alwaysByOne`, `alwaysByFew` [3] |
| CSS | `scroll-snap-type` on the area, `scroll-snap-align` on the items | Any number; `scroll-snap-stop: always` on an item stops it there [4] |
| libadwaita | A widget of its own, `AdwCarousel` | More than one page only with `allow-long-swipes` [5] |

All four keep pages or items apart from ordinary scrolling, and three have a setting for how far one
stroke goes. The shape here is SwiftUI's two kinds with CSS's marks on the items.

**Not chosen:**

- A component of its own, as libadwaita has. The owner asked for a property of the scroll area, and a
  component would have to repeat the scroll bar, the edges and the keys.
- Style classes, as CSS has. How an area answers a hand is behavior, and ours are props (`panning`).
- A prop for the distance or the speed. Then every app would feel different.

## 7. What it takes to build

Our renderer already snaps to marked items, with a glide, after a resize, by key and by wheel. I read
this in its code and have not run it. Four things are missing, and they are changes on our fork:

1. Stops that are not elements: pages by length.
2. The lift's rule. Today any lift faster than 40 points a second goes on to the next stop, so a weak
   stroke does not come back. It also counts from where the fingers lifted, so a long stroke can go two.
3. The resistance past the next stop.
4. Telling which stop was chosen at the lift. Today it tells only at rest.

I would write these as one patch that takes the rule from the framework, and send its shape before I
write it. Then: the props on both sides, an entry in the canvas, the checks on Linux and macOS, and the
note in `changes.md`.

The desktops of T629 are drawn by the compositor, which has no scroll area. They use the same rule, and
their numbers come from the same place (section 3).

## 8. Left out

- Lists drawn row by row (`VirtualList`, `TemplateList`). Their rows are not all there to be marked.
- Page dots as a component of the library. The launcher and its prototype each have their own today; one
  for all is a task of its own.
- Turning the page while something is dragged to the edge.

## 9. Agreed with the coordinator, 2026-12-26

1. The names: `stops`, `stop`, `perStroke`, `onStop`.
2. One wheel's click is one page, and a plain wheel does not turn sideways pages.
3. One `onStop`, called at the choice and at rest, instead of two handlers.
4. `native.show` takes `{ isAnimated: true }`, for the dots.

## Sources

1. Apple, [isPagingEnabled](https://developer.apple.com/documentation/uikit/uiscrollview/ispagingenabled).
2. Apple, [PagingScrollTargetBehavior](https://developer.apple.com/documentation/swiftui/pagingscrolltargetbehavior).
3. Apple, [ViewAlignedScrollTargetBehavior.LimitBehavior](https://developer.apple.com/documentation/swiftui/viewalignedscrolltargetbehavior/limitbehavior).
   The page gives the names only, not what each does.
4. MDN, [scroll-snap-stop](https://developer.mozilla.org/en-US/docs/Web/CSS/scroll-snap-stop).
5. libadwaita, [AdwCarousel](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/class.Carousel.html).

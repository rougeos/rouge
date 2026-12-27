# A scroll area that moves by pages (T1605)

Status: the shape is agreed with the coordinator (2026-12-26), and the lift's numbers are the ones the
owner tried in T629 ("much better", 2026-12-27). Nothing is built yet. Section 7 has the change it needs
in our renderer, proposed and not written.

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

**The numbers are T629's:** half a page is 450 points, and the speed at the lift counts for 0.25 s. The
owner tried them on one width only, 900 points. On a wider area half a page may be too far to drag, so I
would never ask for more than 450 points. That has to be felt on a wide area and a narrow one before it
is settled.

**If real use changes the numbers,** only the numbers change, not the rule. They live in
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

### The change in our renderer

Our renderer already snaps to marked items: after a stroke, by key and by wheel, and again when the area
changes size. I read this in the source at our pin and have not run it. The change adds what is missing.
Everything is off unless an area asks for it, so no other scroll area changes.

| | Part | Lines, about |
| --- | --- | --- |
| 1 | **Pages without elements.** The area itself has a stop at each of its lengths, and at the end. | 70 |
| 2 | **A stroke remembers where it began:** the stop, and the one before and after it. Fingers that catch a moving page begin at the stop it was going to. | 70 |
| 3 | **The resistance** starts at those two stops instead of at the ends of the content. It is the same stretch as past the end. | 40 |
| 4 | **The lift's rule** of section 3, in the one function that every lift goes through today. The two numbers are set once for the process, with the scroll physics. | 45 |
| 5 | **The report.** What an area tells of its offset also says the stop chosen, how many there are, and whether it is at rest. | 70 |
| 6 | **Going to a stop by its number,** at once or moving. | 60 |
| 7 | **A key moves the page** instead of jumping there, and a second key counts from the page chosen. | 30 |

- **Size:** about 400 lines with its comments, in one new file and small hooks in about ten. For
  comparison, our free panning on both axes is a file of 259.
- **No new handler.** A handler of its own would touch seventeen files, so the report goes with the
  one we already use for the offset.
- **What could still move the size:** the resistance. The end of the content is known in seven places,
  and each has to ask for the stroke's two stops instead.

**To try first, before the rest is written:** the speed at the lift. The prototype takes the travel of the
last 60 ms. A scroll area takes an average that weighs the newest movement most, and calls a stroke that
slows down at the end no flick at all. On the same strokes the two should come out close. If they do not,
0.25 s would feel different here than in T629.

**What an area that has stops costs:** the renderer does not leave out what is scrolled away in it, so all
pages stay built. For a grid of apps that is right. It is one more reason to leave out long lists
(section 8).

### When

It can wait for the renderer's next move (T385, from 4 January). The several desktops do not need it: the
compositor draws them and has no scroll area. No app waits for it either.

I would write it once, on the new base, after the move. Written now, it would have to be carried over in
a few weeks. Since our pin, upstream has deleted its older scroll engine and changed 96 files of its
scrolling (`kit/docs/renderer-upstream/2026-12-24.md`), and I have not read how the snapping came out.

**Not chosen:**

- Pages made of invisible elements, which needs parts 1 and 6 less. How many are needed is only known
  after the layout, so the marks would come a frame late, and again at each change of size.
- Moving the area from our own code at each movement of the fingers, as the prototype does. It would leave
  the renderer's fast way of scrolling, and a finger on a touch screen would need its own.

### After it

The props on both sides, an entry in the canvas, the checks on Linux and macOS, and the note in
`changes.md`. The renderer's own tests are never built here, so the checks are the framework's.

The desktops of T629 use the same rule, and their numbers come from the same place (section 3).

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

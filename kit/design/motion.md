# Motion: a standard set for the system and for apps (T291)

A proposal for the owner. Every prototype so far chose its own curve and duration, and the owner's feedback keeps coming back to the feel of the end of a movement ("faster, with less bounce, and a smooth end"; "a softer end for the curve of the movement"). This note gathers what the established systems publish, lists what we use today, says what our framework can run, and proposes one small named set in three candidate forms. Nothing in the components or prototypes changes until the owner chooses.

To feel it: the canvas, group **Foundations / Motion**, entries **"Motion: the standard set (compare)"** and **"Motion: the curves, plotted (compare)"** (`kit/apps/canvas/entries/motion-standard.canvas.tsx`, values in `motion-set.ts`).

The rules this note works within: classic macOS behavior where a rule is needed (D63); nothing animates its entrance by default and motion is opt-in (D62, D70); nothing changes on hover as a general principle; spinners are never at a limited frame rate.

## 1. In short

- **Six purposes**, each with a curve in and a curve out: **Appear**, **Move**, **Resize**, **State**, **Follow**, **Dismiss**. A developer names the purpose; the numbers come from the set.
- **Three candidates:** (A) springs for everything, no bounce, as Apple's current system; (B) cubic curves on a duration scale, as Material's easing tokens and Fluent; (C) springs for what moves in space, curves for fades and colors, as Material 3's newer split.
- **My recommendation: A**, no bounce anywhere by default, with the switch's overshoot kept as the one named exception. It is the only candidate our framework runs fully today, it never jumps when interrupted, and a spring with no bounce has the long, soft end the owner keeps asking for.
- **Blur fade** (opacity and a blur together, the radius an eighth of the element's smaller side, 2 to 12 pt) can be the fade wherever something appears, leaves or is replaced in place, in all three sets (the owner's request of 2026-12-21).
- **What the framework lacks** for any of them: a way to hand a gesture's speed to a spring from app code, a delay, a different curve for an element's exit than for its changes, a way for apps to know that reduced motion is on, and named purpose classes. B and C also need the core to play a cubic curve exactly on a change.

## 2. What the references publish

Values are quoted from the source's own pages or the library's source code, with the page named. Anything marked *(derived)* is our arithmetic from published numbers; *(not stated)* means we believe it but did not find it written.

### 2.1 Apple

How Apple's springs are given: two numbers, **duration** ("the perceptual duration, which defines the pace of the spring") and **bounce** (0 is critically damped, no overshoot; up to 1 undamped; down to −1 overdamped). They map to mass 1, stiffness (2π / duration)², damping ratio 1 − bounce ("Spring", Apple Developer Documentation: `Spring(duration: 0.5, bounce: 0.3)` is stiffness 157.9, damping 17.6). Our renderer's springs use exactly this mapping.

| What | Value | Source |
| --- | --- | --- |
| `Animation.default` (iOS 17, macOS 14 and later) | `spring(response: 0.55, dampingFraction: 1.0)`: 0.55 s, no bounce. Before that, ease-in-out | "default", Apple Developer Documentation |
| `.smooth` | duration 0.5, bounce 0 | "smooth(duration:extraBounce:)" |
| `.snappy` | duration 0.5, bounce 0.15 | "snappy(duration:extraBounce:)" |
| `.bouncy` | duration 0.5, bounce 0.3 | "bouncy(duration:extraBounce:)" |
| `spring(duration:bounce:)` defaults | 0.5 s, bounce 0 | "spring(duration:bounce:blendDuration:)" |
| `spring(response:dampingFraction:)` defaults | response 0.5, damping 0.825 | "spring(response:dampingFraction:blendDuration:)" |
| `interactiveSpring` (while a finger drags) | response 0.15, damping 0.86, blend 0.25 | "interactiveSpring(response:dampingFraction:blendDuration:)" |
| `easeInOut` default | 0.35 s | "easeInOut" |
| UIKit `animate(springDuration:bounce:)` defaults | 0.5 s, bounce 0 | UIView, Apple Developer Documentation |
| Core Animation implicit animation | 0.25 s ("or the duration of the current transaction") | Core Animation Programming Guide, "Animatable Properties" |
| Core Animation named curves | default (0.25, 0.1, 0.25, 1), "matches that of most system animations"; easeIn (0.42, 0, 1, 1); easeOut (0, 0, 0.58, 1); easeInEaseOut (0.42, 0, 0.58, 1) | CAMediaTimingFunctionName pages |
| `CASpringAnimation` defaults | mass 1, stiffness 100, damping 10: 0.63 s with bounce 0.5 *(derived, and confirmed by Apple's "Spring" page)* | "CASpringAnimation" |
| AppKit window resize | 0.20 s per 150 pixels unless set | "animationResizeTime", NSWindow |
| macOS system transitions (sheet, popover, minimize) | no published durations found *(not stated)* | |

Why Apple moved to springs (WWDC23, "Animate with springs"): "springs are the only type of animation that maintains continuity both for static cases and cases with an initial velocity"; at the end of a gesture "our animation picks up right where the gesture ends", where an ease-in-out "jerks to a halt"; a retargeted spring "uses the velocity it had when it was retargeted". On bounce: "When bounce is 0, we get this smooth curve with a long tail"; "non-bouncy springs are used in animations all over iOS"; 15% "doesn't feel very bouncy yet"; 30% is "noticeable bounciness"; be "cautious about using values higher than around 0.4"; when unsure, "use a spring with bounce 0". Bounce is for "the end of a gesture". On tuning: find the duration first, then the bounce.

Human Interface Guidelines, "Motion": "Add motion purposefully"; "Make motion optional"; "Aim for brevity and precision in feedback animations"; "Let people cancel motion"; "generally avoid adding motion to UI interactions that occur frequently". "Accessibility", under Reduce Motion: "Tightening animation springs to reduce bounce effects", "Tracking animations directly with people's gestures", "Replacing transitions in x-, y-, and z-axes with fades", "Avoiding animating into and out of blurs".

### 2.2 Google: Material 3

Easing tokens (material-components-android "Motion.md", material-web tokens, Compose `MotionTokens.kt`):

| Token | Curve |
| --- | --- |
| emphasized | a path, `M 0,0 C 0.05,0 0.133333,0.06 0.166666,0.4 C 0.208333,0.82 0.25,1 1,1` (Android). Web and Compose give (0.2, 0, 0, 1) instead |
| emphasized decelerate | (0.05, 0.7, 0.1, 1) |
| emphasized accelerate | (0.3, 0, 0.8, 0.15) |
| standard | (0.2, 0, 0, 1) |
| standard decelerate / accelerate | (0, 0, 0, 1) / (0.3, 0, 1, 1) |
| legacy | (0.4, 0, 0.2, 1) |

Durations: short 50, 100, 150, 200; medium 250, 300, 350, 400; long 450 to 600; extra long 700 to 1000 ms. Rules: "duration should increase as the area/traversal of an animation increases"; decelerate for what enters the screen, accelerate for what exits; its patterns make exits shorter (fade 150 in, 75 out; container transform 300 in, 250 out). The older Material guidance gave figures for desktop: "These animations should last 150ms to 200ms"; "Transitions that exceed 400ms may feel too slow".

Spring tokens, the newer "motion scheme" (Compose `StandardMotionTokens.kt`, `ExpressiveMotionTokens.kt`): spatial springs "move something on screen", effects springs "animate properties such as color or opacity"; switches use the fast spring, full-screen transitions the slow one, everything else the default.

| Spring | Standard: damping ratio / stiffness | As our duration / bounce *(derived)* | Expressive | As duration / bounce *(derived)* |
| --- | --- | --- | --- | --- |
| fast spatial | 0.9 / 1400 | 0.17 s / 0.1 | 0.6 / 800 | 0.22 s / 0.4 |
| default spatial | 0.9 / 700 | 0.24 s / 0.1 | 0.8 / 380 | 0.32 s / 0.2 |
| slow spatial | 0.9 / 300 | 0.36 s / 0.1 | 0.8 / 200 | 0.44 s / 0.2 |
| effects fast, default, slow | 1.0 / 3800, 1600, 800 | 0.10, 0.16, 0.22 s / 0 | the same | |

Compose's own defaults: `spring()` is no bounce at stiffness 1500 *(0.16 s, derived)*; `tween()` is 300 ms on (0.4, 0, 0.2, 1).

### 2.3 Microsoft: Fluent 2 and Windows

Fluent UI's tokens (`packages/tokens`, curves.ts and durations.ts):

| Curves | | Durations | |
| --- | --- | --- | --- |
| decelerate max / mid / min | (0.1, 0.9, 0.2, 1) / (0, 0, 0, 1) / (0.33, 0, 0.1, 1) | ultra fast, faster, fast | 50, 100, 150 ms |
| accelerate max / mid / min | (0.9, 0.1, 1, 0.2) / (1, 0, 1, 1) / (0.8, 0, 0.78, 1) | normal, gentle, slow | 200, 250, 300 ms |
| easy ease / easy ease max | (0.33, 0, 0.67, 1) / (0.8, 0, 0.2, 1) | slower, ultra slow | 400, 500 ms |

Fluent 2's motion page gives rules, no numbers: "Give larger elements more time to animate than smaller elements"; "Aim for a fast and smooth motion without making people wait"; linear "only in cases that need a consistent rate". Windows ("Timing and easing", Microsoft Learn): control durations 250, 167 and 83 ms; (0, 0, 0, 1) for what enters, (1, 0, 1, 1) for what exits.

### 2.4 IBM Carbon

Two styles: productive, "subtle and out of the way", and expressive, "vibrant, and highly visible" ("Motion – Overview", Carbon Design System).

| Curve | Productive | Expressive |
| --- | --- | --- |
| standard | (0.2, 0, 0.38, 0.9) | (0.4, 0.14, 0.3, 1) |
| entrance | (0, 0, 0.38, 0.9) | (0, 0, 0.3, 1) |
| exit | (0.2, 0, 1, 0.9) | (0.4, 0.14, 1, 1) |

Durations, with Carbon's own uses: fast-01 70 ms (button, toggle), fast-02 110 ms (fade), moderate-01 150 ms (small expansion, short movement), moderate-02 240 ms (expansion, toast), slow-01 400 ms (large expansion), slow-02 700 ms (background dimming). Rule: "the larger the change in distance … or size …, the longer the animation takes". Note: the productive curves end at y 0.9, so they arrive with some speed left (about a sixth of their average speed): not a soft end.

### 2.5 Others

| What | Defaults | Source |
| --- | --- | --- |
| CSS `linear()` | approximates a spring as a polyline of samples; Chrome 113, Firefox 112, Safari 17.2 | CSS Easing Level 2; "CSS linear() easing", Chrome for Developers |
| CSS named curves | ease (0.25, 0.1, 0.25, 1), ease-in (0.42, 0, 1, 1), ease-out (0, 0, 0.58, 1), ease-in-out (0.42, 0, 0.58, 1) | CSS Easing Level 2 |
| Motion (formerly Framer Motion) | stiffness 100, damping 10, mass 1; by duration: 0.8 s, bounce 0.3; transforms default to a spring of stiffness 500, damping 25; its `visualDuration` is 1/1.2 of Apple's duration for the same spring | the library's source, spring.ts and default-transitions.ts |
| react-spring | tension 170, friction 26, mass 1 (about 0.48 s, no bounce, *derived*); presets gentle, wobbly, stiff, slow, molasses | "Config", react-spring docs |
| Reanimated 4 | mass 4, stiffness 900, damping 120 (critically damped, *derived*); by duration 550 ms | "withSpring", Reanimated docs |
| GNOME libadwaita | timed animations default to ease-out-cubic; springs have no fixed duration; animations are skipped when the system turns them off | AdwTimedAnimation, AdwSpringAnimation |

### 2.6 What the sources agree on

| Practice | Figures and sources |
| --- | --- |
| What enters decelerates, what leaves accelerates | Material, Windows, Carbon, Compose |
| Duration grows with distance and size | Material, Carbon, Fluent; Material's fast, default and slow springs by size |
| Exits are shorter than entrances | Material (225 in, 195 out; 150 / 75; 300 / 250); NN/g ("Animation duration": a popup 300 ms in, 200 to 250 out) |
| Things under the finger are springs that take the gesture's speed, and retarget | Apple (WWDC23); Apple HIG "Let people cancel motion" |
| Frequent interactions get little or no motion | Apple HIG; NN/g ("the more frequent the animation, the more subtle and shorter") |
| The range | NN/g: "most animations should be in the range of 100–500 ms", a toggle "roughly 100 ms", "At 500ms, animations start to feel like a real drag"; Material: desktop 150 to 200 ms, beyond 400 ms "may feel too slow" |
| Too fast to see | Nielsen, "Response Times: The 3 Important Limits": 0.1 s feels instantaneous. No source gives a smaller figure for what can be read |
| Linear is for loops only | Apple (WWDC23: a spinning indicator); Fluent ("rotations") |
| Reduced motion | WCAG 2.3.3: motion triggered by interaction "can be disabled"; color, blur and opacity changes are not motion. Apple: fades instead of travel, no bounce, no depth or blur. MDN: the preference "removes, reduces, or replaces" motion |

## 3. What we use today

Every curve, spring and duration in the tokens, the core's defaults, the components and the prototypes, read on `main` at bd752914 and on the branches named.

This is the reading of that day. Since then the core's defaults, CrossFade's box and the bar item's title have moved onto the standard set (T291, D229); what is on it is kept in [docs/motion.md](../docs/motion.md), "Appendix: where motion is today".

| Where | What moves | Duration | Curve | Token or one-off | Judged by the owner |
| --- | --- | --- | --- | --- | --- |
| tokens.md, theme.css | dialog in | 150 ms | ease-out (0, 0, 0.2, 1), opacity and 2% scale | token (`--motion-enter`); the core's default entrance (`ENTER_CURVE`) | D62: "a little more motion" for dialogs, to be tuned |
| tokens.md, theme.css | dialog out | 120 ms | ease-in (0.4, 0, 1, 1) | token (`--motion-exit`); the core's default exit (`EXIT_CURVE`) | |
| tokens.md, theme.css | scrim in, out | 140 ms, 120 ms | ease-out, ease-in | token; no component uses it now | |
| tokens.md | hover colors | 100 ms (cards 150) | ease | token; controls have no hover (D62) | |
| tokens.md, theme.css | a surface changing size | 300 ms | ease-morph (0.22, 0.61, 0.36, 1) | token; used only in the canvas | |
| tokens.md, theme.css | growing / collapsing | 0.35 s | spring-expand (bounce 0.25, 2.8% past), spring-settle (0.15, 0.6% past) | tokens; also sampled as `linear()` for a web engine | |
| tokens.md | steps inside a window | 140 out, 180 in | cross-fade | token; unused | |
| switch.tsx | thumb | 250 ms | ease-overshoot (0.34, 1.4, 0.64, 1), 5.3% past, played exactly | token | T147: the reference's curve, both ways |
| switch.tsx | track color | 250 ms | ease-out, run as a spring of 0.25 s | token | |
| theme.css | scroll bar fade out | 240 ms | ease-in-out | token | |
| utilities.css | `spring` | 0.5 s | bounce 0.25 | one-off (utility) | |
| utilities.css | `spring-smooth`, `-snappy`, `-bouncy`, `-slow` | 0.5, 0.3, 0.55, 0.9 s | bounce 0, 0.1, 0.45, 0.2 | one-offs (utilities); snappy and bouncy used in the canvas and the demo | |
| core theme.rs | the `layout` prop | 0.45 s | bounce 0.2 | one-off | |
| core theme.rs | a drag's return | 0.5 s | bounce 0.35 (6.8% past) | one-off | |
| core theme.rs | a bound value's smoothing; a shared-element morph | 0.35 s; 0.4 s | bounce 0 | one-offs | |
| renderer | reduced motion's fade | at most 180 ms | ease-in-out | the renderer's | |
| demo app | a dragged card's return | 0.55 s | bounce 0.4 | one-off | |
| animated number (T283) | digits rolling, places moving | 0.35 s | spring-settle | token; a change while a place rolls waits 120 ms into that roll (one-off) | "New queuing logic is great." |
| windows (T146) | window open / close, five kinds | 0.16 to 0.32 s open, 0.16 to 0.26 s close | springs, bounce 0 to 0.1; fades on CSS curves; reduced fade 150 ms | one-offs (six) | T146: chosen to try; T183's controls |
| overlay pill (T226) | the pill out of the bar, and back | 0.72 s out, 0.5 s back | its own closed form, drawn by the scene; the content's fade 100 ms ease-out | one-offs (three) | "Animation needs to be faster, with less bounce, and a smooth end" |
| notifications on black (T225, T203); on the set since 2026-12-26 | the area's edge, the column's content | 0.22 s; provisionally 0.45 s; the content 60 ms behind | spring, bounce 0 | one-offs (three) | "I want a softer end for the curve of the movement" (of the 0.22 s spring) |
| lock screen (T205) | leaving on sign-in, the desktop's scale behind it | 0.7 s (0.5, 0.7 or 1 s to choose) | spring, bounce 0 | one-off | |
| loops: spinner, shimmer, dots | | 1 s, 1.4 s, 650 ms | linear, linear, eased | tokens | not part of this set |

**Size:** 26 values in use or declared, the loops and the renderer's own fade left out. 11 are tokens; **15 are one-offs**: 5 spring utilities, 4 defaults in the core, 1 in the demo, and 5 in the prototypes and the animated number, each prototype's family of values counted once (counted value by value, the windows page alone has about a dozen). No two prototypes share a value, and the tokens' durations do not form a scale (100, 120, 140, 150, 180, 240, 250, 300 ms).

**What the owner has judged:** bounce has come back as a fault twice (the pill: "less bounce"); a short spring with no bounce (0.22 s) was felt to end too abruptly; the two good marks are both about a soft end. A spring of the same shape and about twice the duration (0.45 s) is the column's provisional answer.

## 4. How motion is expressed in the framework today, and its limits

Read in `docs/protocol.md` ("Motion"), `crates/core/src/motion.rs`, `crates/core/src/theme.rs`, `packages/style` and the renderer's motion crate at our pin.

What it can run:

- **Springs, by duration and bounce, exactly as SwiftUI's.** From a class (`spring-*`, a fixed list), from the `spring={[duration, bounce]}` prop (any value), and from the `layout` prop (a default). Opacity, colors, place, size and transforms all move on the element's spring.
- **Retargeting.** A new target in a later batch starts from where the element is drawn, **keeping its speed**. This is what makes interrupting a motion look right.
- **Cubic curves that leave 0..1** (an overshoot such as the switch's): played exactly on a change, from a class.
- **Any cubic curve on an entrance or an exit** (`enter-*`, `exit-*`): played exactly.
- **A drag that follows the pointer and springs back** (`drag`), whose release keeps the drag's speed inside the renderer.
- **Reduced motion**, applied by the renderer itself: travel, scale, shape and blur land at once; opacity, color and entrances take a fade of at most 180 ms.

What it cannot run today, and where it would go:

| Missing | Why it matters | Where |
| --- | --- | --- |
| **A cubic curve that stays inside 0..1 on a change** is run as a spring of its duration with no bounce, not as the curve | B and C (their fades and colors) cannot be what they say on a change; the canvas steps them from the page | the style resolvers (`crates/style-resolve/src/ease.rs`, `packages/style/src/resolve`), which already have the exact tween (`Curve::Ease`) for overshoots |
| **An accelerating curve on a change** (ease-in, Material's accelerate) is a build error | B's and C's "out" on an element that stays mounted | the same resolvers; the backend can play it (it plays ease-in on exits) |
| **A different curve for an element's exit than for its changes** | every purpose has an in and an out; today one element has one curve for both, or the dialog defaults | `crates/core/src/motion.rs` (`plan`): an exit curve beside the change curve |
| **Handing a gesture's speed to a spring from app code** | a notification flicked away, a panel thrown shut: Apple's reason for springs | the protocol: a starting velocity on a change in an animated batch (the renderer's springs take one) |
| **A delay on an exit or on a change, and a stagger** (an entrance has its delay since T744: `enter-delay-40`) | list rows leaving one after another | the protocol and the style resolvers (`delay-*` is an error) |
| **Knowing that reduced motion is on** (built since: `useIsMotionReduced`, T1724) | an app that draws its own motion (a scene, a page that steps a value) cannot honor it; nor can a test | the core's environment, as the appearance is |
| **Purpose classes** | so that a developer writes `motion-move`, not numbers | `packages/style/utilities.css` and both resolvers (section 6) |
| **A fault, found by this work's check:** an `instantly` commit that changes nothing leaves the next commit instant too, so the next motion jumps | any page or app that steps a value itself (the windows page, this one) can lose its next motion | `packages/react/src/reconciler.ts`: `flush` returns before it clears `pendingAnimate` when there are no ops; clearing it there is the fix (not made here) |
| **A duration by distance** | the references scale durations with travel | not needed for springs: a spring's time does not depend on the distance, and its speed does |

## 5. The proposal

### 5.1 The purposes

| Purpose | For | Rule |
| --- | --- | --- |
| **Appear** | something appearing or leaving in place: a popover, a menu that animates, a tooltip, a banner's content | fade with a small scale (4%) from where it comes from; out shorter than in |
| **Move** | a panel, sheet or column travelling across the screen | travel, no fade; out shorter than in |
| **Resize** | something changing size or place within a layout, and what it pushes | the same both ways; what it pushes follows on the same curve |
| **State** | a change in place: a color, a toggle's thumb, a check, a selection | short; the same both ways |
| **Follow** | something under the finger, and its release | follows the finger exactly; on release, a spring from the finger's speed |
| **Dismiss** | something leaving for good: a removed row, a cleared notification | out short, from the gesture's speed if there was one; the gap closes on Resize |

**Blur fade.** The owner, 2026-12-21, on the animated number: "It should blur fade and not just fade. That will be the case for many animations, so let's make sure we support that." So in every set, a fade of something appearing, leaving or being replaced in place (Appear, Dismiss's fade, a value or a label swapped in place) can be a **blur fade**: opacity and a blur radius together, on the same curve, the blur at its full radius when the element is invisible and 0 when it is fully shown. Its radius scales with the element:

| Rule (ours, to tune in the canvas) | Examples |
| --- | --- |
| radius = an eighth of the element's smaller side, at least 2 pt and at most 12 pt | a 13 pt line of digits: 2 pt; a 34 pt row: 4 pt; a 100 pt popover: 12 pt (capped) |

No reference publishes a radius: SwiftUI has a blur-replace transition, but its radius is not stated *(not stated)*. Under reduced motion the blur goes and the fade stays, as Apple's guidance says ("Avoiding animating into and out of blurs"). The framework has it as `blur-fade` (T283): with it, every entrance and exit of an element that fades (`enter-*`, `exit-*`, `exit-children-*`, a roll included) blurs by this radius by size, or by a radius in points (`blur-fade-1` to `blur-fade-12`), and `blur-fade-none` fades alone; `enter-blur` and `exit-blur` are a fade with the blur by size (before T283 they were a fixed blur that the renderer capped at 4 pt and dropped on anything that travels). The canvas shows it in Foundations/Motion, "Blur fade".

The blur can **trail** the fade: `blur-trail-N` (1 to 4) draws the blur at the radius × (1 − the fade's progress)^N, so the element has mostly faded before it blurs wide. The owner, 2026-12-21, on the animated number: "We need it to fade out before the blur is too wide. Otherwise it looks a little like a puff of smoke.", then "I still see a little too much of the blur." The animated number and CrossFade use 3 (at half opacity, an eighth of the radius), with the digits' radius by the text's size (`blur-fade-text`: two thirds of the font size, 2 to 12 pt; "Let's ship like this. We might tweak further later."). Every other blur fade stays in step (1), the default; whether all of them trail is open.

What has **no motion**, in every set: the ordinary controls' state where macOS has none (buttons, menu rows: D62), hover, an app's first frame, rows a list brings in while scrolling, the appearance switch. Loops (spinner, shimmer) stay as they are, outside the set.

### 5.2 Candidate A: springs for everything, no bounce

Apple's model. Every purpose is a spring of duration and bounce, bounce 0. Durations are ours, shorter than SwiftUI's 0.5 s for a desktop's smaller distances.

| Purpose | In | Out | 90% there, at rest (in) | From |
| --- | --- | --- | --- | --- |
| Appear | 0.25 s | 0.2 s | 155 ms, 367 ms | SwiftUI's shape; the windows page's fade (0.24 / 0.18) |
| Move | 0.4 s | 0.3 s | 248 ms, 587 ms | the column: 0.22 s felt abrupt, 0.45 s provisional |
| Resize | 0.3 s | 0.3 s | 186 ms, 441 ms | between today's spring-settle (0.35) and Material's default spatial (0.24) |
| State | 0.2 s | 0.2 s | 124 ms, 294 ms | NN/g's "roughly 100 ms" for a toggle, as 90% |
| Follow | 0.3 s from the finger's speed | | 186 ms | Apple: a spring that "picks up right where the gesture ends" |
| Dismiss | 0.4 s (bringing back) | 0.25 s | | |

- **For:** one model; never jumps when interrupted, never stops at speed; the soft end the owner asked for (a spring with no bounce flattens onto its target); fully runnable today, with the renderer's own springs; the closest to the platform the behavior follows (D63).
- **Against:** an exit cannot accelerate away (a spring always arrives softly), so exits rely on being short and fading; the long tail means an element is still moving, by less than a pixel, for a while after it looks done (a check reads its end at about 1.5 times the duration).
- **Cost:** the purpose classes and their tokens; an exit curve per element; the velocity hand-off from app code. Nothing else.

### 5.3 Candidate B: cubic curves on a duration scale

Material's easing tokens on desktop durations; Fluent and Carbon work the same way. A release is still a spring: no curve can start from a finger's speed.

| Purpose | In | Out | 90% there (in) | From |
| --- | --- | --- | --- | --- |
| Appear | 200 ms emphasized decelerate (0.05, 0.7, 0.1, 1) | 150 ms emphasized accelerate (0.3, 0, 0.8, 0.15) | 72 ms | Material; desktop 150 to 200 ms |
| Move | 300 ms emphasized decelerate | 200 ms emphasized accelerate | 108 ms | Material |
| Resize | 250 ms standard (0.2, 0, 0, 1) | 250 ms | 135 ms | Material |
| State | 150 ms standard | 150 ms | 81 ms | Material |
| Follow | spring 0.3 s, bounce 0 | | | |
| Dismiss | 300 ms emphasized decelerate | 200 ms emphasized accelerate | | Material |

- **For:** exits really accelerate away; durations are exact and short; what most designers know; easy to match in a web engine.
- **Against:** an interrupted curve turns back with a jump in speed; Material's decelerate is very front-loaded (half the way in 13 ms of 200, then a long glide), which reads as a jump followed by a drift; two models in one system (curves, and springs for gestures); a curve's end, though flat, comes at a fixed time whatever happened before.
- **Cost:** the core must play a cubic exactly on a change and accept accelerating curves there (both resolvers), plus everything A needs. Until then the canvas steps these curves from the page.

### 5.4 Candidate C: springs to move, curves to fade

Material 3's newer split (spatial against effects), with A's springs for what moves and today's approved dialog curves for opacity and color.

| Purpose | Place and size (in / out) | Opacity and color (in / out) |
| --- | --- | --- |
| Appear | spring 0.25 s / 0.2 s | 150 ms ease-out (0, 0, 0.2, 1) / 120 ms ease-in (0.4, 0, 1, 1) |
| Move | spring 0.4 s / 0.3 s | the same fades |
| Resize | spring 0.3 s | 150 ms ease-out |
| State | spring 0.2 s | 150 ms ease-out |
| Follow | spring 0.3 s from the finger's speed | |
| Dismiss | spring 0.4 s / 0.25 s | 150 ms ease-out / 120 ms ease-in |

- **For:** a fade finishes cleanly at a known time while the movement keeps its soft end; exits fade out with acceleration; keeps the dialog's tuned values.
- **Against:** two curves on one element (a popover's scale and its opacity end at different times); a developer has to know which property is which; the most to build.
- **Cost:** A's, plus B's exact cubic on a change for opacity and color, plus two curves per element (one for space, one for paint).

### 5.5 Recommendation (mine)

**A, with no bounce by default**, and these refinements:

- The switch's thumb keeps its overshoot (T147), named as the one exception (`ease-overshoot`); nothing else bounces unless a design asks for it by name, and then at most 0.15 (Apple's "doesn't feel very bouncy yet").
- Durations as in 5.2; if the owner finds them slow in the canvas, the "Quicker" tempo (×0.8) is the fallback, not shorter springs per component.
- Exits stay short (0.2 to 0.3 s) and fade; the core gets an exit curve per element so that a purpose's "out" can be used.
- Priority of what to build: the purpose classes; an exit curve per element; the velocity hand-off; a delay; reduced motion visible to apps. B's and C's exact cubic on a change is not needed for A.

Why A over C: C's advantage (a fade that stops on time) is real but small at these durations (A's fades are 90% done in 124 to 248 ms), and C doubles what a developer and the core must keep apart. Why not B: it is the one the owner's feedback argues against: its ends are flat but come at a fixed time, it jumps when interrupted, and it needs the most new work in the core before it can run.

## 6. How a developer writes it

A purpose is one class. It sets the element's curve for its changes, its entrance and its exit, from the chosen set. Nothing names a number or the renderer.

```tsx
const Panel = tiwi.view`
  absolute
  end-0
  motion-move
  enter-slide-end
  exit-slide-end
`;

const Popover = tiwi.view`
  motion-appear
  enter-scale
  exit-scale
`;

const Card = tiwi.view`
  motion-resize
`;
```

The same names in Rust:

```rust
tiwi! {
    Panel = view "absolute end-0 motion-move enter-slide-end exit-slide-end"
    Popover = view "motion-appear enter-scale exit-scale"
    Card = view "motion-resize"
}
```

- `motion-appear`, `motion-move`, `motion-resize`, `motion-state`, `motion-dismiss` as classes; `motion-follow` is what a `drag` returns on when it names nothing (`drag={{ axis: "x" }}`).
- A change moves on the purpose's "in"; an exit plays its "out". A change that takes something away while it stays mounted (a panel slid shut by an offset) writes `motion-move-out`.
- `enter-scale` and `exit-scale` are Appear's 4%: from 96% and back to it, about the element's center, or about `transformOrigin` when its `style` names one (the trigger's corner, for a popover).
- The tokens in `theme.css`: `--motion-appear: 0.25 0.2;` and so on (duration in, duration out, with the bounce), read by both resolvers, so that the set can be changed in one place.
- The existing `spring-*`, `duration-*` and `ease-*` classes stay for the cases the set does not cover, and a check lists every use outside the set (the fourth item of T291's "Done when").
- `enter-slide-end` and `exit-slide-end` are named here as they would be needed; today's slides are `slide-up`, `slide-down` and `slide-left`, 16 pt.

## 7. Reduced motion

| Purpose | Becomes |
| --- | --- |
| Appear | a fade at its place, no scale, no blur |
| Move | a fade at its destination, no travel |
| Resize | lands at once |
| State | the thumb lands at once; the color fades |
| Follow | follows the finger as before (it is the person's own movement); the release has no bounce |
| Dismiss | a fade out; the gap closes at once |

Every fade under reduced motion is at most 180 ms on ease-in-out, the renderer's own rule today. Loops stop (tokens.md). This is Apple's guidance and WCAG's: travel, scale and depth go; opacity and color stay, since they are not motion. Apps need to be told that reduced motion is on (section 4).

## 8. In the canvas

**"Motion: the standard set (compare)"** (Foundations / Motion): seven small motions, each with its own buttons, so each can be replayed: a panel sliding in from an edge (Move), a popover (Appear), a card changing size (Resize), a toggle (State), a list row leaving while the rows below close up (Dismiss and Resize), a notification cleared off the edge (Dismiss), and a card to drag and let go (Follow). At the top: the set (A, B, C, today, and nine references: SwiftUI's default, snappy and bouncy, Core Animation's implicit animation, Material 3's easing tokens and its standard and expressive spring schemes, Fluent 2, Carbon), the tempo for the candidates (quicker ×0.8, as proposed, calmer ×1.25), slow motion (×5), reduced motion, and "All in" and "All out". Each motion says what curve it is on, whether the renderer runs it or the page steps it, and when it is 90% there and at rest. Pressing a button again mid-way shows how each set takes an interruption.

**"Motion: the curves, plotted (compare)"**: place against time for a chosen purpose, way and part, for A, B, C, today and one reference at once, with the last 6% of the travel magnified: a soft end flattens onto the target line, a curve that ends at speed meets it at an angle, and one that bounces rises above it.

Checks: `apps/canvas/test/motion-set.test.mjs` (unit: the springs map as Apple's examples state, every curve of every set starts at 0 and rests at 1, the candidates never pass their target, reduced motion as above); `apps/canvas/test/motion-set.mjs` (behaviour part `motion-set`: each motion of A, B, C and today, played both ways in a headless canvas and read frame by frame, moves, ends exactly where layout puts it, and in the candidates never passes its target; slow motion; reduced motion).

The references' sets are ours where the source gives rules but not pairings: Material's per-use durations on mobile, and Fluent's and Carbon's choice of curve per use, follow their stated rules (Carbon's durations by use are its own). Each set says so in the canvas.

## 9. The choices for the owner

1. **Which set?** A (springs for everything, no bounce), B (curves on a duration scale), C (springs to move, curves to fade). *Recommended: A.*
2. **The durations' feel?** Quicker (×0.8), as proposed, calmer (×1.25). *Recommended: as proposed.*
3. **The blur fade's radius?** An eighth of the element's smaller side, 2 to 12 pt (as proposed); a fixed 8 pt; a sixth of the smaller side, 3 to 16 pt (stronger). *Recommended: as proposed, tuned once it can be felt in the canvas.*
4. **Does anything bounce by default?** Nothing (the switch's overshoot kept as the one exception); nothing at all (the switch too); a small bounce (0.15) on what follows a gesture. *Recommended: nothing, the switch kept.*

## Sources

Apple Developer Documentation: "default", "smooth(duration:extraBounce:)", "snappy(duration:extraBounce:)", "bouncy(duration:extraBounce:)", "spring(duration:bounce:blendDuration:)", "spring(response:dampingFraction:blendDuration:)", "interactiveSpring(response:dampingFraction:blendDuration:)", "easeInOut", "Spring", UIView's spring animations, "CASpringAnimation", CAMediaTimingFunctionName, NSWindow "animationResizeTime"; Core Animation Programming Guide, "Animatable Properties"; WWDC23 "Animate with springs" (10158); Human Interface Guidelines, "Motion" and "Accessibility". material-components-android, "Motion.md"; material-web, `_md-sys-motion.scss`; androidx Compose, `MotionTokens.kt`, `StandardMotionTokens.kt`, `ExpressiveMotionTokens.kt`, `Spring`; Android Developers, `MotionScheme`; Material Design (2014), "Duration & easing". Fluent UI, `packages/tokens` curves.ts and durations.ts; Fluent 2, "Motion"; Microsoft Learn, "Timing and easing". Carbon Design System, "Motion – Overview". W3C, CSS Easing Functions Level 2; Chrome for Developers, "CSS linear() easing function". Motion, spring.ts and default-transitions.ts; react-spring, "Config"; Reanimated, "withSpring"; libadwaita, AdwTimedAnimation and AdwSpringAnimation. Nielsen Norman Group, "Executing UX Animations: Duration and Motion Characteristics" and "Response Times: The 3 Important Limits"; W3C, Understanding WCAG 2.2, "Animation from Interactions"; MDN, "prefers-reduced-motion".

# Studio Web Design Craft Handbook (Desktop Software Marketing)

A concrete, zero-fluff reference for building custom-designed desktop software marketing sites (benchmarked against Apple macOS/Safari, Things 3, Linear, Raycast, Bear, Stripe, and design-engineering standards from Rauno Freiberg, Emil Kowalski, and Paco Coursey).

---

## 1. Core Philosophy: The Instrument, Not the Brochure

- **The page extends the app.** Treat the marketing site as a native viewport into the software itself, not an unrelated SaaS brochure.
- **Product is the hero.** Lead with authentic, high-resolution UI (real window chrome, realistic data, active states, crisp controls) rather than abstract 3D blobs, isometric illustrations, or wireframe placeholders.
- **Craft by subtraction.** Every border, shadow, animation, and color stop must solve a hierarchy or usability problem. If removing an element makes the page calmer without losing clarity, delete it.
- **Typeframe first.** Write final, sharp, domain-specific copy *before* designing the layout. Never design around placeholder headlines or bloated marketing clichés.

---

## 2. Typography & Optical Sizing

### Font Strategy
- Break the single-weight generic sans monoculture: either pair a distinct display face with a utilitarian body/UI face + monospace for shortcuts/metrics, **or** use a single precision grotesque/humanist family with strict optical sizing (`Display` ≥ 20px vs. `Text` ≤ 19px) and intentional OpenType features (`cv*`/`ss*`, `tabular-nums`).
- Always apply `-webkit-font-smoothing: antialiased; text-rendering: optimizeLegibility;` for crisp macOS-grade rendering.

### Size, Tracking & Leading Scale
Large digital type loosens optically; tighten tracking systematically as size increases.

| Role | Size | Weight | Tracking (`letter-spacing`) | Line Height | Rules |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Hero Display (H1)** | `48–72px` | `600` (Semibold) | `-0.03em` to `-0.035em` | `1.02–1.08` | `text-wrap: balance`; max 2 lines |
| **Chapter Heading (H2)** | `32–44px` | `600` | `-0.02em` to `-0.025em` | `1.10–1.18` | `text-wrap: balance`; anchors major sections |
| **Card / Subhead (H3)** | `20–24px` | `600` / `500` | `-0.015em` | `1.20–1.30` | Tight pairing with card copy |
| **Lead / Editorial Body** | `17–19px` | `400` | `0em` (light) / `+0.01em` (dark) | `1.45–1.55` | `text-wrap: pretty`; max width `580–640px` (`55–68ch`) |
| **UI / Secondary Body** | `14–16px` | `400` / `500` | `0em` to `+0.01em` | `1.45–1.50` | Secondary info drops in contrast/opacity, not size alone |
| **Eyebrow / Caption / Kbd** | `11–13px` | `500` / `600` | `+0.02em` to `+0.05em` | `1.30–1.40` | Use mono or tabular numerals for metrics/shortcuts |

### Hierarchy via Ink & Weight Ladders
Avoid jumping sizes wildly to show hierarchy. Control priority through a 3-step ink ladder:
- **Primary ink:** `100%` opacity (Light: `#1d1d1f`; Dark: `#f5f5f7` or `rgba(255,255,255,0.92)`)
- **Secondary ink:** `60–68%` (Light: `#6e6e73`; Dark: `rgba(255,255,255,0.62)`)
- **Tertiary / metadata:** `38–48%` (Light: `#86868b`; Dark: `rgba(255,255,255,0.40)`)

---

## 3. Layout Anatomy, Grid & Section Pacing

### Apple / Editorial Chapter Rhythm
- **One Visual Idea per viewport.** Never stack a badge + icon + headline + paragraph + dual CTAs + floating cards + logos into one cramped hero. Give the hero a singular headline, concise subcopy/CTA, and one commanding product stage.
- **Single-direction vertical flow.** Keep reading flow strictly top-to-bottom. Avoid disorienting alternating zig-zag split columns unless intentionally contrasting two tightly paired states.
- **Macro vs. micro contrast.** Pair generous chapter breaks (`96px–160px` vertical padding between major sections) with tight, purposeful internal spacing (`8px–16px` between related text/controls). Do not use uniform `p-6` / `space-y-4` everywhere.

### Grid & Width Discipline
- **Base spacing grid:** `8px` macro rhythm (`16, 24, 32, 48, 64, 96, 128, 160px`), `4px` micro adjustments (`4, 8, 12px`).
- **Stage widths:**
  - Editorial copy / centered chapter headers: `580–680px`
  - Feature grids / bento architecture: `980–1120px`
  - Hero desktop window / full-bleed product canvas: `1120–1280px`

### Bento Grid Craft (Apple Safari / macOS Pattern)
- Use **asymmetric modular spans** (e.g., 12-column grid combining `col-span-7` + `col-span-5`, or one `2x2` hero feature tile beside two stacked `1x1` tiles) rather than identical 3-up cards.
- **Flat surface separation over heavy shadows:** Place `#f5f5f7` tiles on `#ffffff` canvas (or `#ffffff` tiles on `#f5f5f7`, or `#141518` on `#0a0a0c`). Keep cards matte and architectural.
- **Internal padding:** Generous `28px–40px` on desktop bento tiles; bleed cropped product UI cleanly to one edge of the card to imply scale and precision.

### Concentric Border Radii
Never pick arbitrary `rounded-*` values per element. Maintain a strict mathematical ladder:
- **Concentric formula:** `R_outer = R_inner + padding` (e.g., a `12px` inner card inside `12px` container padding requires a `24px` outer radius).
- **Standard Apple/macOS marketing ladder:**
  - Major bento containers / stage frames: `18px–24px` (continuous curve feel)
  - Nested UI surfaces / desktop app mockups: `10px–14px`
  - Controls / inputs / keycaps: `6px–8px`
  - Primary pill CTAs (when using Apple style): `9999px` (`980px`)

---

## 4. Surfaces, Color, Hairlines & Elevation

### Chroma Economy
- **One primary accent color** locked across the entire site. Reserve high saturation strictly for primary CTAs, active indicators, and signature product focal points.
- **No pure `#000000` in dark UI** (use tinted charcoals like `#07080a`, `#0b0c0e`, `#111216`). **No harsh `#000000` ink on white** (use `#1d1d1f` or `#111214`).
- **Ban decorative gradients.** Only use subtle, physically motivated light diffusion (e.g., a soft top ambient radial wash at `5–12%` opacity or a clean wallpaper behind a real app window) or rich matte flat surfaces.

### Hairline Borders & Shadow-Borders
Solid opaque borders (`1px solid #d4d4d8`) look heavy on Retina screens. Use alpha-blended borders or `box-shadow` hairlines so edges adapt cleanly to underlying surfaces:

```css
/* Light mode surface frame (crisp, non-muddy) */
.surface-light {
  background: #ffffff;
  box-shadow:
    0 0 0 1px rgba(0, 0, 0, 0.06),
    0 1px 2px rgba(0, 0, 0, 0.04);
}

/* Elevated desktop window mockup (light canvas) */
.window-light {
  border-radius: 14px;
  box-shadow:
    0 0 0 0.5px rgba(0, 0, 0, 0.12),   /* Crisp physical bezel */
    0 2px 4px rgba(0, 0, 0, 0.04),     /* Tight contact shadow */
    0 12px 32px rgba(0, 0, 0, 0.10),   /* Mid elevation */
    0 32px 64px -12px rgba(0, 0, 0, 0.14); /* Ambient lift */
}

/* Dark mode card with specular top edge (Linear/Stripe pattern) */
.surface-dark {
  background: #121316;
  border: 1px solid rgba(255, 255, 255, 0.08);
  box-shadow:
    0 1px 2px rgba(0, 0, 0, 0.40),
    0 8px 24px rgba(0, 0, 0, 0.24),
    inset 0 1px 0 rgba(255, 255, 255, 0.06); /* Subtle overhead light */
}
```

### Elevation Restraint
- **Zero shadows** on headings, flat bento cards, and static text blocks.
- **Multi-layered shadows** only where physical separation is real: floating desktop windows, overlapping UI popovers, or active interactive cards. Always pair a tight contact shadow with a soft ambient spread.

### Optical Alignment
- Human vision weights geometric boxes unevenly: nudge asymmetric glyphs (play triangles, right-arrows, chevrons, leading button icons) by `0.5px–2px` so they look centered, not merely mathematically centered.
- Align text baselines cleanly across inline badges, shortcuts (`⌘K`), and icons.

---

## 5. Motion & Micro-Interaction Craft

Derived from Rauno Freiberg (*Web Interface Guidelines*) and Emil Kowalski (*animations.dev*):

### Timing & Easing Rules
- **Animate only `transform` and `opacity`.** Never write `transition: all ...` (causes sluggish layout thrashing and accidental animations on theme/resize changes).
- **Speed creates perceived quality:**
  - Hover / press / toggle feedback: `120ms–180ms`
  - Menus, tooltips, tab indicators, UI reveals: `180ms–260ms`
  - Larger drawer/panel choreography: `260ms–350ms` (rarely exceed `400ms`)
- **Use strong ease-out for entrances & responses:** `cubic-bezier(0.23, 1, 0.32, 1)` or `cubic-bezier(0.16, 1, 0.3, 1)` (fast immediate response, calm settle). Avoid default CSS `ease` or `linear` on UI movement.
- **Never animate from `scale(0)`.** Scale entrances from `0.95–0.98` combined with `opacity: 0` (and optional `4–8px` `translateY`) so elements materialize with physical weight.
- **Tactile press feedback:** Subtle `transform: scale(0.97)` on `:active` for primary buttons gives immediate desktop-grade responsiveness.
- **Theme switches must never animate.** Switching light/dark mode should snap instantaneously without accidental color-fade transitions.
- **Honor reduced motion:** Wrap non-essential motion in `@media (prefers-reduced-motion: no-preference)` or reduce to instant opacity fades.

### Invisible Interaction Checklist
- Clicking a `<label>` always focuses its input; hit targets meet comfortable click/touch ergonomics (`≥ 36–40px` height on primary actions).
- Distinct, intentional `:focus-visible` rings (never `outline: none` without a clear replacement).
- Zero layout shift (CLS = 0) on image/font load or state toggles (reserve aspect ratios; use `tabular-nums` for dynamic counters).
- Power-user credibility: render realistic styled keyboard shortcuts (`⌘K`, `⌥Space`) and interactive micro-demos (real clickable tabs, live toggles) where they clarify the product faster than prose.

---

## 6. The Anti-AI-Slop Banlist

Reject any section or component exhibiting these statistical LLM defaults:

| Banned AI-Slop Pattern | Studio Replacement |
| :--- | :--- |
| Neon purple/indigo-to-cyan gradients on dark slate (`from-purple-500 to-indigo-500`) | Matte tonal neutral surfaces + 1 disciplined brand accent color |
| Floating blurred gradient orbs/blobs behind every section | Clean negative space or subtle, single-source top ambient light |
| Generic hero stack: pulsing "NEW / BETA" pill + centered gradient H1 + 2 buttons + floating fake SaaS cards | One clear visual idea: crisp headline, tight lead, primary action, commanding authentic product UI |
| Uniform 3-column grid of identical cards with an icon in a pastel rounded square | Asymmetric bento layout, real cropped UI vignettes, or crisp typographic spec rows |
| Gratuitous glassmorphism (`backdrop-blur`) on static cards with muddy shadows | Solid tonal surfaces separated by `rgba` hairlines or subtle background step contrast |
| Unadjusted headline tracking (`letter-spacing: 0` on `56px` type) | Systematic negative display tracking (`-0.025em` to `-0.035em`) |
| Uniform padding everywhere (`p-6`, `gap-4`, `py-12` on every section) | Contrasting macro whitespace (`96–160px` chapter breaks) vs. tight micro groupings |
| Arbitrary mixed border radii (`rounded-2xl` next to `rounded-md` with no nesting math) | Strict radius scale obeying `R_outer = R_inner + padding` |
| `transition: all 0.3s ease` and bouncy `scale(0)` pop-ins | Explicit `transform`/`opacity` transitions (`150–240ms`, ease-out, `scale(0.96→1)`) |
| Filler SaaS copy ("Supercharge your workflow with seamless synergy") | Concrete, honest product language naming real capabilities and user outcomes |

---

## 7. Pre-Ship Studio Craft Audit (10-Point Gate)

1. **Squint test:** Blur your eyes—does each viewport have exactly one unmistakable focal point?
2. **Product authenticity:** Does every product frame show realistic content, crisp macOS/desktop chrome, and legible hierarchy at 1x and 2x?
3. **Typography optics:** Are all headings ≥ 28px tightly tracked (`-0.02em` to `-0.035em`), balanced, and paired with `1.05–1.18` leading?
4. **Prose measure:** Is all body copy constrained to `55–68ch` (`≤ 640px`) with `1.45–1.55` line height?
5. **Chroma lock:** Is there only one primary accent color across the entire page?
6. **Surface discipline:** Are borders semi-transparent hairlines rather than harsh opaque strokes, and are shadows reserved strictly for physically elevated elements?
7. **Concentric radii:** Do all nested containers satisfy `R_outer = R_inner + padding`?
8. **Motion audit:** Zero `transition: all`, zero `scale(0)`, all micro-interactions ≤ 260ms on `transform`/`opacity`, reduced-motion respected?
9. **Optical alignment:** Are icons in buttons, pills, badges, and keycaps visually centered to the pixel?
10. **Zero slop check:** No purple-blue AI gradients, no generic 3-card icon-box grids, no decorative "BETA" pills, no buzzword copy?

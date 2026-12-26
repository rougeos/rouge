# Live values for scenes drawn in Rust (a proposal, T295's second stage)

**State: open** (T295). Nothing of it is built.

What a design round on a scene (the lock screen's gold, the liquid pill) needs so that a
remark shows in seconds instead of after a native build, what it takes, and an estimate.

## Where it stands

A scene takes its numbers as props, by name (`<SceneView name="gold" params={{ rays: 1.2 }} />`,
[scenes.md](../scenes.md)). A change of a number is a commit like any other: the scene is drawn with
it in the next frame, no build. What needs a build is everything else in the scene's Rust and WGSL:
the constants written in the shader (`gold.wgsl`, `liquid.wgsl`), the motion worked out in Rust
(`liquid.rs`), and any new number. The shaders are WGSL compiled for Metal when the pipeline is
made, at run time, from text built into the module (`include_str!`).

An entry's knobs (`useKnobs`, `packages/canvas/src/knobs.ts`) already give an entry values that a
tool can set (`kit-canvas knobs rays=1.4`), with a schema (a value, and for a knob a list of
options), and they go back to their defaults when another entry opens.

## The proposal

1. **Sliders in the focused canvas, bound to the entry's knobs.** A knob gains a range
   (`knob(1, { min: 0, max: 3, step: 0.05 })`); the focused canvas shows, under the stage or in a
   tab of the thread panel, a control per knob of the shown entry: a slider for a number with a
   range, a switch for a boolean, a pop-up for options. An entry of a scene declares its numbers
   as knobs and passes them to `params`. Moving a slider changes the scene in the next frame. Words
   and controls follow the design notes (small controls; nothing changes on hover).
   About half a day, with the canvas entries and a check that a knob's change reaches the scene.

2. **Values written back.** A button "Send these values" posts the knobs that differ from the
   entry's defaults to the task's thread as the owner's message (`rays 1.4, shine 0.8`), so the
   agent receives them through `thread wait` and writes them into the code (the entry's defaults,
   or the scene's own defaults in `scene.rs` and scenes.md). Nothing writes to source files from
   the window: the agent stays the one that edits the code. About two hours.

3. **The constants that matter, made numbers.** For each scene in a round, the agent moves the
   constants the owner is tuning out of the shader into its numbers (a uniform, a row in the scene's
   table, a clamp). That is the scene's own work, a few at a time as the owner asks: about an hour
   for the first few of a scene.

4. **Shaders loaded again without a build (development only).** With `KIT_SCENE_SHADERS=<the
   worktree's kit/crates/backend-rune/src/scene>` set by the preview's script, the backend reads a
   scene's WGSL from that folder instead of the text built in, and when the file's time changes it
   makes the pipeline again before the next frame; a file that does not compile keeps the last good
   pipeline and logs the error with its line (naga's message), which the agent reads in the
   preview's log. A shipped build does not read the variable. A change to a shader then shows in
   about a second, like a TSX save. Changes to the Rust around it (the passes, `liquid.rs`'s motion)
   still need a build. About a day, with the macOS test VM's GPU for the check (scenes are plain
   without a GPU, so Linux pictures do not show them).

In all, about two days for 1, 2 and 4; 3 as each scene needs it.

## What it needs from others

- The renderer: nothing; the pipelines are ours (`crates/backend-rune/src/scene.rs`).
- The owner: whether the sliders sit under the stage or in the panel beside the thread.

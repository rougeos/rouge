export const css = /* css */ `
:root { --bg: #f4f2f7; --card: #ffffff; --ink: #1d1b22; --muted: #6d6878; --accent: #c2185b; --line: #e6e2ec; }
html, body { margin: 0; height: 100%; background: var(--bg); color: var(--ink);
  font-family: "Noto Sans", "Noto Sans Arabic", "Noto Sans Hebrew", "Noto Sans CJK SC", sans-serif; font-size: 14px; }
#root { height: 100%; }
.app { display: flex; flex-direction: column; height: 100%; padding: 14px; box-sizing: border-box; gap: 12px; }
.tabbar { display: flex; gap: 4px; padding: 4px; background: #e9e5ef; border-radius: 12px; }
.tab { flex-grow: 1; border: none; background: transparent; padding: 7px 10px; border-radius: 9px; color: var(--muted); font-size: 13px; }
.tab.on { background: var(--card); color: var(--ink); box-shadow: 0 1px 3px rgba(40, 20, 60, 0.18); }
.card { background: var(--card); border-radius: 16px; padding: 16px; box-shadow: 0 8px 24px rgba(40, 20, 60, 0.12), 0 1px 2px rgba(40, 20, 60, 0.08);
  display: flex; flex-direction: column; gap: 10px; min-height: 0; }
.grow { flex-grow: 1; }
.right { text-align: right; }
h2 { margin: 0; font-size: 17px; font-weight: 600; }
.muted { color: var(--muted); margin: 0; font-size: 12.5px; }
.row { display: flex; gap: 8px; align-items: center; }
button { font: inherit; border: 1px solid var(--line); background: #faf9fc; color: var(--ink); padding: 7px 14px; border-radius: 10px; }
button:hover { background: #f1eef6; }
button.primary { background: var(--accent); border-color: var(--accent); color: white; }
button.primary:hover { background: #ad1457; }
button.ghost { border-color: transparent; background: transparent; padding: 4px 8px; color: var(--muted); font-size: 12px; }
button.ghost.danger:hover { color: #c62828; background: #fdecec; }
.chip { padding: 3px 10px; border-radius: 999px; font-size: 12px; }
.chip.on { background: #fce4ec; border-color: #f8bbd0; color: var(--accent); }
.field { font: inherit; border: 1px solid var(--line); border-radius: 10px; padding: 8px 10px; background: #fcfbfe; }
.field:focus { border-color: var(--accent); }
.scroll { overflow-y: auto; flex-grow: 1; min-height: 0; border: 1px solid var(--line); border-radius: 12px; }
.item { display: flex; padding: 8px 12px; border-bottom: 1px solid #f1eef5; }
.item:hover { background: #f8f6fb; }
.item.selected { background: #fce4ec; }
.task { display: flex; align-items: center; gap: 8px; padding: 6px 10px; border-bottom: 1px solid #f1eef5; }
.task.done .title { color: var(--muted); text-decoration: line-through; }
.check { width: 24px; height: 24px; padding: 0; border-radius: 7px; font-size: 13px; color: white; }
.task.done .check { background: var(--accent); border-color: var(--accent); }
.badge { font-size: 10.5px; color: var(--muted); background: #f1eef5; padding: 1px 6px; border-radius: 6px; }
.small { font-size: 12px; }
`;

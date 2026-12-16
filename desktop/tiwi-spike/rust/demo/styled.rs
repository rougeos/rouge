//! The task row and the button of the Rune demo, written with `styled!` next to their
//! builder-chain originals (tasks.rs `task_row`, main.rs `button`). DEMO_STYLED=1 switches the
//! demo to these; both must draw the same thing and give the same accessibility tree.
//!
//! The colours are the demo theme's (Rune's `tok` theme), declared as tokens with a light and a
//! dark value in `tailwind.css` next to the crate's Cargo.toml.

use std::rc::Rc;
use std::sync::OnceLock;

use rune::{El, memo};
use tw_rune::{TextEl, ViewEl};
use tw_style::styled;

use crate::model::{self, Task};
use crate::State;

pub fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("DEMO_STYLED").is_some())
}

thread_local! {
    static DARK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// The original `button(key, label, theme)` gets a theme, not the appearance; the view records it.
pub fn set_dark(d: bool) { DARK.with(|c| c.set(d)) }
pub fn dark() -> bool { DARK.with(|c| c.get()) }

styled! {
    /// A row of the task list.
    TaskRow = view "flex w-full h-[34px] px-2 gap-2.5 items-center rounded-lg bg-transparent hover:bg-hover" {
        selected: "bg-accent-row",
    }

    /// The row's check box.
    Check = view "size-4.5 rounded-[5px] bg-control-off" {
        done: "bg-accent",
    }

    TaskTitle = text "text-[13px] grow shrink truncate text-ink" {
        done: "text-ink-secondary",
    }

    /// The demo's button: a card-coloured pill, darker on hover and press.
    pub Button = view "flex px-3 py-1.5 rounded-lg bg-card hover:bg-hover active:bg-press" {
        selected: "bg-accent-tab",
    }

    pub ButtonLabel = text "text-[12px] font-medium text-ink"
}

pub fn task_row(task: &Rc<Task>, selected: bool, dark: bool) -> El {
    let id = task.id;
    let task = task.clone();
    memo(format!("task-{id}"), (crate::rc_ptr(&task), selected, dark), move || {
        let check = Check::new().done(task.done).el(dark)
            .key(format!("check-{id}")).role("checkbox").label(format!("Done: {}", task.title))
            .checked(task.done).focusable(true)
            .on_press(move |s: &mut State| {
                let done = s.tasks.rows().iter().find(|t| t.id == id).is_some_and(|t| t.done);
                model::set_done(&s.db, id, !done);
                s.sync();
            });
        TaskRow::new().selected(selected).el(dark)
            .key(format!("task-{id}")).role("listitem").focusable(true)
            .on_press(move |s: &mut State| { model::select_task(&s.db, Some(id)); s.sync() })
            .child(check)
            .child(TaskTitle::new().done(task.done).text(dark, task.title.clone()))
    })
}

pub fn button(key: impl Into<String>, label: &str, dark: bool) -> El {
    Button::new().el(dark)
        .key(key.into()).role("button").label(label).focusable(true).press_on_return()
        .child(ButtonLabel::new().text(dark, label.to_string()))
}

//! Step 3: the data-driven screens. The view is a function of query results; the only state
//! outside the database is text being typed (drafts), seeded from the row once.

use std::rc::Rc;

use rune::tok::{self, Theme, type_};
use rune::{Color, Cx, El, GrowthSpec, ScrollSpec, Tx, col, el, memo, row, text, text_input};

use crate::model::{self, Task, UiState};
use crate::{State, button};

pub fn screen(s: &State, ui: &UiState, t: Theme, cx: &mut Cx<State>) -> El {
    let dark = cx.system_dark();
    let new_task = text_input(&s.new_task, type_::BODY).color(t.text).key("new-task").label("New task").single_line()
        .placeholder("New task, press Return", t.text_secondary)
        .w_full().px(10.0).py(6.0).radius(8.0).fill(t.card).border(1.0, t.separator)
        .on_edit(|s: &mut State| &mut s.new_task)
        .on_submit(|s: &mut State, _tx: &mut Tx| submit_new_task(s));
    // macOS: the same field as a hosted NSTextField when the native toggle is on.
    #[cfg(target_os = "macos")]
    let new_task = match (&s.nat.new_task, s.ns.native_tasks) {
        (Some(n), true) => crate::nativeui::native_text(s, n, &s.new_task, "new-task-native", t, &crate::nativeui::look(t, dark), t.card, None),
        _ => new_task,
    };
    let native_toggle = button("native-fields", if s.ns.native_tasks { "Fields: AppKit" } else { "Fields: Rune" }, t)
        .role("switch").checked(s.ns.native_tasks)
        .on_press(|s: &mut State| s.ns.native_tasks = !s.ns.native_tasks);
    let filters = ["all", "open", "done"].into_iter().fold(row().key("filters").role("radiogroup").label("Filter").gap(4.0), |r, f| {
        let on = ui.filter == f;
        r.child(button(format!("filter-{f}"), f, t).role("radio").checked(on)
            .fill(if on { tok::accent(0, dark).alpha(0.25) } else { t.card })
            .on_press(move |s: &mut State| { model::set_filter(&s.db, f); s.sync() }))
    });
    let selected = ui.selected_task;
    // One-row change cost: every row is a memo keyed by id; its version is the row's identity
    // (the Rc from the live query) and whether it is selected, so unchanged rows are reused.
    let list = s.tasks.rows().iter().fold(col().key("task-list").role("list").gap(2.0), |c, task| {
        c.child(task_row(task, selected == Some(task.id), t, dark))
    });
    let detail = match selected.and_then(|id| s.tasks.rows().iter().find(|r| r.id == id).cloned()) {
        Some(task) => detail(s, &task, t, dark),
        None => col().child(text("Select a task").color(t.text_secondary)),
    };
    col().gap(10.0).h_full().min_h(0.0)
        .child(row().gap(12.0).center_y().child(text("Tasks").role("heading").level(1).font(type_::TITLE).color(t.text)).child(native_toggle))
        .child(text(format!("{} open of {} · {}", s.open_count, s.total_count, s.db.path().display())).key("task-summary").font(type_::LABEL).color(t.text_secondary))
        .child(row().gap(16.0).grow(1.0).min_h(0.0).w_full()
            .child(col().gap(8.0).w(460.0).h_full().min_h(0.0).padding(12.0).radius(12.0).fill(t.card)
                .child(new_task).child(filters)
                .child(list.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0).w_full()))
            .child(col().key("detail").gap(8.0).grow(1.0).h_full().padding(12.0).radius(12.0).fill(t.card).child(detail)))
}

fn task_row(task: &Rc<Task>, selected: bool, t: Theme, dark: bool) -> El {
    let id = task.id;
    let task = task.clone();
    memo(format!("task-{id}"), (crate::rc_ptr(&task), selected, dark), move || {
        if std::env::var_os("DEMO_TRACE").is_some() { eprintln!("build task-row {id}") }
        let accent = tok::accent(0, dark);
        let check = el().key(format!("check-{id}")).role("checkbox").label(format!("Done: {}", task.title))
            .checked(task.done).focusable(true).size(18.0, 18.0).radius(5.0)
            .fill(if task.done { accent } else { t.control_off })
            .on_press(move |s: &mut State| {
                let done = s.tasks.rows().iter().find(|t| t.id == id).is_some_and(|t| t.done);
                model::set_done(&s.db, id, !done);
                s.sync();
            });
        row().key(format!("task-{id}")).role("listitem").focusable(true).w_full().h(34.0).px(8.0).gap(10.0).center_y()
            .radius(8.0).fill(if selected { accent.alpha(0.18) } else { Color::TRANSPARENT }).hover_fill(t.hover)
            .on_press(move |s: &mut State| { model::select_task(&s.db, Some(id)); s.sync() })
            .child(check)
            .child(text(task.title.clone()).font(type_::BODY).grow(1.0).shrink().truncate()
                .color(if task.done { t.text_secondary } else { t.text }))
    })
}

pub fn submit_new_task(s: &mut State) {
    let title = s.new_task.text.trim().to_string();
    if title.is_empty() { return }
    model::add_task(&s.db, &title);
    s.new_task.replace_text("");
    s.sync();
}

pub fn save_draft(s: &mut State) {
    let Some(id) = s.ui().selected_task else { return };
    let (title, notes) = (s.draft_title.text.clone(), s.draft_notes.text.clone());
    model::save_task_text(&s.db, id, &title, &notes);
    s.sync();
}

fn detail(s: &State, task: &Task, t: Theme, dark: bool) -> El {
    let id = task.id;
    let save = move |s: &mut State| {
        let (title, notes) = (s.draft_title.text.clone(), s.draft_notes.text.clone());
        model::save_task_text(&s.db, id, &title, &notes);
        s.sync();
    };
    let title_field = text_input(&s.draft_title, type_::BODY).color(t.text).key("draft-title").label("Title").single_line().w_full()
            .px(10.0).py(6.0).radius(8.0).fill(t.bg).border(1.0, t.separator)
            .on_edit(|s: &mut State| &mut s.draft_title)
            .on_submit(move |s: &mut State, _tx: &mut Tx| save(s));
    let notes_field = text_input(&s.draft_notes, type_::BODY).color(t.text).key("draft-notes").label("Notes").w_full().min_h(120.0)
            .px(10.0).py(6.0).radius(8.0).fill(t.bg).border(1.0, t.separator)
            .on_edit(|s: &mut State| &mut s.draft_notes);
    #[cfg(target_os = "macos")]
    let (title_field, notes_field) = match (&s.nat.title, &s.nat.notes, s.ns.native_tasks) {
        (Some(a), Some(b), true) => {
            let lk = crate::nativeui::look(t, dark);
            (crate::nativeui::native_text(s, a, &s.draft_title, "draft-title-native", t, &lk, t.bg, None),
             crate::nativeui::native_text(s, b, &s.draft_notes, "draft-notes-native", t, &lk, t.bg, Some(120.0)))
        }
        _ => (title_field, notes_field),
    };
    let _ = dark;
    col().gap(8.0)
        .child(text("Title").font(type_::LABEL).color(t.text_secondary))
        .child(title_field)
        .child(text("Notes").font(type_::LABEL).color(t.text_secondary))
        .child(notes_field)
        .child(row().gap(8.0)
            .child(button("save", "Save", t).on_press(move |s: &mut State| save(s)))
            .child(button("delete", "Delete", t).on_press(move |s: &mut State| { model::delete_task(&s.db, id); s.sync() })))
}

/// The 10,000-row list: `virtual_rows` mounts only the visible rows.
pub fn big_list(s: &State, t: Theme) -> El {
    let n = s.items.rows().len();
    col().gap(8.0).h_full().min_h(0.0)
        .child(text(format!("{n} rows from SQLite; click a row to bump its value")).font(type_::LABEL).color(t.text_secondary))
        .child(col().key("big-scroll").w_full().grow(1.0).min_h(0.0).radius(12.0).fill(t.card).scroll(ScrollSpec::default()).child(col().key("big-list").role("list").w_full()
            .growth(GrowthSpec::default())
            .virtual_rows(n, 28.0,
                |s: &State, i| format!("item-{}", s.items.rows()[i].id).into(),
                move |s: &State, i| {
                    let it = s.items.rows()[i].clone();
                    let id = it.id;
                    row().h(28.0).px(12.0).gap(12.0).center_y().role("listitem").hover_fill(t.hover)
                        .on_press(move |s: &mut State| { model::bump_item(&s.db, id); s.sync() })
                        .child(text(it.label.clone()).font(type_::BODY).color(t.text).w(120.0))
                        .child(text(it.value.to_string()).font(type_::BODY).color(t.text_secondary))
                })
            .virtual_rows_version(s.items.revision)))
}

// Minimal app for the uniform benchmark: one label and one button, like gtk-min and the other
// candidates' minimal apps.
use day::prelude::*;

fn main() {
    dayspike::bench_app_id();
    day::launch(dayspike::window_options(), || {
        let count = Signal::new(0i64);
        column((
            label(move || format!("Clicked {} times", count.get())).id(id!(min_label)),
            button("Click me")
                .action(move || count.update(|c| *c += 1))
                .id(id!(min_button)),
        ))
        .spacing(Space::M)
        .padding(Space::L)
    });
}

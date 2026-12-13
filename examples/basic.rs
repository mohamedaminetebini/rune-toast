//! `cargo run --example basic`

use rune::{AppSpec, Cx, El, Tx, col, row, text};
use rune_toast::{Theme, Toast, Toasts};

#[derive(Default)]
struct State {
    toasts: Toasts<State>,
}

fn button(key: &str, make: fn() -> Toast<State>) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(key.to_owned())
        .focusable(true)
        .px(12.0)
        .h(32.0)
        .center()
        .radius(8.0)
        .fill(Theme::default().button)
        .child(text(key.to_owned()).color(Theme::default().text))
        .on_press(move |s: &mut State| s.toasts.show(make()))
}

fn view(state: &State, _: &mut Cx<State>) -> El {
    let toast = rune_toast::view(&state.toasts, |s| &mut s.toasts, &Theme::default());
    col()
        .w_full()
        .h_full()
        .px(24.0)
        .py(24.0)
        .gap(12.0)
        .items_start()
        .child(button("Notice", || Toast::new("Saved")))
        .child(button("With a button", || {
            Toast::new("Deleted").action("Undo", |s, _| s.toasts.show(Toast::new("Brought back")))
        }))
        .child(button("Error", || Toast::error("The file could not be written: disk is full.")))
        .children(toast)
}

fn poll(state: &mut State, now: f64, tx: &mut Tx) -> bool {
    state.toasts.tick(now, tx)
}

fn main() {
    rune::run(AppSpec::<State> {
        poll: Some(poll),
        scenes: &[("shown", |s| {
            s.toasts.show(Toast::new("Deleted the draft").action("Undo", |_, _| {}));
        })],
        ..AppSpec::new("rune-toast", (600.0, 400.0), State::default, view)
    });
}

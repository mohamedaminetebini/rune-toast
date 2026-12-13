//! `cargo run --example basic`

use rune::{AppSpec, Cx, El, Tx, col, row, text};
use rune_toast::{Position, Theme, Toast, Toasts};

#[derive(Default)]
struct State {
    toasts: Toasts<State>,
    light: bool,
}

fn button(key: &str, theme: Theme, press: fn(&mut State)) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(key.to_owned())
        .focusable(true)
        .px(12.0)
        .h(32.0)
        .center()
        .radius(8.0)
        .fill(theme.button)
        .child(text(key.to_owned()).color(theme.text))
        .on_press(press)
}

fn view(state: &State, _: &mut Cx<State>) -> El {
    let theme = Theme::of(!state.light);
    let page = rune::tok::theme(!state.light).bg;
    col()
        .w_full()
        .h_full()
        .fill(page)
        .px(24.0)
        .py(24.0)
        .gap(12.0)
        .items_start()
        .child(button("Notice", theme, |s| s.toasts.show(Toast::new("Saved"))))
        .child(button("With a button", theme, |s| {
            s.toasts.show(Toast::new("Deleted").action("Undo", |s, _| {
                s.toasts.show(Toast::new("Brought back"));
            }))
        }))
        .child(button("Error", theme, |s| {
            s.toasts.show(Toast::error("The file could not be written: disk is full."))
        }))
        .child(button("Next position", theme, |s| {
            let at = Position::ALL.iter().position(|&p| p == s.toasts.position).unwrap_or(0);
            s.toasts.position = Position::ALL[(at + 1) % Position::ALL.len()];
            s.toasts.show(Toast::new(format!("{:?}", s.toasts.position)));
        }))
        .child(button("Light or dark", theme, |s| s.light = !s.light))
        .children(rune_toast::view(&state.toasts, |s| &mut s.toasts, &theme))
}

fn poll(state: &mut State, now: f64, tx: &mut Tx) -> bool {
    state.toasts.tick(now, tx)
}

fn main() {
    rune::run(AppSpec::<State> {
        poll: Some(poll),
        scenes: &[
            ("shown", |s| {
                s.toasts.show(Toast::new("Deleted the draft").action("Undo", |_, _| {}));
            }),
            ("light", |s| {
                s.light = true;
                s.toasts.position = Position::TopCenter;
                s.toasts.show(Toast::new("Deleted the draft").action("Undo", |_, _| {}));
            }),
        ],
        ..AppSpec::new("rune-toast", (600.0, 400.0), State::default, view)
    });
}

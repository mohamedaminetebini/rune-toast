//! A toast for [Rune](https://github.com/anomalyco/rune): a short notice that leaves by itself,
//! with at most one thing to do about it.
//!
//! Keep a [`Toasts`] in your state, call [`Toasts::tick`] from your app's `poll`, and place what
//! [`view`] returns wherever you like.

use std::time::Duration;

use rune::color::hex;
use rune::{Color, El, TextStyle, Tx, row, text};

/// An error takes longer to read than a notice, so it stays at least this long.
const ERROR_SECS: f64 = 8.0;

/// What a toast's button does.
pub type Act<S> = fn(&mut S, &mut Tx);

/// One notice.
pub struct Toast<S> {
    text: String,
    action: Option<(String, Act<S>)>,
    secs: Option<f64>,
    error: bool,
}

impl<S> Toast<S> {
    /// A notice that stays for the time chosen in [`Toasts::secs`].
    pub fn new(text: impl Into<String>) -> Self {
        Toast { text: text.into(), action: None, secs: None, error: false }
    }

    /// Something that went wrong: marked, wrapped, and shown for at least eight seconds.
    pub fn error(text: impl Into<String>) -> Self {
        Toast { error: true, ..Toast::new(text) }
    }

    /// Adds a button. Pressing it takes the toast away, then runs `act`.
    pub fn action(mut self, name: impl Into<String>, act: Act<S>) -> Self {
        self.action = Some((name.into(), act));
        self
    }

    /// Stays for this long instead of the usual time.
    pub fn secs(mut self, secs: f64) -> Self {
        self.secs = Some(secs);
        self
    }

    /// Stays until it is dismissed.
    pub fn sticky(self) -> Self {
        self.secs(f64::INFINITY)
    }
}

/// The toast on screen, if any, and how long toasts stay.
pub struct Toasts<S> {
    /// How long a toast stays, in seconds, unless it says otherwise.
    pub secs: f64,
    current: Option<Toast<S>>,
    /// When the current one leaves; unset until the first tick, and again while held.
    until: Option<f64>,
    held: bool,
}

impl<S> Default for Toasts<S> {
    fn default() -> Self {
        Toasts::new(5.0)
    }
}

impl<S> Toasts<S> {
    pub fn new(secs: f64) -> Self {
        Toasts { secs, current: None, until: None, held: false }
    }

    /// Shows it in place of any other.
    pub fn show(&mut self, toast: Toast<S>) {
        self.current = Some(toast);
        self.until = None;
        self.held = false;
    }

    pub fn dismiss(&mut self) {
        self.current = None;
    }

    /// The text of the toast on screen.
    pub fn showing(&self) -> Option<&str> {
        self.current.as_ref().map(|t| t.text.as_str())
    }

    /// Takes the toast away once its time is up, and asks to be woken then. `now` is the time
    /// your `poll` is given. `true` when the screen changed.
    pub fn tick(&mut self, now: f64, tx: &mut Tx) -> bool {
        let Some(toast) = &self.current else {
            return false;
        };
        if self.held {
            self.until = None;
            return false;
        }
        let usual = if toast.error { self.secs.max(ERROR_SECS) } else { self.secs };
        let until = *self.until.get_or_insert(now + toast.secs.unwrap_or(usual));
        if until.is_infinite() {
            return false;
        }
        if now < until {
            tx.wake_after(Duration::from_secs_f64(until - now));
            return false;
        }
        self.current = None;
        true
    }
}

/// How a toast looks.
#[derive(Clone, Copy)]
pub struct Theme {
    pub width: f32,
    pub fill: Color,
    pub border: Color,
    pub error: Color,
    pub text: Color,
    pub muted: Color,
    pub button: Color,
    pub radius: f32,
}

impl Default for Theme {
    fn default() -> Self {
        let colour = |code| hex(code).unwrap_or(Color::WHITE);
        Theme {
            width: 340.0,
            fill: colour("#262626"),
            border: colour("#4a4a4a"),
            error: colour("#f28b82"),
            text: colour("#f2f2f2"),
            muted: colour("#a8a8a8"),
            button: colour("#363636"),
            radius: 12.0,
        }
    }
}

/// The toast on screen, if any. `of` finds the [`Toasts`] in your state again when it is pressed.
///
/// The element is [`Theme::width`] wide and as tall as its text needs. It is keyed `toast`, its
/// button `toast-action` and its cross `toast-close`.
pub fn view<S: 'static>(
    toasts: &Toasts<S>,
    of: fn(&mut S) -> &mut Toasts<S>,
    theme: &Theme,
) -> Option<El> {
    let toast = toasts.current.as_ref()?;
    let style = |weight| TextStyle::new(13.0, weight);
    let close = row()
        .key("toast-close")
        .role("button")
        .label("Dismiss")
        .focusable(true)
        .size(24.0, 24.0)
        .center()
        .radius(8.0)
        .hover_fill(theme.button)
        .child(text("✕".to_owned()).font(style(400.0)).color(theme.muted))
        .on_press(move |s: &mut S| of(s).dismiss());
    let button = toast.action.as_ref().map(|(name, act)| {
        let act = *act;
        row()
            .key("toast-action")
            .role("button")
            .label(name.clone())
            .focusable(true)
            .h(32.0)
            .px(12.0)
            .center()
            .radius(8.0)
            .fill(theme.button)
            .hover_fill(theme.border)
            .child(text(name.clone()).font(style(500.0)).color(theme.text))
            .on_press(move |s: &mut S, tx: &mut Tx| {
                of(s).dismiss();
                act(s, tx);
            })
    });
    let words = text(toast.text.clone()).color(theme.text);
    let words = if toast.error {
        words.font(style(400.0)).wrap_anywhere().max_lines(6)
    } else {
        words.font(style(500.0)).truncate()
    };
    Some(
        row()
            .key("toast")
            .role(if toast.error { "alert" } else { "status" })
            .w(theme.width)
            .min_h(48.0)
            .py(8.0)
            .px(12.0)
            .gap(8.0)
            .items_center()
            .radius(theme.radius)
            .fill(theme.fill)
            .border(1.0, if toast.error { theme.error } else { theme.border })
            .hit()
            // It does not leave from under the pointer.
            .on_hover_change(move |s: &mut S, over, _| of(s).held = over)
            .child(words.grow(1.0).min_w(0.0))
            .children(button)
            .child(close),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime, col, el};

    #[derive(Default)]
    struct State {
        toasts: Toasts<State>,
        undone: bool,
    }

    fn of(s: &mut State) -> &mut Toasts<State> {
        &mut s.toasts
    }

    fn screen(s: &State, _: &mut Cx<State>) -> El {
        col().size(600.0, 400.0).child(el()).children(view(&s.toasts, of, &Theme::default()))
    }

    fn app() -> Runtime<State> {
        let env = Env { system_dark: true, scale: 1.0 };
        let mut rt = Runtime::new(State::default(), screen, (600.0, 400.0), env);
        settle(&mut rt);
        rt
    }

    fn settle(rt: &mut Runtime<State>) {
        for _ in 0..30 {
            rt.frame(1.0 / 60.0);
        }
    }

    fn click(rt: &mut Runtime<State>, key: &str) {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element {key}"));
        rt.pointer_move(x, y);
        settle(rt);
        rt.pointer_down(x, y);
        settle(rt);
        rt.pointer_up(x, y);
        settle(rt);
    }

    #[test]
    fn the_button_runs_its_action_and_takes_the_toast_away() {
        let mut rt = app();
        rt.update(|s, _| {
            s.toasts.show(Toast::new("Deleted").action("Undo", |s, _| s.undone = true))
        });
        settle(&mut rt);
        click(&mut rt, "toast-action");
        assert!(rt.state.undone);
        assert_eq!(rt.state.toasts.showing(), None);
    }

    #[test]
    fn the_cross_dismisses() {
        let mut rt = app();
        rt.update(|s, _| s.toasts.show(Toast::new("Saved")));
        settle(&mut rt);
        click(&mut rt, "toast-close");
        assert!(rt.find("toast").is_none());
    }

    #[test]
    fn each_toast_leaves_when_its_time_is_up() {
        let mut rt = app();
        rt.update(|s, tx| {
            s.toasts.secs = 3.0;
            s.toasts.show(Toast::new("usual"));
            assert!(!s.toasts.tick(10.0, tx) && !s.toasts.tick(12.9, tx));
            assert!(s.toasts.tick(13.0, tx));
            s.toasts.show(Toast::new("its own").secs(1.0));
            assert!(!s.toasts.tick(0.0, tx) && s.toasts.tick(1.0, tx));
            s.toasts.show(Toast::error("failed"));
            assert!(!s.toasts.tick(0.0, tx) && !s.toasts.tick(7.9, tx));
            assert!(s.toasts.tick(8.0, tx));
            s.toasts.show(Toast::new("stays").sticky());
            assert!(!s.toasts.tick(0.0, tx) && !s.toasts.tick(1e9, tx));
            assert_eq!(s.toasts.showing(), Some("stays"));
        });
    }
}

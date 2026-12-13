//! A toast for [Rune](https://github.com/anomalyco/rune): a short notice that leaves by itself,
//! with at most one thing to do about it.
//!
//! Keep a [`Toasts`] in your state, call [`Toasts::tick`] from your app's `poll`, and add what
//! [`view`] returns as the last child of your root element.

use std::time::Duration;

use rune::color::oklch;
use rune::tok;
use rune::{Color, El, Family, TextStyle, Tx, col, row, text};

/// An error takes longer to read than a notice, so it stays at least this long.
const ERROR_SECS: f64 = 8.0;

/// What a toast's button does.
pub type Act<S> = fn(&mut S, &mut Tx);

/// Where toasts appear.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Position {
    TopLeft,
    TopCenter,
    TopRight,
    CenterLeft,
    Center,
    CenterRight,
    BottomLeft,
    BottomCenter,
    #[default]
    BottomRight,
}

impl Position {
    /// Every position, row by row from the top left.
    pub const ALL: [Position; 9] = [
        Position::TopLeft,
        Position::TopCenter,
        Position::TopRight,
        Position::CenterLeft,
        Position::Center,
        Position::CenterRight,
        Position::BottomLeft,
        Position::BottomCenter,
        Position::BottomRight,
    ];

    /// Which third of the window, across and down: 0, 1 or 2.
    fn cell(self) -> (usize, usize) {
        let at = self as usize;
        (at % 3, at / 3)
    }
}

/// One notice.
pub struct Toast<S> {
    text: String,
    action: Option<(String, Act<S>)>,
    secs: Option<f64>,
    error: bool,
    position: Option<Position>,
}

impl<S> Toast<S> {
    /// A notice that stays for the time chosen in [`Toasts::secs`].
    pub fn new(text: impl Into<String>) -> Self {
        Toast { text: text.into(), action: None, secs: None, error: false, position: None }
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

    /// Appears here instead of the usual place.
    pub fn at(mut self, position: Position) -> Self {
        self.position = Some(position);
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
    /// Where toasts appear, unless one says otherwise.
    pub position: Position,
    /// The space between a toast and the edge it sits by.
    pub margin: f32,
    /// Room taken by your own bars, to stay clear of: top, right, bottom, left.
    pub insets: [f32; 4],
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
        Toasts {
            secs,
            position: Position::default(),
            margin: 16.0,
            insets: [0.0; 4],
            current: None,
            until: None,
            held: false,
        }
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

/// How a toast looks. Pass another one to [`view`] and it changes at once, so it can follow your
/// app's theme: start from [`Theme::light`], [`Theme::dark`] or [`Theme::of`] and set any field.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub width: f32,
    pub radius: f32,
    pub fill: Color,
    pub border: Color,
    pub border_width: f32,
    /// The border of an error.
    pub error: Color,
    pub text: Color,
    /// The cross.
    pub muted: Color,
    /// The action button, and what it turns to under the pointer.
    pub button: Color,
    pub button_hover: Color,
    pub button_text: Color,
    pub family: Family,
}

impl Theme {
    /// Rune's own light or dark colours. `Theme::of(cx.system_dark())` follows the system.
    pub fn of(dark: bool) -> Self {
        let t = tok::theme(dark);
        let ink = if dark { Color::WHITE } else { Color::BLACK };
        Theme {
            width: 340.0,
            radius: 12.0,
            fill: t.card,
            border: ink.alpha(0.16),
            border_width: 1.0,
            error: if dark { oklch(0.75, 0.14, 25.0) } else { oklch(0.55, 0.19, 25.0) },
            text: t.text,
            muted: t.text_secondary,
            button: ink.alpha(0.08),
            button_hover: ink.alpha(0.14),
            button_text: t.text,
            family: Family::Sans,
        }
    }

    pub fn light() -> Self {
        Theme::of(false)
    }

    pub fn dark() -> Self {
        Theme::of(true)
    }
}

impl Default for Theme {
    fn default() -> Self {
        Theme::dark()
    }
}

/// The toast on screen, if any, in its place. `of` finds the [`Toasts`] in your state again when it
/// is pressed.
///
/// What comes back covers its parent and lets the pointer through everywhere but the toast: add it
/// as the last child of your root element. The toast is keyed `toast`, its button `toast-action`
/// and its cross `toast-close`.
pub fn view<S: 'static>(
    toasts: &Toasts<S>,
    of: fn(&mut S) -> &mut Toasts<S>,
    theme: &Theme,
) -> Option<El> {
    let toast = toasts.current.as_ref()?;
    let family = theme.family;
    let style = move |weight| TextStyle::new(13.0, weight).family(family);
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
            .hover_fill(theme.button_hover)
            .child(text(name.clone()).font(style(500.0)).color(theme.button_text))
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
    let card = row()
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
        .border(theme.border_width, if toast.error { theme.error } else { theme.border })
        .hit()
        // It does not leave from under the pointer.
        .on_hover_change(move |s: &mut S, over, _| of(s).held = over)
        .child(words.grow(1.0).min_w(0.0))
        .children(button)
        .child(close);
    let (across, down) = toast.position.unwrap_or(toasts.position).cell();
    let [top, right, bottom, left] = toasts.insets.map(|inset| inset + toasts.margin);
    let layer = col().absolute(0.0, 0.0).w_full().h_full().pt(top).pr(right).pb(bottom).pl(left);
    let layer = match across {
        0 => layer.items_start(),
        1 => layer.items_center(),
        _ => layer.items_end(),
    };
    let layer = match down {
        0 => layer.justify_start(),
        1 => layer.justify_center(),
        _ => layer.justify_end(),
    };
    Some(layer.child(card))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime, el};

    #[derive(Default)]
    struct State {
        toasts: Toasts<State>,
        undone: bool,
        pressed: bool,
    }

    fn of(s: &mut State) -> &mut Toasts<State> {
        &mut s.toasts
    }

    fn screen(s: &State, _: &mut Cx<State>) -> El {
        // A button in the middle, under the toasts' layer.
        let under = el()
            .key("under")
            .role("button")
            .size(60.0, 30.0)
            .on_press(|s: &mut State| s.pressed = true);
        col().size(600.0, 400.0).center().child(under).children(view(
            &s.toasts,
            of,
            &Theme::default(),
        ))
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
    fn each_position_puts_it_in_its_own_place() {
        let mut rt = app();
        for position in Position::ALL {
            rt.update(|s, _| s.toasts.show(Toast::new("here").at(position)));
            settle(&mut rt);
            let (x, y) = rt.find("toast").unwrap();
            let (across, down) = position.cell();
            assert!((x - [186.0, 300.0, 414.0][across]).abs() < 2.0, "{position:?} x {x}");
            assert!((y - [40.0, 200.0, 360.0][down]).abs() < 2.0, "{position:?} y {y}");
        }
        rt.update(|s, _| {
            s.toasts.position = Position::TopRight;
            s.toasts.insets = [50.0, 0.0, 0.0, 0.0];
            s.toasts.show(Toast::new("usual"));
        });
        settle(&mut rt);
        let (x, y) = rt.find("toast").unwrap();
        assert!((x - 414.0).abs() < 2.0 && (y - 90.0).abs() < 2.0, "{x} {y}");
    }

    #[test]
    fn the_rest_of_the_window_still_takes_the_pointer() {
        let mut rt = app();
        rt.update(|s, _| s.toasts.show(Toast::new("in the corner")));
        settle(&mut rt);
        click(&mut rt, "under");
        assert!(rt.state.pressed);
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

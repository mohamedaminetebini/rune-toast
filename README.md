# rune-toast

Toast notices for [Rune](https://github.com/anomalyco/rune), the GPU-rendered Rust UI framework.
Not affiliated with Rune.

- One notice at a time, with an optional button
- Leaves after a time you choose, for all toasts or for one
- Error style, and sticky toasts that stay until dismissed
- Stays while the pointer is on it
- Nine positions, for all toasts or for one, clear of your own bars
- Light, dark or your own colours, following your app as it changes

**Status:** early (0.1). The API may change between minor versions.

## Install

```toml
[dependencies]
rune = { git = "https://github.com/anomalyco/rune", rev = "0832da482613392483fbe383465cf6ed15ac66f5" }
rune-toast = { git = "https://github.com/mohamedaminetebini/rune-toast" }

# Cargo does not pass on a dependency's patches, so Rune's must be repeated in your
# workspace root, at the same `rev`.
[patch.crates-io]
winit = { git = "https://github.com/anomalyco/rune", rev = "0832da482613392483fbe383465cf6ed15ac66f5" }
sctk-adwaita = { git = "https://github.com/anomalyco/rune", rev = "0832da482613392483fbe383465cf6ed15ac66f5" }
parley_engine = { git = "https://github.com/anomalyco/rune", rev = "0832da482613392483fbe383465cf6ed15ac66f5" }
wgpu-hal = { git = "https://github.com/anomalyco/rune", rev = "0832da482613392483fbe383465cf6ed15ac66f5" }
naga = { git = "https://github.com/anomalyco/rune", rev = "0832da482613392483fbe383465cf6ed15ac66f5" }
```

## Use

Keep a `Toasts` in your state, and tick it from the app's `poll`:

```rust
use rune_toast::{Theme, Toast, Toasts};

struct State {
    toasts: Toasts<State>,
}

// Show one, from anywhere you have the state.
state.toasts.show(Toast::new("Deleted").action("Undo", |s, _| s.restore()));
state.toasts.show(Toast::new("Saved").secs(3.0));
state.toasts.show(Toast::error("Could not save").sticky());

// In poll, so it can leave.
state.toasts.tick(now, tx)

// In view, as the last child of your root element.
root.children(rune_toast::view(&state.toasts, |s| &mut s.toasts, &Theme::of(cx.system_dark())))
```

## Position

```rust
state.toasts.position = Position::TopCenter;           // all toasts
state.toasts.show(Toast::new("Here").at(Position::Center)); // only this one
state.toasts.insets = [48.0, 0.0, 28.0, 0.0];          // stay clear of your bars
```

`TopLeft`, `TopCenter`, `TopRight`, `CenterLeft`, `Center`, `CenterRight`, `BottomLeft`,
`BottomCenter`, `BottomRight` (the default).

## Theme

The theme is read each time the view is built, so pick it from your state:

```rust
let theme = Theme::of(!state.light);                       // Rune's light or dark
let mine = Theme { fill: brand.surface, radius: 6.0, ..theme }; // or your own
```

`cargo run --example basic` shows each kind, position and theme.

## License

MIT

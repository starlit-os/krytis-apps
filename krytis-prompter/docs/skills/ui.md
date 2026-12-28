# GTK user interface

## Layer shell

On a compositor supporting wlr-layer-shell, the window is an overlay layer
surface with exclusive keyboard mode and namespace `krytis-prompter`. With no
anchors, the compositor centers its natural-size surface. This keeps the prompt
above fullscreen windows and routes keyboard input to it.

Layer shell is a requirement. Without it the daemon exits with status 1 and an
error naming `wlr-layer-shell`, before it claims the bus name, so the caller's
activation fails at once. Don't add a normal-window fallback: it can open behind a
fullscreen window or without the keyboard, and nothing on Krytis exercises it.
`tests/startup.rs` checks the exit on `gtk4-broadwayd`, a display GTK can open that
has no layer shell. Missing theming is never a reason to exit.

`mise run live-check` is the visual proof: it launches the actual binary on a
private bus and asks the operator to type a fixed phrase. Check placement,
exclusive keyboard focus, password masking, Cancel/Escape, colors, labels without
underscores and idle exit. Headless tests cover the protocol, not the surface.

## The live check in a container

Use `mise run live-check` directly on Krytis images that ship the prompter
development files (#2215 in Krytis). The native check uses the host libraries.
Run `pkg-config --cflags --libs gtk4 gtk4-layer-shell-0 gcr-4` to diagnose
missing dependencies. If that works but Cargo invokes a different resolver,
check the PKG_CONFIG default in the Cargo user configuration. Run
`PKG_CONFIG=pkg-config mise run lint ::: test` to use the binary on PATH.
The native live check sets that default itself.

On older images or hosts without these files, `mise run live-check --container` builds
`containers/live-check.Containerfile` (CI's Ubuntu and packages, the Rust from
`mise.toml`) and runs the check there, on the host's compositor. What it needs,
each found the hard way on 2026-11-03:

- **The Wayland socket**, bind-mounted, with `XDG_RUNTIME_DIR` mode 0700 inside.
  Rootless podman's root is the invoking user, so it may connect.
- **The theme inputs.** Without `~/.config/gtk-4.0` (whose `gtk.css` imports
  noctalia's palette) and the host fonts, the dialog renders in the fallback
  palette and the container's default font. It still works, so this is easy to
  mistake for a theming bug. The first run on 2026-11-03 had only the noctalia
  settings mounted, and the operator rightly refused to tick the box. The fonts
  are all four directories the container's fontconfig searches
  (`/usr/share/fonts`, `/usr/local/share/fonts`, `~/.local/share/fonts`,
  `~/.fonts`), each mounted only if it exists on the host; a font in an unmounted
  one is silently substituted.
- **`label=disable`** rather than `:z`/`:Z`, which would relabel the host's socket
  and config files.
- **Its own `CARGO_TARGET_DIR`** under `target/`, so it never invalidates a host
  build, and a named volume for the crate registry.

An unticked box fails the check after the dialog has answered. The dialog then
stays visible and insensitive (§ Prompt behavior) until the test exits: that is
the failed test not calling `StopPrompting`, not a hung daemon.

## Prompt behavior

The dialog persists through one caller session. After an answer it clears both
password entries and becomes insensitive while the caller validates the answer.
A wrong-password `PerformPrompt` reuses it, displays the new warning and enables
it again. `StopPrompting` or caller disappearance destroys it.

`password-new` shows a confirmation entry and strength meter. A mismatch stays in
the dialog and never invokes the protocol callback. Password, confirm, choice
checkbox, Cancel, Escape and window close each answer at most once.

The choice, continue and cancel labels use GTK's access-key syntax: `_OK` means Alt+O,
and `__` is a literal underscore. pinentry-gnome3 sends all three that way, so any
widget showing one needs `use_underline`, which is off by default in GTK 4. The title,
message, description and warning are plain text and must stay so: they can hold a key's
user ID or a file name.

## Theming

The `krytis-theme` crate, at the repository root, holds what Krytis's apps share:
reading noctalia's settings (`Look`), the fallback palettes, and the CSS for cards,
popup shadows and controls. It builds strings and has no GTK dependency. This app's
`src/theme.rs` adds only the dialog's own layout and its fitting to small screens. A
change to the crate doesn't release the prompter, but the next release carries it, so
give it the live check too.

GTK automatically loads the user's GTK4 CSS. noctalia's GTK template defines the
libadwaita-style color names used by the application CSS, at user priority above
the application provider. The application also defines a dark fallback palette,
so it remains legible when noctalia's GTK template is disabled or absent.

Everything else comes from sorted `$XDG_CONFIG_HOME/noctalia/*.toml`, then
`$XDG_STATE_HOME/noctalia/settings.toml`; later values win. Read the files, never
`noctalia msg config-get`: a secret prompt must not depend on a helper process.
They are read again for each new dialog, so there is no file watcher.

| Key | Range | Default | Effect |
| --- | --- | --- | --- |
| `shell.font_family` | | GTK's font | font |
| `shell.corner_radius_scale` | 0–2 | 1 | card and control radii |
| `shell.card_borders`, `shell.input_borders`, `shell.button_borders` | | true | card, entry and button borders |
| `shell.panel.border_width` | 0–20 | 1 | card border width |
| `shell.popup_shadows` | | true | card shadow |
| `shell.shadow.alpha` | 0–1 | 0.55 | card shadow strength |
| `accessibility.high_contrast` | | false | full-strength borders and placeholders |
| `accessibility.ui_scale` | 0.5–2.5 | 1 | text, spacing, icon, radii and dialog width |

Ranges and defaults are noctalia's (`ranges.h` and `config_types.h` in its
source, checked at v5.8.0). Missing, unreadable, mistyped
or non-finite values keep the default. Restrict font names to characters that
cannot escape a CSS string.

- **High contrast needs no palette work here.** noctalia already stretches the
  contrast of the palette its GTK template writes; only the fallback palette has
  its own high-contrast version. A border switched off stays off.
- **Scale widget properties too.** CSS can't reach box spacing, the icon's pixel
  size or the window's default width; they go through `Look::px`.
- **A small screen lowers the scale.** `Dialog::fit` measures the dialog with its
  current texts and lowers the scale until it fits, so no field or button is cut
  off. Don't scroll instead: it hides them. The compositor picks the screen only
  when the surface appears, so the dialog opens at a scale for the smallest screen
  and fits again on `enter-monitor` and `leave-monitor`. An oversized surface
  enters the neighbouring screen too, so the last one entered isn't its own. Call
  `fit` after any text that adds a line.
- **A stylesheet change is measurable only a frame later.** Until the next layout,
  `measure` still answers with the old CSS. The first version of `fit` measured at
  once and left a 1920×480 screen cutting the card off.
- **The surface clips the shadow** at the card's margin. Keep the margin larger
  than the shadow's blur plus its offset, or it ends in a visible hard edge. The
  window's default width includes that margin, so change them together.
- `shell.panel.border_color` is not followed: it names a palette role, and the GTK
  template exports no outline roles.

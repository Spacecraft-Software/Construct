# Platform notes

Facts checked on 2027-01-01. Compositor commands and keyboard tools change
between versions, so confirm them against the installed version.

## Contents

- Window controls without title bars
- Fold and tablet mode
- On-screen keyboard
- Login, lock, and disk unlock
- Web pages
- Testing tools

## Window controls without title bars

Have the bar or panel call the compositor's own control interface:

| Compositor | Close the focused window |
| --- | --- |
| niri | `niri msg action close-window` |
| Sway | `swaymsg kill` |
| Others | The compositor's close or "kill active" action |

- Show the focused window's title beside the close button, so the user knows
  what it will close.
- Check that tapping the bar does not move focus. If it does, the button can
  close the wrong window.
- Keep the keyboard shortcut (niri's default configuration binds `Mod+Q`).
- A gesture may close a window as well, but never instead of the button.
- Keep the bar, or at least one way out, above fullscreen windows (the
  layer-shell overlay layer). Otherwise fullscreen traps a touch user.

## Fold and tablet mode

- A 2-in-1 may report a tablet-mode switch when folded. niri can run commands
  on it with `tablet-mode-on` and `tablet-mode-off` under `switch-events`, for
  example to show a touch bar.
- Confirm the hardware reports it: run `sudo libinput debug-events`, then fold
  and unfold. If nothing appears, keep the touch controls always shown.
- Do not rely on the event at login. It may not fire when the device is
  already folded.

## On-screen keyboard

- Desktops such as GNOME and KDE Plasma have their own keyboard setting. Use it
  before adding another program.
- On wlroots-style compositors, `wvkbd` is one option. Start it hidden
  (`wvkbd-mobintl --hidden`) and let the bar button toggle it with
  `pkill -SIGRTMIN wvkbd-mobintl`.
- Automatic show and hide (`wvkbd-mobintl --auto`) needs a compositor with
  `zwp_input_method_v2` and an app that reports text focus. XWayland apps may
  never trigger it. Only one input method can own a seat, so it can clash with
  Fcitx or IBus. Keep the manual button.
- Check the keyboard over fullscreen windows, not only over tiled ones.

## Login, lock, and disk unlock

These are where a touch-only user gets locked out, so test them first.

- A greeter or lock screen needs its own on-screen keyboard or must be able to
  start one.
- An ordinary on-screen keyboard usually cannot draw over a locked session, so
  pick a lock screen that brings its own.
- A plain Linux virtual console does not turn touches into input. A text
  greeter there needs a hardware keyboard, a console keyboard such as
  `buffyboard`, or a graphical kiosk mode.
- A disk-encryption passphrase prompt needs a touch keyboard too, for example
  `unl0kr`.
- Confirm that a hardware keyboard still works on every one of these screens.

## Web pages

- Target small controls with `@media (any-pointer: coarse)` and set
  `min-width` and `min-height` to 48px, or enlarge the hit area with padding.
- Use `click` or pointer events. Do not put an action behind `mouseover`.
- A control hidden with `opacity: 0` can still be tapped while invisible.
- Set `touch-action` on areas that handle their own dragging.
- Never disable pinch zoom (`user-scalable=no` or `maximum-scale=1`).
- axe-core's `target-size` rule is off by default and checks only the 24px
  floor. Passing it does not mean the targets are comfortable.

## Testing tools

| Need | Tool |
| --- | --- |
| See what the touchscreen reports | `sudo libinput debug-events` |
| See touch positions drawn | `sudo libinput debug-gui` |
| Capture a bug and play it back | `sudo libinput record` and `sudo libinput replay` |
| Measure GTK widgets | GTK Inspector |
| Find small web targets | Browser developer tools, axe-core `target-size` |

If touches land in the wrong place, set which output the touchscreen maps to in
the compositor's input settings.

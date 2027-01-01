---
name: spacecraft-touch-friendly
description: >
  Simple guidelines that keep any interface usable with fingers alone without
  breaking keyboard or mouse use. Use it when you design, build, configure or
  review anything a person may touch: an app or web page, a window manager or
  compositor, a bar, panel or dock, a launcher, greeter, lock screen, kiosk,
  tablet or 2-in-1 setup, touch gestures, or an on-screen keyboard. Use it too
  when a change hides or removes a control (title bars, close buttons, menus),
  adds a hover, right-click, drag, shortcut or gesture-only action, or sets
  control sizes and spacing, even if nobody says "touch". Also use it to write
  touch tests or to fix "I can't do this on the touchscreen". It is a short
  baseline, not a full UI/UX design system.
license: GPL-3.0-or-later
compatibility: >-
  Any model and agent that reads SKILL.md. Guidance only: no tools, network
  access, packages, or scripts needed.
maintainer: Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
website: https://Construct.SpacecraftSoftware.org/
metadata:
  spdx: "SPDX-License-Identifier: GPL-3.0-or-later"
  author: "Mohamed Hammad & Spacecraft Software"
  version: "1.0.0"
  short-description: "Keep interfaces usable with fingers alone"
---

# Touch-friendly

**The goal:** someone with only a finger (no mouse, keyboard folded away) can
do the whole job and get out again, and someone with a keyboard and mouse loses
nothing.

This is a baseline, not a design system. Apply it on top of whatever the
project already follows (Material Design, GNOME HIG, KDE HIG). Where that
system asks for more, do more. Keep advice short and concrete: the point is to
catch dead ends, not to redesign the interface.

## Rules

1. **Every action has something you can see and tap.** Keyboard shortcuts,
   right-click, hover, and gestures are fine as faster routes, never as the
   only one.
2. **Replace a control before you hide it.** Tiling window managers, missing
   title bars, fullscreen, and kiosk modes remove buttons that touch users
   depend on. Closing a window is the usual casualty: put a close button in the
   bar or panel and keep a keyboard shortcut. Check switching windows, leaving
   fullscreen, opening the launcher, changing workspace, and power or lock the
   same way.
3. **The on-screen keyboard is always one tap away.** Put a keyboard button in
   the bar or panel. Showing the keyboard automatically when a text field gets
   focus is a welcome extra, but it fails in some apps, so it does not replace
   the button. The keyboard must not cover the field being typed into, and it
   must work on the login, lock, password, and Wi-Fi prompts. People who use a
   terminal also need Esc, Tab, Ctrl, Alt, Super, and arrow keys.
4. **Make targets big enough for a finger.** Aim for at least 48×48 dp (about
   9 mm on the glass) with 8 dp between targets. The drawing can be smaller
   than the area that responds. In dense desktop layouts, enlarge the
   responding area before you enlarge the control. 24×24 CSS px is the
   accessibility floor (WCAG 2.2 AA), not the goal. Keep destructive targets,
   such as close, away from frequent ones.
5. **Nothing depends on hover.** A finger cannot hover. Anything that hover
   reveals needs a visible control or a tap that shows it.
6. **Never require a drag or several fingers.** Plain scrolling aside, give a
   single-tap alternative: move up and down buttons, a "Move to" menu, size presets, plus and minus
   buttons for sliders and zoom.
7. **Act on release and show a response.** Sliding the finger off before
   lifting cancels. Show the press at once. Destructive actions get undo or a
   confirmation, including power off, restart, and log out from a bar or menu.
8. **Support finger, keyboard, and mouse at the same time.** A 2-in-1 user
   switches between them in the same minute. Do not move things around when the
   input changes. Detect what the device can do (for example
   `any-pointer: coarse`), not its model name. A tablet mode may add controls,
   but must never remove the only route to an action.

## Gestures

Use the meanings people already know, and do not invent new ones for standard
actions.

| Gesture | Meaning | Visible alternative |
| --- | --- | --- |
| Tap | Activate or select | (this is the baseline) |
| Double tap | Open, or zoom | Open button or menu item |
| Touch and hold | Context menu | Menu (⋮) button |
| Touch and hold, then drag | Move an item | "Move to" or arrow buttons |
| One-finger drag | Scroll or pan | Scroll bar or arrows where it matters |
| Swipe on an item | Reveal actions or dismiss | Buttons or menu |
| Pinch | Zoom | Plus and minus buttons |
| Two-finger twist | Rotate | Rotate button |

- Leave the system's gestures alone. Screen edges and three- or four-finger
  gestures often belong to the operating system or compositor, so check which
  ones the target platform reserves before you bind any.
- Add a custom gesture only for something frequent. It must be easy to do,
  different from the others, possible to discover, and backed by a visible
  control.

## Test before you call it done

Run these on real touch hardware. Browser device modes and emulators miss
reach, the hand covering the screen, and most on-screen keyboard problems.

- [ ] **Finger only:** start up, log in, unlock, open an app, type, switch
      apps, close it, lock, and power off. Do not touch a keyboard or mouse.
- [ ] **Keyboard only:** the same list.
- [ ] **Size:** measure the smallest targets with the toolkit inspector or a
      ruler.
- [ ] **Keyboard overlap:** focus the lowest text field. It stays visible, and
      the on-screen keyboard can be dismissed and brought back.
- [ ] **Slide off:** press a button, slide away, lift. Nothing happens.
- [ ] **Edges:** swipe in from each edge. Nothing surprising happens.
- [ ] **Corners:** rotate the screen and attach a second one. Tap the four
      corners of each touchscreen; every touch lands under the finger.
- [ ] **Way out:** from fullscreen, a dialog, and a kiosk view, you can leave
      by finger.

Report each failure as: where it happens, what you tried to do, and which route
is missing. Say which checks you could not run, and never mark a check as
passed because the code looks right.

## More detail

- [`references/platform-notes.md`](references/platform-notes.md): read it for
  Linux window managers and compositors, login and disk-unlock screens, web
  pages, and testing tools.
- [`references/where-guidelines-differ.md`](references/where-guidelines-differ.md):
  read it when Apple, Google, and WCAG give different numbers or advice, or
  when someone asks why a rule here says what it does.

Screen readers, contrast, and other accessibility modes are a separate job; the
`spacecraft-accessibility-support` skill covers them.

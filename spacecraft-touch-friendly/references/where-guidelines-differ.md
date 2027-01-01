# Where the guidelines differ

This skill leans toward Google's Material guidance and borrows from Apple's
touch-on-Mac guidance (October 2026) where it fits. Apple's advice is written
for a laptop that always has a keyboard and trackpad; many Linux touch devices
do not.

| Topic | Apple (touch on Mac) | Google and others | This skill |
| --- | --- | --- | --- |
| Role of touch | Secondary to keyboard and pointer | Android is touch first | A finger alone must be enough; keyboard and mouse keep full use |
| Target size | 36 pt on Mac, which Apple equates to 44 pt on iOS † | 48 dp, about 9 mm, 8 dp apart; WCAG floor 24 CSS px | 48 dp, with 24 px as the floor only |
| Small controls | Enlarge the hit area, not the control | Hit area may extend past the drawing | Agree |
| Layout on touch | Keep layout and sizes the same | Adapts to the screen and input | Keep things where they are; size system controls (bar, keyboard, launcher) for fingers |
| Hidden controls | Tap to reveal, tap again to act † | GNOME: do not rely on hover to reveal actions | Close, back, and keyboard stay visible; tap to reveal only for extras |
| New controls for touch | Avoid redesigning for touch † | No direct rule in the pages read | Add a visible control wherever touch would otherwise have no route |
| Only route | Never touch only | Never gesture or drag only (WCAG 2.5.1, 2.5.7) | No input type is ever the only route |
| On-screen keyboard | Not addressed in the guidance read (a Mac has a physical one) | Part of the system | Required, with a button to open it |

† From Apple's talk as third-party write-ups report it. The transcript itself was
not read.

## Sources

- Apple HIG, Gestures: <https://developer.apple.com/design/human-interface-guidelines/gestures>
- Apple, Design for touch on Mac (talk): <https://developer.apple.com/videos/play/tech-talks/111456/>
- Write-up of that talk: <https://blakecrosley.com/blog/touch-on-mac-for-developers>
- Android, Touch target size: <https://support.google.com/accessibility/android/answer/7101858>
- Android, Gesture navigation: <https://developer.android.com/training/gestures/gesturenav>
- GNOME HIG, Pointer and touch: <https://developer.gnome.org/hig/guidelines/pointer-touch.html>
- WCAG 2.2, Target size (minimum): <https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html>
- WCAG 2.2, Dragging movements: <https://www.w3.org/WAI/WCAG22/Understanding/dragging-movements>

; SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
; SPDX-License-Identifier: GPL-3.0-or-later
;
; GENERATED FROM steelbore.toml — DO NOT EDIT.
;
; Regenerate with:
;     python3 .github/generate-steelbore-scm.py
; CI fails if this file drifts from the TOML (--check).
;
; The Guile mirror of the canonical Steelbore palette contract. It exists
; because Guix evaluates system configuration in plain Guile, which has no
; TOML reader — so Standard §11.6.5's obligations on Steelbore OS (GNU Guix
; System / Ginx) would otherwise require retyping values that §11.4 says are
; read, never retyped. Editing this file instead of the TOML defeats the
; entire point: there would be two sources, and they would drift.
;
; Palette contract version 3.8.0 — The Steelbore Standard §11 (v2.20).

(define-module (steelbore)
  #:export (steelbore-meta
            steelbore-themes
            steelbore-resolution
            steelbore-theme-ref
            steelbore-polarity
            steelbore-counterpart))

;;; Metadata (§11 [meta]).
(define steelbore-meta
  `((version . "3.8.0")
    (date . "2026-12-12T00:00:00Z")
    (standard . "The Steelbore Standard §11 (v2.20)")
    (default-theme . "steelbore")
    (default-dark-theme . "steelbore")
    (default-light-theme . "steelbore-navywhite")
    (mono-theme . "steelbore-mono")
    (palette-family . ("steelbore" "steelbore-classic" "steelbore-blue" "steelbore-magnetar" "steelbore-biolume" "steelbore-navywhite" "tokyonight" "steelbore-hanzosteel" "steelbore-blackpinkpanther" "steelbore-green" "steelbore-greenalt" "steelbore-umbra-cvd"))
    (fidelity-palettes . ("solarized-dark" "solarized-light"))
    ;; §11.6.1 — the themes every application MUST register.
    (registered-set . ("steelbore" "steelbore-high-contrast" "steelbore-blue" "steelbore-blue-high-contrast" "steelbore-magnetar" "steelbore-magnetar-high-contrast" "steelbore-biolume" "steelbore-biolume-high-contrast" "steelbore-navywhite" "steelbore-navywhite-high-contrast" "tokyonight" "tokyonight-high-contrast" "steelbore-hanzosteel" "steelbore-hanzosteel-high-contrast" "steelbore-blackpinkpanther" "steelbore-blackpinkpanther-high-contrast" "steelbore-green" "steelbore-green-high-contrast" "steelbore-greenalt" "steelbore-greenalt-high-contrast" "steelbore-umbra-cvd" "steelbore-umbra-cvd-high-contrast" "steelbore-mono"))
    ;; §11.1.1 / §11.6.1 (v2.18) — the CVD siblings (SHOULD register).
    (cvd-set . ("steelbore-cvd" "steelbore-cvd-high-contrast" "steelbore-navywhite-cvd" "steelbore-navywhite-cvd-high-contrast" "steelbore-blue-cvd" "steelbore-blue-cvd-high-contrast" "steelbore-magnetar-cvd" "steelbore-magnetar-cvd-high-contrast" "steelbore-biolume-cvd" "steelbore-biolume-cvd-high-contrast" "tokyonight-cvd" "tokyonight-cvd-high-contrast" "steelbore-hanzosteel-cvd" "steelbore-hanzosteel-cvd-high-contrast" "steelbore-blackpinkpanther-cvd" "steelbore-blackpinkpanther-cvd-high-contrast" "steelbore-green-cvd" "steelbore-green-cvd-high-contrast" "steelbore-greenalt-cvd" "steelbore-greenalt-cvd-high-contrast"))
    ;; §11.1.1 (v2.19) — CVD-native themes: no sibling, gated like the cvd-set.
    (cvd-native . ("steelbore-umbra-cvd" "steelbore-umbra-cvd-high-contrast"))))

;;; Every theme, as slug -> role alist. Role names are the §11.1 tokens
;;; verbatim; steelbore-mono binds 4-bit ANSI names rather than hex, and
;;; steelbore-classic binds only its legacy six roles (§11.2).
(define steelbore-themes
  `(
    ("solarized-dark"
     .
     (
      ("background" . "#002B36")
      ("surface" . "#073642")
      ("surface-alt" . "#073642")
      ("foreground" . "#839496")
      ("accent" . "#268BD2")
      ("structure" . "#6C71C4")
      ("success" . "#859900")
      ("error" . "#DC322F")
      ("warning" . "#B58900")
      ("focus" . "#2AA198")
      ("border" . "#6C71C4")
      ))
    ("solarized-light"
     .
     (
      ("background" . "#FDF6E3")
      ("surface" . "#EEE8D5")
      ("surface-alt" . "#EEE8D5")
      ("foreground" . "#657B83")
      ("accent" . "#268BD2")
      ("structure" . "#6C71C4")
      ("success" . "#859900")
      ("error" . "#DC322F")
      ("warning" . "#B58900")
      ("focus" . "#2AA198")
      ("border" . "#6C71C4")
      ))
    ("steelbore"
     .
     (
      ("background" . "#000027")
      ("surface" . "#0E2A47")
      ("surface-alt" . "#0B1A12")
      ("foreground" . "#D9DEE5")
      ("accent" . "#FF5E00")
      ("structure" . "#8A6CFF")
      ("success" . "#B4FF00")
      ("error" . "#FF3B3B")
      ("warning" . "#E445FF")
      ("focus" . "#B4FF00")
      ("border" . "#8A6CFF")
      ))
    ("steelbore-biolume"
     .
     (
      ("background" . "#0C1A2B")
      ("surface" . "#1B2630")
      ("surface-alt" . "#05070A")
      ("foreground" . "#C7D2D9")
      ("accent" . "#B6FF3B")
      ("structure" . "#00F0FF")
      ("success" . "#00B39A")
      ("error" . "#FF6B6B")
      ("warning" . "#FFC857")
      ("focus" . "#B6FF3B")
      ("border" . "#00F0FF")
      ))
    ("steelbore-biolume-cvd"
     .
     (
      ("background" . "#0C1A2B")
      ("surface" . "#1B2630")
      ("surface-alt" . "#05070A")
      ("foreground" . "#C7D2D9")
      ("accent" . "#B6FF3B")
      ("structure" . "#00F0FF")
      ("success" . "#00B39A")
      ("error" . "#F46867")
      ("warning" . "#EDC88C")
      ("focus" . "#B6FF3B")
      ("border" . "#00F0FF")
      ))
    ("steelbore-biolume-cvd-high-contrast"
     .
     (
      ("background" . "#0C1A2B")
      ("surface" . "#1B2630")
      ("surface-alt" . "#05070A")
      ("foreground" . "#C7D2D9")
      ("accent" . "#B6FF3B")
      ("structure" . "#00F0FF")
      ("success" . "#39BEB0")
      ("error" . "#F8817D")
      ("warning" . "#F9DAA6")
      ("focus" . "#B6FF3B")
      ("border" . "#00F0FF")
      ))
    ("steelbore-biolume-high-contrast"
     .
     (
      ("background" . "#0C1A2B")
      ("surface" . "#1B2630")
      ("surface-alt" . "#05070A")
      ("foreground" . "#C7D2D9")
      ("accent" . "#B6FF3B")
      ("structure" . "#00F0FF")
      ("success" . "#2FD3BB")
      ("error" . "#FF8F8F")
      ("warning" . "#FFC857")
      ("focus" . "#B6FF3B")
      ("border" . "#00F0FF")
      ))
    ("steelbore-blackpinkpanther"
     .
     (
      ("background" . "#000000")
      ("surface" . "#2E0020")
      ("surface-alt" . "#18000E")
      ("foreground" . "#FFFFFF")
      ("accent" . "#F400A1")
      ("structure" . "#FF46AA")
      ("success" . "#5BE49B")
      ("error" . "#FF6B6B")
      ("warning" . "#FFC857")
      ("focus" . "#F400A1")
      ("border" . "#FF46AA")
      ))
    ("steelbore-blackpinkpanther-cvd"
     .
     (
      ("background" . "#000000")
      ("surface" . "#2E0020")
      ("surface-alt" . "#18000E")
      ("foreground" . "#FFFFFF")
      ("accent" . "#F634AC")
      ("structure" . "#FF30A2")
      ("success" . "#6CEFB5")
      ("error" . "#EE8C75")
      ("warning" . "#FFC857")
      ("focus" . "#F400A1")
      ("border" . "#FF30A2")
      ))
    ("steelbore-blackpinkpanther-cvd-high-contrast"
     .
     (
      ("background" . "#000000")
      ("surface" . "#2E0020")
      ("surface-alt" . "#18000E")
      ("foreground" . "#FFFFFF")
      ("accent" . "#FF73D3")
      ("structure" . "#FF7AC9")
      ("success" . "#5BE49B")
      ("error" . "#FF5F50")
      ("warning" . "#FFC43C")
      ("focus" . "#FF5FC0")
      ("border" . "#FF7AC9")
      ))
    ("steelbore-blackpinkpanther-high-contrast"
     .
     (
      ("background" . "#000000")
      ("surface" . "#2E0020")
      ("surface-alt" . "#18000E")
      ("foreground" . "#FFFFFF")
      ("accent" . "#FF5FC0")
      ("structure" . "#FF70BE")
      ("success" . "#5BE49B")
      ("error" . "#FF6B6B")
      ("warning" . "#FFC857")
      ("focus" . "#FF5FC0")
      ("border" . "#FF70BE")
      ))
    ("steelbore-blue"
     .
     (
      ("background" . "#0A1024")
      ("surface" . "#0F1728")
      ("surface-alt" . "#1B2436")
      ("foreground" . "#E6F0FF")
      ("accent" . "#0066FF")
      ("structure" . "#3390FF")
      ("success" . "#28C76F")
      ("error" . "#FF6B6B")
      ("warning" . "#FFC857")
      ("focus" . "#FF8A4B")
      ("border" . "#3390FF")
      ))
    ("steelbore-blue-cvd"
     .
     (
      ("background" . "#0A1024")
      ("surface" . "#0F1728")
      ("surface-alt" . "#1B2436")
      ("foreground" . "#E6F0FF")
      ("accent" . "#5C82FF")
      ("structure" . "#3390FF")
      ("success" . "#28C796")
      ("error" . "#FF6B6B")
      ("warning" . "#FFC857")
      ("focus" . "#FF8A4B")
      ("border" . "#3390FF")
      ))
    ("steelbore-blue-cvd-high-contrast"
     .
     (
      ("background" . "#0A1024")
      ("surface" . "#0F1728")
      ("surface-alt" . "#1B2436")
      ("foreground" . "#E6F0FF")
      ("accent" . "#79B4FF")
      ("structure" . "#66A3FF")
      ("success" . "#70AE59")
      ("error" . "#FF99A3")
      ("warning" . "#FFCF5E")
      ("focus" . "#FF8A4B")
      ("border" . "#66A3FF")
      ))
    ("steelbore-blue-high-contrast"
     .
     (
      ("background" . "#0A1024")
      ("surface" . "#0F1728")
      ("surface-alt" . "#1B2436")
      ("foreground" . "#E6F0FF")
      ("accent" . "#79B4FF")
      ("structure" . "#66A3FF")
      ("success" . "#28C76F")
      ("error" . "#FF8F8F")
      ("warning" . "#FFC857")
      ("focus" . "#FF8A4B")
      ("border" . "#66A3FF")
      ))
    ("steelbore-classic"
     .
     (
      ("background" . "#000027")
      ("foreground" . "#D98E32")
      ("accent" . "#4B7EB0")
      ("success" . "#50FA7B")
      ("error" . "#FF5C5C")
      ("info" . "#8BE9FD")
      ))
    ("steelbore-classic-high-contrast"
     .
     (
      ("background" . "#000027")
      ("foreground" . "#D98E32")
      ("accent" . "#7FAEDC")
      ("success" . "#50FA7B")
      ("error" . "#FF8080")
      ("info" . "#8BE9FD")
      ))
    ("steelbore-cvd"
     .
     (
      ("background" . "#000027")
      ("surface" . "#0E2A47")
      ("surface-alt" . "#0B1A12")
      ("foreground" . "#D9DEE5")
      ("accent" . "#4DAEFF")
      ("structure" . "#B3A1FF")
      ("success" . "#1AFDC6")
      ("error" . "#F47B7A")
      ("warning" . "#FFC857")
      ("focus" . "#B4FF00")
      ("border" . "#B3A1FF")
      ))
    ("steelbore-cvd-high-contrast"
     .
     (
      ("background" . "#000027")
      ("surface" . "#0E2A47")
      ("surface-alt" . "#0B1A12")
      ("foreground" . "#D9DEE5")
      ("accent" . "#4DAEFF")
      ("structure" . "#7E91F9")
      ("success" . "#1AFDC6")
      ("error" . "#F08089")
      ("warning" . "#FAE471")
      ("focus" . "#B4FF00")
      ("border" . "#7E91F9")
      ))
    ("steelbore-green"
     .
     (
      ("background" . "#0D0208")
      ("surface" . "#08180C")
      ("surface-alt" . "#030303")
      ("foreground" . "#00FF41")
      ("accent" . "#E8FFF0")
      ("structure" . "#1CA152")
      ("success" . "#00AD15")
      ("error" . "#FF6B6B")
      ("warning" . "#FFC857")
      ("focus" . "#E8FFF0")
      ("border" . "#1CA152")
      ))
    ("steelbore-green-cvd"
     .
     (
      ("background" . "#0D0208")
      ("surface" . "#08180C")
      ("surface-alt" . "#030303")
      ("foreground" . "#00FF41")
      ("accent" . "#E8FFF0")
      ("structure" . "#22975B")
      ("success" . "#76A519")
      ("error" . "#FB7081")
      ("warning" . "#FFC857")
      ("focus" . "#E8FFF0")
      ("border" . "#22975B")
      ))
    ("steelbore-green-cvd-high-contrast"
     .
     (
      ("background" . "#0D0208")
      ("surface" . "#08180C")
      ("surface-alt" . "#030303")
      ("foreground" . "#00FF41")
      ("accent" . "#E8FFF0")
      ("structure" . "#81E1AE")
      ("success" . "#00B81C")
      ("error" . "#DB7A95")
      ("warning" . "#FFD86E")
      ("focus" . "#E8FFF0")
      ("border" . "#81E1AE")
      ))
    ("steelbore-green-high-contrast"
     .
     (
      ("background" . "#0D0208")
      ("surface" . "#08180C")
      ("surface-alt" . "#030303")
      ("foreground" . "#00FF41")
      ("accent" . "#E8FFF0")
      ("structure" . "#25B85F")
      ("success" . "#00B81C")
      ("error" . "#FF6B6B")
      ("warning" . "#FFC857")
      ("focus" . "#E8FFF0")
      ("border" . "#25B85F")
      ))
    ("steelbore-greenalt"
     .
     (
      ("background" . "#0D0208")
      ("surface" . "#08180C")
      ("surface-alt" . "#030303")
      ("foreground" . "#D7F5E0")
      ("accent" . "#00FF41")
      ("structure" . "#1CA152")
      ("success" . "#00AD15")
      ("error" . "#FF6B6B")
      ("warning" . "#FFC857")
      ("focus" . "#00FF41")
      ("border" . "#1CA152")
      ))
    ("steelbore-greenalt-cvd"
     .
     (
      ("background" . "#0D0208")
      ("surface" . "#08180C")
      ("surface-alt" . "#030303")
      ("foreground" . "#D7F5E0")
      ("accent" . "#02FE14")
      ("structure" . "#598A4F")
      ("success" . "#00AD15")
      ("error" . "#FC7881")
      ("warning" . "#F9D7A4")
      ("focus" . "#00FF41")
      ("border" . "#598A4F")
      ))
    ("steelbore-greenalt-cvd-high-contrast"
     .
     (
      ("background" . "#0D0208")
      ("surface" . "#08180C")
      ("surface-alt" . "#030303")
      ("foreground" . "#D7F5E0")
      ("accent" . "#04FD07")
      ("structure" . "#8DC9AD")
      ("success" . "#03B004")
      ("error" . "#FF7A7F")
      ("warning" . "#FFE3A8")
      ("focus" . "#00FF41")
      ("border" . "#8DC9AD")
      ))
    ("steelbore-greenalt-high-contrast"
     .
     (
      ("background" . "#0D0208")
      ("surface" . "#08180C")
      ("surface-alt" . "#030303")
      ("foreground" . "#D7F5E0")
      ("accent" . "#00FF41")
      ("structure" . "#25B85F")
      ("success" . "#00B81C")
      ("error" . "#FF6B6B")
      ("warning" . "#FFC857")
      ("focus" . "#00FF41")
      ("border" . "#25B85F")
      ))
    ("steelbore-hanzosteel"
     .
     (
      ("background" . "#000000")
      ("surface" . "#1C1811")
      ("surface-alt" . "#0C0A06")
      ("foreground" . "#F5F0E6")
      ("accent" . "#FCD612")
      ("structure" . "#F4B900")
      ("success" . "#5BE49B")
      ("error" . "#F04A44")
      ("warning" . "#F7D02A")
      ("focus" . "#FCD612")
      ("border" . "#F4B900")
      ))
    ("steelbore-hanzosteel-cvd"
     .
     (
      ("background" . "#000000")
      ("surface" . "#1C1811")
      ("surface-alt" . "#0C0A06")
      ("foreground" . "#F5F0E6")
      ("accent" . "#FFF68F")
      ("structure" . "#D7DE4C")
      ("success" . "#79FBCB")
      ("error" . "#F0544A")
      ("warning" . "#D2BA87")
      ("focus" . "#FCD612")
      ("border" . "#D7DE4C")
      ))
    ("steelbore-hanzosteel-cvd-high-contrast"
     .
     (
      ("background" . "#000000")
      ("surface" . "#1C1811")
      ("surface-alt" . "#0C0A06")
      ("foreground" . "#F5F0E6")
      ("accent" . "#FFF898")
      ("structure" . "#B69917")
      ("success" . "#6AEEC0")
      ("error" . "#FD8986")
      ("warning" . "#ECC706")
      ("focus" . "#FCD612")
      ("border" . "#B69917")
      ))
    ("steelbore-hanzosteel-high-contrast"
     .
     (
      ("background" . "#000000")
      ("surface" . "#1C1811")
      ("surface-alt" . "#0C0A06")
      ("foreground" . "#F5F0E6")
      ("accent" . "#FCD612")
      ("structure" . "#F4B900")
      ("success" . "#5BE49B")
      ("error" . "#FF8F8F")
      ("warning" . "#F7D02A")
      ("focus" . "#FCD612")
      ("border" . "#F4B900")
      ))
    ("steelbore-high-contrast"
     .
     (
      ("background" . "#000027")
      ("surface" . "#0E2A47")
      ("surface-alt" . "#0B1A12")
      ("foreground" . "#D9DEE5")
      ("accent" . "#FF8A3D")
      ("structure" . "#B3A1FF")
      ("success" . "#B4FF00")
      ("error" . "#FF7A7A")
      ("warning" . "#EE7BFF")
      ("focus" . "#B4FF00")
      ("border" . "#B3A1FF")
      ))
    ("steelbore-magnetar"
     .
     (
      ("background" . "#141418")
      ("surface" . "#1E1E22")
      ("surface-alt" . "#28282D")
      ("foreground" . "#FFFFFF")
      ("accent" . "#E445FF")
      ("structure" . "#FC8AFF")
      ("success" . "#5BE49B")
      ("error" . "#FF6B6B")
      ("warning" . "#FFC857")
      ("focus" . "#FDBBFF")
      ("border" . "#FC8AFF")
      ))
    ("steelbore-magnetar-cvd"
     .
     (
      ("background" . "#141418")
      ("surface" . "#1E1E22")
      ("surface-alt" . "#28282D")
      ("foreground" . "#FFFFFF")
      ("accent" . "#E445FF")
      ("structure" . "#FC8AFF")
      ("success" . "#65E6A9")
      ("error" . "#FF6B6B")
      ("warning" . "#FFC857")
      ("focus" . "#FDBBFF")
      ("border" . "#FC8AFF")
      ))
    ("steelbore-magnetar-cvd-high-contrast"
     .
     (
      ("background" . "#141418")
      ("surface" . "#1E1E22")
      ("surface-alt" . "#28282D")
      ("foreground" . "#FFFFFF")
      ("accent" . "#F07BFF")
      ("structure" . "#FC8AFF")
      ("success" . "#6CF2B8")
      ("error" . "#FD7B7C")
      ("warning" . "#FFC857")
      ("focus" . "#FDBBFF")
      ("border" . "#FC8AFF")
      ))
    ("steelbore-magnetar-high-contrast"
     .
     (
      ("background" . "#141418")
      ("surface" . "#1E1E22")
      ("surface-alt" . "#28282D")
      ("foreground" . "#FFFFFF")
      ("accent" . "#F07BFF")
      ("structure" . "#FC8AFF")
      ("success" . "#5BE49B")
      ("error" . "#FF8F8F")
      ("warning" . "#FFC857")
      ("focus" . "#FDBBFF")
      ("border" . "#FC8AFF")
      ))
    ("steelbore-mono"
     .
     (
      ("background" . "default")
      ("foreground" . "default")
      ("accent" . "bright-white")
      ("structure" . "blue")
      ("success" . "green")
      ("error" . "red")
      ("warning" . "yellow")
      ("focus" . "reverse-video")
      ("border" . "default")
      ))
    ("steelbore-navywhite"
     .
     (
      ("background" . "#E7E5E0")
      ("surface" . "#F4F3F1")
      ("surface-alt" . "#D4D2CD")
      ("foreground" . "#111827")
      ("accent" . "#2A5580")
      ("structure" . "#1C2433")
      ("success" . "#2A6349")
      ("error" . "#93211F")
      ("warning" . "#6F4E0C")
      ("focus" . "#2A5580")
      ("border" . "#1C2433")
      ))
    ("steelbore-navywhite-cvd"
     .
     (
      ("background" . "#E7E5E0")
      ("surface" . "#F4F3F1")
      ("surface-alt" . "#D4D2CD")
      ("foreground" . "#111827")
      ("accent" . "#1F2A6B")
      ("structure" . "#1C2433")
      ("success" . "#075F63")
      ("error" . "#B11A3A")
      ("warning" . "#4F3A00")
      ("focus" . "#1F2A6B")
      ("border" . "#1C2433")
      ))
    ("steelbore-navywhite-cvd-high-contrast"
     .
     (
      ("background" . "#E7E5E0")
      ("surface" . "#F4F3F1")
      ("surface-alt" . "#D4D2CD")
      ("foreground" . "#111827")
      ("accent" . "#392EB5")
      ("structure" . "#1E003E")
      ("success" . "#013630")
      ("error" . "#940051")
      ("warning" . "#4B3D1B")
      ("focus" . "#392EB5")
      ("border" . "#1E003E")
      ))
    ("steelbore-navywhite-high-contrast"
     .
     (
      ("background" . "#E7E5E0")
      ("surface" . "#F4F3F1")
      ("surface-alt" . "#D4D2CD")
      ("foreground" . "#111827")
      ("accent" . "#1F4A73")
      ("structure" . "#1C2433")
      ("success" . "#16452F")
      ("error" . "#7E1C1A")
      ("warning" . "#5A3F09")
      ("focus" . "#1F4A73")
      ("border" . "#1C2433")
      ))
    ("steelbore-umbra-cvd"
     .
     (
      ("background" . "#05070F")
      ("surface" . "#121A30")
      ("surface-alt" . "#03040A")
      ("foreground" . "#F1F5FB")
      ("accent" . "#A5E0FF")
      ("structure" . "#5B8DEF")
      ("success" . "#09C086")
      ("error" . "#F66B4F")
      ("warning" . "#FFC857")
      ("focus" . "#09C086")
      ("border" . "#5B8DEF")
      ))
    ("steelbore-umbra-cvd-high-contrast"
     .
     (
      ("background" . "#05070F")
      ("surface" . "#121A30")
      ("surface-alt" . "#03040A")
      ("foreground" . "#F1F5FB")
      ("accent" . "#A5E0FF")
      ("structure" . "#7C95F2")
      ("success" . "#09C086")
      ("error" . "#F6754F")
      ("warning" . "#FFC857")
      ("focus" . "#09C086")
      ("border" . "#7C95F2")
      ))
    ("tokyonight"
     .
     (
      ("background" . "#1A1B26")
      ("surface" . "#24283B")
      ("surface-alt" . "#16161E")
      ("foreground" . "#C0CAF5")
      ("accent" . "#7AA2F7")
      ("structure" . "#BB9AF7")
      ("success" . "#9ECE6A")
      ("error" . "#F7768E")
      ("warning" . "#E0AF68")
      ("focus" . "#7DCFFF")
      ("border" . "#BB9AF7")
      ))
    ("tokyonight-cvd"
     .
     (
      ("background" . "#1A1B26")
      ("surface" . "#24283B")
      ("surface-alt" . "#16161E")
      ("foreground" . "#C0CAF5")
      ("accent" . "#7AA2F7")
      ("structure" . "#BB9AF7")
      ("success" . "#B3E364")
      ("error" . "#E77998")
      ("warning" . "#C3A270")
      ("focus" . "#7DCFFF")
      ("border" . "#BB9AF7")
      ))
    ("tokyonight-cvd-high-contrast"
     .
     (
      ("background" . "#1A1B26")
      ("surface" . "#24283B")
      ("surface-alt" . "#16161E")
      ("foreground" . "#C0CAF5")
      ("accent" . "#97B6F9")
      ("structure" . "#BB9AF7")
      ("success" . "#BBEE64")
      ("error" . "#F998AA")
      ("warning" . "#C4AE71")
      ("focus" . "#7DCFFF")
      ("border" . "#BB9AF7")
      ))
    ("tokyonight-high-contrast"
     .
     (
      ("background" . "#1A1B26")
      ("surface" . "#24283B")
      ("surface-alt" . "#16161E")
      ("foreground" . "#C0CAF5")
      ("accent" . "#97B6F9")
      ("structure" . "#BB9AF7")
      ("success" . "#9ECE6A")
      ("error" . "#F998AA")
      ("warning" . "#E0AF68")
      ("focus" . "#7DCFFF")
      ("border" . "#BB9AF7")
      ))
    ))

;;; §11.6 — system theme resolution. Slugs and paths only; never a color.
(define steelbore-resolution
  `((env-var . "SPACECRAFT_THEME")
    (system-file . "/etc/steelbore/theme.toml")
    (user-file . "$XDG_CONFIG_HOME/steelbore/theme.toml")
    (registry . "/etc/steelbore/themes.json")
    (polarity
     .
     (
      ("solarized-dark" . "dark")
      ("solarized-light" . "light")
      ("steelbore" . "dark")
      ("steelbore-biolume" . "dark")
      ("steelbore-blackpinkpanther" . "dark")
      ("steelbore-blue" . "dark")
      ("steelbore-classic" . "dark")
      ("steelbore-green" . "dark")
      ("steelbore-greenalt" . "dark")
      ("steelbore-hanzosteel" . "dark")
      ("steelbore-magnetar" . "dark")
      ("steelbore-navywhite" . "light")
      ("steelbore-umbra-cvd" . "dark")
      ("tokyonight" . "dark")
      ))
    (pair
     .
     (
      ("solarized-dark" . "solarized-light")
      ("solarized-light" . "solarized-dark")
      ("steelbore" . "steelbore-navywhite")
      ("steelbore-biolume" . "steelbore-navywhite")
      ("steelbore-blackpinkpanther" . "steelbore-navywhite")
      ("steelbore-blue" . "steelbore-navywhite")
      ("steelbore-classic" . "steelbore-navywhite")
      ("steelbore-green" . "steelbore-navywhite")
      ("steelbore-greenalt" . "steelbore-navywhite")
      ("steelbore-hanzosteel" . "steelbore-navywhite")
      ("steelbore-magnetar" . "steelbore-navywhite")
      ("steelbore-navywhite" . "steelbore")
      ("steelbore-umbra-cvd" . "steelbore-navywhite")
      ("tokyonight" . "steelbore-navywhite")
      ))
    ;; §11.6.3 stage 2 (v2.18) — base palette -> its CVD sibling.
    (cvd
     .
     (
      ("steelbore" . "steelbore-cvd")
      ("steelbore-biolume" . "steelbore-biolume-cvd")
      ("steelbore-blackpinkpanther" . "steelbore-blackpinkpanther-cvd")
      ("steelbore-blue" . "steelbore-blue-cvd")
      ("steelbore-green" . "steelbore-green-cvd")
      ("steelbore-greenalt" . "steelbore-greenalt-cvd")
      ("steelbore-hanzosteel" . "steelbore-hanzosteel-cvd")
      ("steelbore-magnetar" . "steelbore-magnetar-cvd")
      ("steelbore-navywhite" . "steelbore-navywhite-cvd")
      ("steelbore-umbra-cvd" . "steelbore-umbra-cvd")
      ("tokyonight" . "tokyonight-cvd")
      ))))

;;; Accessors. Each raises rather than returning #f for an unknown slug:
;;; §11.6.5 requires an OS to validate the slug at configuration-evaluation
;;; time, so an unknown theme fails the build rather than the boot.
(define (steelbore-theme-ref slug)
  "Return SLUG's role alist, or raise if it is not a registered theme."
  (or (assoc-ref steelbore-themes slug)
      (error "steelbore: unknown theme slug (see steelbore.toml)" slug)))

(define (steelbore-polarity slug)
  "Return \"light\" or \"dark\" for SLUG's canvas (§11.6.2)."
  (or (assoc-ref (assoc-ref steelbore-resolution 'polarity) slug)
      (error "steelbore: no polarity recorded for slug" slug)))

(define (steelbore-counterpart slug)
  "Return SLUG's counterpart in the other polarity (§11.6.2)."
  (or (assoc-ref (assoc-ref steelbore-resolution 'pair) slug)
      (error "steelbore: no light/dark counterpart recorded for slug" slug)))

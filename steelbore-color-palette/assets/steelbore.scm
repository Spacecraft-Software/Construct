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
; Palette contract version 3.9.0 — The Steelbore Standard §11 (v2.21).

(define-module (steelbore)
  #:export (steelbore-meta
            steelbore-themes
            steelbore-resolution
            steelbore-theme-ref
            steelbore-polarity
            steelbore-counterpart))

;;; Metadata (§11 [meta]).
(define steelbore-meta
  `((version . "3.9.0")
    (date . "2026-12-13T00:00:00Z")
    (standard . "The Steelbore Standard §11 (v2.21)")
    (default-theme . "steelbore")
    (default-dark-theme . "steelbore")
    (default-light-theme . "steelbore-navywhite")
    (mono-theme . "steelbore-mono")
    (palette-family . ("steelbore" "steelbore-classic" "steelbore-blue" "steelbore-magnetar" "steelbore-biolume" "steelbore-navywhite" "tokyonight" "steelbore-hanzosteel" "steelbore-blackpinkpanther" "steelbore-green" "steelbore-greenalt" "steelbore-umbra-cvd" "steelbore-dawn" "steelbore-blue-light" "steelbore-magnetar-light" "steelbore-biolume-light" "tokyonight-light" "steelbore-blackpinkpanther-light" "steelbore-green-light" "steelbore-greenalt-light" "steelbore-umbra-cvd-light" "steelbore-hanzosteel-light"))
    (fidelity-palettes . ("solarized-dark" "solarized-light"))
    ;; §11.6.1 — the themes every application MUST register.
    (registered-set . ("steelbore" "steelbore-high-contrast" "steelbore-blue" "steelbore-blue-high-contrast" "steelbore-magnetar" "steelbore-magnetar-high-contrast" "steelbore-biolume" "steelbore-biolume-high-contrast" "steelbore-navywhite" "steelbore-navywhite-high-contrast" "tokyonight" "tokyonight-high-contrast" "steelbore-hanzosteel" "steelbore-hanzosteel-high-contrast" "steelbore-blackpinkpanther" "steelbore-blackpinkpanther-high-contrast" "steelbore-green" "steelbore-green-high-contrast" "steelbore-greenalt" "steelbore-greenalt-high-contrast" "steelbore-umbra-cvd" "steelbore-umbra-cvd-high-contrast" "steelbore-mono"))
    ;; §11.3.11 / §11.6.1 (v2.21) — the light palettes (SHOULD register).
    (light-set . ("steelbore-dawn" "steelbore-dawn-high-contrast" "steelbore-blue-light" "steelbore-blue-light-high-contrast" "steelbore-magnetar-light" "steelbore-magnetar-light-high-contrast" "steelbore-biolume-light" "steelbore-biolume-light-high-contrast" "tokyonight-light" "tokyonight-light-high-contrast" "steelbore-blackpinkpanther-light" "steelbore-blackpinkpanther-light-high-contrast" "steelbore-green-light" "steelbore-green-light-high-contrast" "steelbore-greenalt-light" "steelbore-greenalt-light-high-contrast" "steelbore-umbra-cvd-light" "steelbore-umbra-cvd-light-high-contrast" "steelbore-hanzosteel-light" "steelbore-hanzosteel-light-high-contrast"))
    ;; §11.1.1 / §11.6.1 (v2.18) — the CVD siblings (SHOULD register).
    (cvd-set . ("steelbore-cvd" "steelbore-cvd-high-contrast" "steelbore-navywhite-cvd" "steelbore-navywhite-cvd-high-contrast" "steelbore-blue-cvd" "steelbore-blue-cvd-high-contrast" "steelbore-magnetar-cvd" "steelbore-magnetar-cvd-high-contrast" "steelbore-biolume-cvd" "steelbore-biolume-cvd-high-contrast" "tokyonight-cvd" "tokyonight-cvd-high-contrast" "steelbore-hanzosteel-cvd" "steelbore-hanzosteel-cvd-high-contrast" "steelbore-blackpinkpanther-cvd" "steelbore-blackpinkpanther-cvd-high-contrast" "steelbore-green-cvd" "steelbore-green-cvd-high-contrast" "steelbore-greenalt-cvd" "steelbore-greenalt-cvd-high-contrast" "steelbore-dawn-cvd" "steelbore-dawn-cvd-high-contrast" "steelbore-blue-light-cvd" "steelbore-blue-light-cvd-high-contrast" "steelbore-magnetar-light-cvd" "steelbore-magnetar-light-cvd-high-contrast" "steelbore-biolume-light-cvd" "steelbore-biolume-light-cvd-high-contrast" "tokyonight-light-cvd" "tokyonight-light-cvd-high-contrast" "steelbore-blackpinkpanther-light-cvd" "steelbore-blackpinkpanther-light-cvd-high-contrast" "steelbore-green-light-cvd" "steelbore-green-light-cvd-high-contrast" "steelbore-greenalt-light-cvd" "steelbore-greenalt-light-cvd-high-contrast" "steelbore-hanzosteel-light-cvd" "steelbore-hanzosteel-light-cvd-high-contrast"))
    ;; §11.1.1 (v2.19) — CVD-native themes: no sibling, gated like the cvd-set.
    (cvd-native . ("steelbore-umbra-cvd" "steelbore-umbra-cvd-high-contrast" "steelbore-umbra-cvd-light" "steelbore-umbra-cvd-light-high-contrast"))))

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
    ("steelbore-biolume-light"
     .
     (
      ("background" . "#EBF1F8")
      ("surface" . "#FBFCFD")
      ("surface-alt" . "#D9E0E9")
      ("foreground" . "#15202D")
      ("accent" . "#558D05")
      ("structure" . "#0F5A76")
      ("success" . "#0E7060")
      ("error" . "#BB2A34")
      ("warning" . "#805D03")
      ("focus" . "#608C08")
      ("border" . "#148C95")
      ))
    ("steelbore-biolume-light-cvd"
     .
     (
      ("background" . "#EBF1F8")
      ("surface" . "#FBFCFD")
      ("surface-alt" . "#D9E0E9")
      ("foreground" . "#15202D")
      ("accent" . "#1D4100")
      ("structure" . "#06465D")
      ("success" . "#0E7060")
      ("error" . "#992742")
      ("warning" . "#805D02")
      ("focus" . "#608C08")
      ("border" . "#06465D")
      ))
    ("steelbore-biolume-light-cvd-high-contrast"
     .
     (
      ("background" . "#EBF1F8")
      ("surface" . "#FBFCFD")
      ("surface-alt" . "#D9E0E9")
      ("foreground" . "#15202D")
      ("accent" . "#415804")
      ("structure" . "#002F61")
      ("success" . "#075B53")
      ("error" . "#84113E")
      ("warning" . "#302B00")
      ("focus" . "#527907")
      ("border" . "#002F61")
      ))
    ("steelbore-biolume-light-high-contrast"
     .
     (
      ("background" . "#EBF1F8")
      ("surface" . "#FBFCFD")
      ("surface-alt" . "#D9E0E9")
      ("foreground" . "#15202D")
      ("accent" . "#345A02")
      ("structure" . "#004B66")
      ("success" . "#0B5B4E")
      ("error" . "#A40521")
      ("warning" . "#694C07")
      ("focus" . "#527907")
      ("border" . "#077981")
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
    ("steelbore-blackpinkpanther-light"
     .
     (
      ("background" . "#FDEAF2")
      ("surface" . "#FDFBFC")
      ("surface-alt" . "#EED9E2")
      ("foreground" . "#301423")
      ("accent" . "#BC047C")
      ("structure" . "#810254")
      ("success" . "#037143")
      ("error" . "#BB2933")
      ("warning" . "#7F5C00")
      ("focus" . "#F0039E")
      ("border" . "#E82B96")
      ))
    ("steelbore-blackpinkpanther-light-cvd"
     .
     (
      ("background" . "#FDEAF2")
      ("surface" . "#FDFBFC")
      ("surface-alt" . "#EED9E2")
      ("foreground" . "#301423")
      ("accent" . "#BC047C")
      ("structure" . "#810254")
      ("success" . "#1A721E")
      ("error" . "#865257")
      ("warning" . "#493500")
      ("focus" . "#F0039E")
      ("border" . "#810254")
      ))
    ("steelbore-blackpinkpanther-light-cvd-high-contrast"
     .
     (
      ("background" . "#FDEAF2")
      ("surface" . "#FDFBFC")
      ("surface-alt" . "#EED9E2")
      ("foreground" . "#301423")
      ("accent" . "#990466")
      ("structure" . "#521146")
      ("success" . "#0E5A40")
      ("error" . "#5D0012")
      ("warning" . "#674B05")
      ("focus" . "#CF0488")
      ("border" . "#521146")
      ))
    ("steelbore-blackpinkpanther-light-high-contrast"
     .
     (
      ("background" . "#FDEAF2")
      ("surface" . "#FDFBFC")
      ("surface-alt" . "#EED9E2")
      ("foreground" . "#301423")
      ("accent" . "#9A0664")
      ("structure" . "#5C023E")
      ("success" . "#035C36")
      ("error" . "#A30220")
      ("warning" . "#674B05")
      ("focus" . "#CF0488")
      ("border" . "#D00583")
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
    ("steelbore-blue-light"
     .
     (
      ("background" . "#ECF0FA")
      ("surface" . "#FBFCFE")
      ("surface-alt" . "#DBDFEB")
      ("foreground" . "#181E30")
      ("accent" . "#0159DF")
      ("structure" . "#03458A")
      ("success" . "#0A723C")
      ("error" . "#BB2A34")
      ("warning" . "#805D03")
      ("focus" . "#CE5E15")
      ("border" . "#1C7EEB")
      ))
    ("steelbore-blue-light-cvd"
     .
     (
      ("background" . "#ECF0FA")
      ("surface" . "#FBFCFE")
      ("surface-alt" . "#DBDFEB")
      ("foreground" . "#181E30")
      ("accent" . "#1557D8")
      ("structure" . "#03458A")
      ("success" . "#394B27")
      ("error" . "#A73F51")
      ("warning" . "#7B5F00")
      ("focus" . "#CE5E15")
      ("border" . "#03458A")
      ))
    ("steelbore-blue-light-cvd-high-contrast"
     .
     (
      ("background" . "#ECF0FA")
      ("surface" . "#FBFCFE")
      ("surface-alt" . "#DBDFEB")
      ("foreground" . "#181E30")
      ("accent" . "#0148B9")
      ("structure" . "#013267")
      ("success" . "#222F0B")
      ("error" . "#8F2845")
      ("warning" . "#674C05")
      ("focus" . "#B54F06")
      ("border" . "#013267")
      ))
    ("steelbore-blue-light-high-contrast"
     .
     (
      ("background" . "#ECF0FA")
      ("surface" . "#FBFCFE")
      ("surface-alt" . "#DBDFEB")
      ("foreground" . "#181E30")
      ("accent" . "#0148B9")
      ("structure" . "#013267")
      ("success" . "#055D2F")
      ("error" . "#A40521")
      ("warning" . "#684C06")
      ("focus" . "#B54F06")
      ("border" . "#056CD2")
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
    ("steelbore-dawn"
     .
     (
      ("background" . "#ECF0F9")
      ("surface" . "#FBFCFD")
      ("surface-alt" . "#DBE0EA")
      ("foreground" . "#181F2E")
      ("accent" . "#E54903")
      ("structure" . "#6B47D8")
      ("success" . "#4B6D01")
      ("error" . "#C8081B")
      ("warning" . "#B21A93")
      ("focus" . "#628C07")
      ("border" . "#8566F9")
      ))
    ("steelbore-dawn-cvd"
     .
     (
      ("background" . "#ECF0F9")
      ("surface" . "#FBFCFD")
      ("surface-alt" . "#DBE0EA")
      ("foreground" . "#181F2E")
      ("accent" . "#8C0936")
      ("structure" . "#6940E5")
      ("success" . "#4B6D01")
      ("error" . "#4C0200")
      ("warning" . "#AF088C")
      ("focus" . "#628C07")
      ("border" . "#6940E5")
      ))
    ("steelbore-dawn-cvd-high-contrast"
     .
     (
      ("background" . "#ECF0F9")
      ("surface" . "#FBFCFD")
      ("surface-alt" . "#DBE0EA")
      ("foreground" . "#181F2E")
      ("accent" . "#843B02")
      ("structure" . "#1E003E")
      ("success" . "#003334")
      ("error" . "#6A316A")
      ("warning" . "#3F3724")
      ("focus" . "#537805")
      ("border" . "#1E003E")
      ))
    ("steelbore-dawn-high-contrast"
     .
     (
      ("background" . "#ECF0F9")
      ("surface" . "#FBFCFD")
      ("surface-alt" . "#DBE0EA")
      ("foreground" . "#181F2E")
      ("accent" . "#843B02")
      ("structure" . "#5A30C1")
      ("success" . "#3D5805")
      ("error" . "#A40413")
      ("warning" . "#8F007B")
      ("focus" . "#537805")
      ("border" . "#7452E3")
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
    ("steelbore-green-light"
     .
     (
      ("background" . "#E9F3EB")
      ("surface" . "#F8FDF9")
      ("surface-alt" . "#D7E3D9")
      ("foreground" . "#023608")
      ("accent" . "#047F21")
      ("structure" . "#0B6254")
      ("success" . "#044700")
      ("error" . "#BC2A35")
      ("warning" . "#805D03")
      ("focus" . "#708477")
      ("border" . "#059347")
      ))
    ("steelbore-green-light-cvd"
     .
     (
      ("background" . "#E9F3EB")
      ("surface" . "#F8FDF9")
      ("surface-alt" . "#D7E3D9")
      ("foreground" . "#023608")
      ("accent" . "#05644E")
      ("structure" . "#0B6354")
      ("success" . "#114000")
      ("error" . "#BE0C55")
      ("warning" . "#805D03")
      ("focus" . "#708477")
      ("border" . "#0B6354")
      ))
    ("steelbore-green-light-cvd-high-contrast"
     .
     (
      ("background" . "#E9F3EB")
      ("surface" . "#F8FDF9")
      ("surface-alt" . "#D7E3D9")
      ("foreground" . "#023608")
      ("accent" . "#28543C")
      ("structure" . "#013632")
      ("success" . "#2D2D00")
      ("error" . "#912361")
      ("warning" . "#674D05")
      ("focus" . "#5E7265")
      ("border" . "#013632")
      ))
    ("steelbore-green-light-high-contrast"
     .
     (
      ("background" . "#E9F3EB")
      ("surface" . "#F8FDF9")
      ("surface-alt" . "#D7E3D9")
      ("foreground" . "#023608")
      ("accent" . "#005E15")
      ("structure" . "#013632")
      ("success" . "#50541A")
      ("error" . "#A40521")
      ("warning" . "#694C07")
      ("focus" . "#5E7265")
      ("border" . "#027E3C")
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
    ("steelbore-greenalt-light"
     .
     (
      ("background" . "#E9F3EB")
      ("surface" . "#F8FDF9")
      ("surface-alt" . "#D7E3D9")
      ("foreground" . "#102515")
      ("accent" . "#007052")
      ("structure" . "#044A33")
      ("success" . "#384700")
      ("error" . "#BC2A35")
      ("warning" . "#805D03")
      ("focus" . "#0C9425")
      ("border" . "#059347")
      ))
    ("steelbore-greenalt-light-cvd"
     .
     (
      ("background" . "#E9F3EB")
      ("surface" . "#F8FDF9")
      ("surface-alt" . "#D7E3D9")
      ("foreground" . "#102515")
      ("accent" . "#076949")
      ("structure" . "#074C39")
      ("success" . "#333F00")
      ("error" . "#AF3074")
      ("warning" . "#805D03")
      ("focus" . "#0C9425")
      ("border" . "#074C39")
      ))
    ("steelbore-greenalt-light-cvd-high-contrast"
     .
     (
      ("background" . "#E9F3EB")
      ("surface" . "#F8FDF9")
      ("surface-alt" . "#D7E3D9")
      ("foreground" . "#102515")
      ("accent" . "#414E38")
      ("structure" . "#023100")
      ("success" . "#125756")
      ("error" . "#4C0B2A")
      ("warning" . "#5F500C")
      ("focus" . "#02801C")
      ("border" . "#023100")
      ))
    ("steelbore-greenalt-light-high-contrast"
     .
     (
      ("background" . "#E9F3EB")
      ("surface" . "#F8FDF9")
      ("surface-alt" . "#D7E3D9")
      ("foreground" . "#102515")
      ("accent" . "#035B01")
      ("structure" . "#033602")
      ("success" . "#174F48")
      ("error" . "#A40521")
      ("warning" . "#694C07")
      ("focus" . "#02801C")
      ("border" . "#027E3C")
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
    ("steelbore-hanzosteel-light"
     .
     (
      ("background" . "#FFF131")
      ("surface" . "#FFFAAA")
      ("surface-alt" . "#F2DA07")
      ("foreground" . "#101010")
      ("accent" . "#890120")
      ("structure" . "#396182")
      ("success" . "#006C2F")
      ("error" . "#BE010C")
      ("warning" . "#974603")
      ("focus" . "#101010")
      ("border" . "#396182")
      ))
    ("steelbore-hanzosteel-light-cvd"
     .
     (
      ("background" . "#FFF131")
      ("surface" . "#FFFAAA")
      ("surface-alt" . "#F2DA07")
      ("foreground" . "#101010")
      ("accent" . "#65163E")
      ("structure" . "#396182")
      ("success" . "#14461E")
      ("error" . "#96404C")
      ("warning" . "#725C03")
      ("focus" . "#101010")
      ("border" . "#396182")
      ))
    ("steelbore-hanzosteel-light-cvd-high-contrast"
     .
     (
      ("background" . "#FFF131")
      ("surface" . "#FFFAAA")
      ("surface-alt" . "#F2DA07")
      ("foreground" . "#101010")
      ("accent" . "#9C0151")
      ("structure" . "#1E003E")
      ("success" . "#02362F")
      ("error" . "#8C0B8E")
      ("warning" . "#4B3D1B")
      ("focus" . "#101010")
      ("border" . "#1E003E")
      ))
    ("steelbore-hanzosteel-light-high-contrast"
     .
     (
      ("background" . "#FFF131")
      ("surface" . "#FFFAAA")
      ("surface-alt" . "#F2DA07")
      ("foreground" . "#101010")
      ("accent" . "#9C0151")
      ("structure" . "#1D4564")
      ("success" . "#004E20")
      ("error" . "#8A0207")
      ("warning" . "#6E3101")
      ("focus" . "#101010")
      ("border" . "#1D4564")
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
    ("steelbore-magnetar-light"
     .
     (
      ("background" . "#EFEFF8")
      ("surface" . "#FBFCFD")
      ("surface-alt" . "#DEDEE9")
      ("foreground" . "#1E1D2D")
      ("accent" . "#A901C1")
      ("structure" . "#79017F")
      ("success" . "#047244")
      ("error" . "#BB2A34")
      ("warning" . "#805D03")
      ("focus" . "#A669A9")
      ("border" . "#C051C4")
      ))
    ("steelbore-magnetar-light-cvd"
     .
     (
      ("background" . "#EFEFF8")
      ("surface" . "#FBFCFD")
      ("surface-alt" . "#DEDEE9")
      ("foreground" . "#1E1D2D")
      ("accent" . "#A901C1")
      ("structure" . "#79017F")
      ("success" . "#0B5D42")
      ("error" . "#B52E54")
      ("warning" . "#805D02")
      ("focus" . "#A669A9")
      ("border" . "#79017F")
      ))
    ("steelbore-magnetar-light-cvd-high-contrast"
     .
     (
      ("background" . "#EFEFF8")
      ("surface" . "#FBFCFD")
      ("surface-alt" . "#DEDEE9")
      ("foreground" . "#1E1D2D")
      ("accent" . "#8C00A0")
      ("structure" . "#5B025F")
      ("success" . "#055747")
      ("error" . "#A20144")
      ("warning" . "#4A3800")
      ("focus" . "#935896")
      ("border" . "#5B025F")
      ))
    ("steelbore-magnetar-light-high-contrast"
     .
     (
      ("background" . "#EFEFF8")
      ("surface" . "#FBFCFD")
      ("surface-alt" . "#DEDEE9")
      ("foreground" . "#1E1D2D")
      ("accent" . "#8C00A0")
      ("structure" . "#5B025F")
      ("success" . "#045D36")
      ("error" . "#A40521")
      ("warning" . "#674B05")
      ("focus" . "#935896")
      ("border" . "#AC3DB0")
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
    ("steelbore-umbra-cvd-light"
     .
     (
      ("background" . "#EDF0F7")
      ("surface" . "#FBFCFC")
      ("surface-alt" . "#DCDFE8")
      ("foreground" . "#1A1F2B")
      ("accent" . "#47586C")
      ("structure" . "#1C4EB3")
      ("success" . "#0C714E")
      ("error" . "#782214")
      ("warning" . "#815D02")
      ("focus" . "#029164")
      ("border" . "#1C4EB3")
      ))
    ("steelbore-umbra-cvd-light-high-contrast"
     .
     (
      ("background" . "#EDF0F7")
      ("surface" . "#FBFCFC")
      ("surface-alt" . "#DCDFE8")
      ("foreground" . "#1A1F2B")
      ("accent" . "#0E5773")
      ("structure" . "#18439F")
      ("success" . "#003A20")
      ("error" . "#893145")
      ("warning" . "#654D0A")
      ("focus" . "#0E7D57")
      ("border" . "#18439F")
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
    ("tokyonight-light"
     .
     (
      ("background" . "#EEEFFA")
      ("surface" . "#FBFCFE")
      ("surface-alt" . "#DDDFEB")
      ("foreground" . "#1C1D30")
      ("accent" . "#3D60AF")
      ("structure" . "#7352A8")
      ("success" . "#466E01")
      ("error" . "#B03553")
      ("warning" . "#875A01")
      ("focus" . "#3387B4")
      ("border" . "#8F6FC8")
      ))
    ("tokyonight-light-cvd"
     .
     (
      ("background" . "#EEEFFA")
      ("surface" . "#FBFCFE")
      ("surface-alt" . "#DDDFEB")
      ("foreground" . "#1C1D30")
      ("accent" . "#3D60AF")
      ("structure" . "#7352A8")
      ("success" . "#466E01")
      ("error" . "#AF3556")
      ("warning" . "#513706")
      ("focus" . "#3387B4")
      ("border" . "#7352A8")
      ))
    ("tokyonight-light-cvd-high-contrast"
     .
     (
      ("background" . "#EEEFFA")
      ("surface" . "#FBFCFE")
      ("surface-alt" . "#DDDFEB")
      ("foreground" . "#1C1D30")
      ("accent" . "#2B4C99")
      ("structure" . "#603E93")
      ("success" . "#1B2F00")
      ("error" . "#962249")
      ("warning" . "#654D07")
      ("focus" . "#1974A0")
      ("border" . "#603E93")
      ))
    ("tokyonight-light-high-contrast"
     .
     (
      ("background" . "#EEEFFA")
      ("surface" . "#FBFCFE")
      ("surface-alt" . "#DDDFEB")
      ("foreground" . "#1C1D30")
      ("accent" . "#2B4C99")
      ("structure" . "#603E93")
      ("success" . "#395905")
      ("error" . "#991D41")
      ("warning" . "#6E4904")
      ("focus" . "#1974A0")
      ("border" . "#7D5CB3")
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
      ("steelbore-biolume-light" . "light")
      ("steelbore-blackpinkpanther" . "dark")
      ("steelbore-blackpinkpanther-light" . "light")
      ("steelbore-blue" . "dark")
      ("steelbore-blue-light" . "light")
      ("steelbore-classic" . "dark")
      ("steelbore-dawn" . "light")
      ("steelbore-green" . "dark")
      ("steelbore-green-light" . "light")
      ("steelbore-greenalt" . "dark")
      ("steelbore-greenalt-light" . "light")
      ("steelbore-hanzosteel" . "dark")
      ("steelbore-hanzosteel-light" . "light")
      ("steelbore-magnetar" . "dark")
      ("steelbore-magnetar-light" . "light")
      ("steelbore-navywhite" . "light")
      ("steelbore-umbra-cvd" . "dark")
      ("steelbore-umbra-cvd-light" . "light")
      ("tokyonight" . "dark")
      ("tokyonight-light" . "light")
      ))
    (pair
     .
     (
      ("solarized-dark" . "solarized-light")
      ("solarized-light" . "solarized-dark")
      ("steelbore" . "steelbore-dawn")
      ("steelbore-biolume" . "steelbore-biolume-light")
      ("steelbore-biolume-light" . "steelbore-biolume")
      ("steelbore-blackpinkpanther" . "steelbore-blackpinkpanther-light")
      ("steelbore-blackpinkpanther-light" . "steelbore-blackpinkpanther")
      ("steelbore-blue" . "steelbore-blue-light")
      ("steelbore-blue-light" . "steelbore-blue")
      ("steelbore-classic" . "steelbore-navywhite")
      ("steelbore-dawn" . "steelbore")
      ("steelbore-green" . "steelbore-green-light")
      ("steelbore-green-light" . "steelbore-green")
      ("steelbore-greenalt" . "steelbore-greenalt-light")
      ("steelbore-greenalt-light" . "steelbore-greenalt")
      ("steelbore-hanzosteel" . "steelbore-hanzosteel-light")
      ("steelbore-hanzosteel-light" . "steelbore-hanzosteel")
      ("steelbore-magnetar" . "steelbore-magnetar-light")
      ("steelbore-magnetar-light" . "steelbore-magnetar")
      ("steelbore-navywhite" . "steelbore")
      ("steelbore-umbra-cvd" . "steelbore-umbra-cvd-light")
      ("steelbore-umbra-cvd-light" . "steelbore-umbra-cvd")
      ("tokyonight" . "tokyonight-light")
      ("tokyonight-light" . "tokyonight")
      ))
    ;; §11.6.3 stage 2 (v2.18) — base palette -> its CVD sibling.
    (cvd
     .
     (
      ("steelbore" . "steelbore-cvd")
      ("steelbore-biolume" . "steelbore-biolume-cvd")
      ("steelbore-biolume-light" . "steelbore-biolume-light-cvd")
      ("steelbore-blackpinkpanther" . "steelbore-blackpinkpanther-cvd")
      ("steelbore-blackpinkpanther-light" . "steelbore-blackpinkpanther-light-cvd")
      ("steelbore-blue" . "steelbore-blue-cvd")
      ("steelbore-blue-light" . "steelbore-blue-light-cvd")
      ("steelbore-dawn" . "steelbore-dawn-cvd")
      ("steelbore-green" . "steelbore-green-cvd")
      ("steelbore-green-light" . "steelbore-green-light-cvd")
      ("steelbore-greenalt" . "steelbore-greenalt-cvd")
      ("steelbore-greenalt-light" . "steelbore-greenalt-light-cvd")
      ("steelbore-hanzosteel" . "steelbore-hanzosteel-cvd")
      ("steelbore-hanzosteel-light" . "steelbore-hanzosteel-light-cvd")
      ("steelbore-magnetar" . "steelbore-magnetar-cvd")
      ("steelbore-magnetar-light" . "steelbore-magnetar-light-cvd")
      ("steelbore-navywhite" . "steelbore-navywhite-cvd")
      ("steelbore-umbra-cvd" . "steelbore-umbra-cvd")
      ("steelbore-umbra-cvd-light" . "steelbore-umbra-cvd-light")
      ("tokyonight" . "tokyonight-cvd")
      ("tokyonight-light" . "tokyonight-light-cvd")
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

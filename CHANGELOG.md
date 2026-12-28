# Changelog

All notable changes to this crate are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

- 69 social logos in `brand`, such as `facebook`, `instagram`, `x_logo`, `threads`, `tiktok`, `pinterest`,
  `whatsapp`, `telegram`, `discord`, `youtube` and `spotify`.
- Every logo in `brand`, including `apple`, `github`, `google` and `google_play`, now fills the same 20×20 area on the
  24×24 grid as the other icons. `google_play` moves from its own 466×512 grid to the 24×24 one.
- `brand_color` and `BRAND_COLORS` give each brand's own color.
- 31 otttter otter icons: `otter`, `otttter`, `otttter_mascot` and the `otter` folder of faces, moods and marks.
- `named` and `brand_color` accept other spellings of the social logos, such as `twitter`.
- `named` now prefers an exact name, so `named("letters")` gives `letters()` instead of `letter_s()`.
- `try_named` works like `named`, and an unknown name gives an error that suggests the closest icons.
- `.spin()` and `.pulse()` animate an icon, only for people who have not asked for less motion.
- A blank `title` no longer announces an icon without a name: the icon stays hidden from screen readers.
- Flat icons render about 15% faster.

## [0.1.5] - 2026-12-03

- New icons: `github` and `google` brand marks for sign-in buttons, and `passkey` for passwordless sign-in.

## [0.1.3] - 2026-12-01

- 2,190 icons in glossy 3D or clean 2D, including every [Lucide](https://lucide.dev/icons/) icon.
- `CATALOG` lists every icon's name, folder and search words, without drawings.
- `named()` finds an icon by any spelling of its name, and by old Lucide names through `ALIASES`.

[Unreleased]: https://github.com/iplustsolution/otttter-icon/compare/v0.1.3...HEAD
[0.1.3]: https://github.com/iplustsolution/otttter-icon/releases/tag/v0.1.3

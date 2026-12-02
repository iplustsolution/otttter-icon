<div align="center">

<h1>otttter-icon</h1>

<p><b>2,190 icons with real depth, made for <a href="https://otttter.com/">otttter</a> and usable anywhere.</b><br>
Every <a href="https://lucide.dev/icons/">Lucide</a> icon plus our own, all in glossy 3D or clean 2D.<br>
Every color, stroke and background is yours to change, and none of it is required.</p>

<p>
  <img alt="A package for otttter" src="https://img.shields.io/badge/package%20for-otttter-FF8000?style=for-the-badge">
  <img alt="Zero dependencies" src="https://img.shields.io/badge/dependencies-zero-FF8000?style=for-the-badge">
</p>

<p>
  <a href="https://crates.io/crates/otttter-icon"><img alt="crates.io" src="https://img.shields.io/crates/v/otttter-icon"></a>
  <a href="https://crates.io/crates/otttter-icon"><img alt="Downloads" src="https://img.shields.io/crates/d/otttter-icon"></a>
  <a href="https://github.com/iplustsolution/otttter-icon/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/iplustsolution/otttter-icon/actions/workflows/ci.yml/badge.svg"></a>
  <img alt="Rust 1.75+" src="https://img.shields.io/badge/rust-1.75%2B-orange">
  <a href="#license"><img alt="License" src="https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-blue"></a>
</p>

<p>
  <a href="https://otttter.com/package/otttter-icon"><b>Documentation and icon search</b></a> ·
  <a href="https://github.com/sponsors/iplustsolution"><b>Sponsor</b></a>
</p>

</div>

## Install

```sh
otttter install otttter-icon
```

Outside otttter: `cargo add otttter-icon`.

## Use

Every icon is SVG. In an otttter page, hand it to `markup`:

```rust
use otttter_icon::{heart, shield, user};

pub fn page() -> Node {
    div![markup(heart()), markup(user()), markup(shield())]
}
```

Import the icons you use by name. A `use otttter_icon::*` next to otttter's prelude makes the few names both
share, such as `cookie` and `time`, ambiguous.

Anywhere else, it is a string: `heart().to_string()`.

Every icon starts as a 24px 3D icon in the current text color. Chain only what you want to change:

```rust
heart().size(48).color("#E3141C")
user().flat()
shield().background("#ffe1e2").radius(0.5)
coin_filled().color("#f5b301").accent("#1a1a1a").title("Credits")
```

## Options

| Option | What it changes | Default |
| :--- | :--- | :--- |
| `.size(48)` | Width and height in pixels | `24` |
| `.color("#E3141C")` | The main color: outline, body and solid shapes | `currentColor` |
| `.stroke("#111")` | The outline color only | `color` |
| `.stroke_width(1.5)` | The outline thickness | `2` |
| `.fill("#ffd1d3")` | The body color behind the outline | `color` |
| `.accent("#fff")` | Marks drawn on solid shapes, such as the tick in `verified` | white, or red on light colors |
| `.highlight("#fff")` | The glossy highlight | white |
| `.shadow("#000")` | The shadow under the icon | `color` |
| `.background("#fff1f1")` | A tile behind the icon | none |
| `.radius(0.5)` | Tile corners, from `0` (square) to `0.5` (circle) | `0.22` |
| `.padding(0.3)` | Room around the icon on its tile, as a share of the icon | `0.25` with a tile |
| `.flat()` | 2D: drops the gradients, highlights and shadows | 3D |
| `.class("...")` | Classes on the `<svg>` | none |
| `.title("Saved")` | A name for screen readers; without it the icon is hidden from them | none |

Colors can be hex (`#f00`, `#ff0000`, `#ff000080`), `rgb()`, `rgba()`, `white`, `black` or anything CSS understands,
such as `currentColor` or `var(--brand)`.

Icons under 18px drop their highlights and shadows on their own, so they stay crisp.

## By name

When the icon comes from data, look it up by name. Any spelling works: `heart_filled`, `heartFilled`, `heart-filled`.
Old Lucide names work too, so `named("home")` gives `house()`.

```rust
named("heart_filled").map(|icon| icon.size(32))
```

`ICONS` lists every name with its icon, for menus and galleries. `ALIASES` lists the old Lucide names.

`CATALOG` lists every icon as text only: `(name, folder, search words)`, such as `("heart", "love", "emotion … like")`.
It holds no drawings, so a search box that runs in the browser stays small.

## All icons

Every icon on [lucide.dev/icons](https://lucide.dev/icons/) is here under the same name, with `-` written as `_`:
`circle-check` is `circle_check()`. Three names are Rust words, so they take `r#`: `r#box()`, `r#move()`, `r#type()`.

Lucide icons get the same depth as ours: closed shapes gain a soft body, a gloss and a shadow, and `.flat()` gives
the plain Lucide outline back. Where Lucide and our own set share a name, such as `heart`, the hand-drawn icon is used.

| Folder | Icons | Folder | Icons | Folder | Icons |
| :--- | ---: | :--- | ---: | :--- | ---: |
| `accessibility` | 21 | `food` | 79 | `science` | 27 |
| `action` | 10 | `gaming` | 38 | `security` | 26 |
| `animal` | 17 | `household` | 40 | `shape` | 45 |
| `architecture` | 27 | `layout` | 114 | `shopping` | 21 |
| `arrow` | 177 | `letter` | 101 | `social` | 74 |
| `brand` | 2 | `love` | 3 | `sport` | 26 |
| `chart` | 37 | `math` | 31 | `status` | 24 |
| `communication` | 33 | `media` | 64 | `sustainability` | 1 |
| `connectivity` | 34 | `medical` | 34 | `time` | 56 |
| `cursor` | 14 | `money` | 50 | `tool` | 30 |
| `design` | 85 | `nature` | 20 | `transport` | 55 |
| `development` | 90 | `navigation` | 48 | `travel` | 16 |
| `device` | 114 | `photography` | 29 | `typography` | 198 |
| `document` | 119 | `place` | 3 | `weather` | 37 |
| `emoji` | 13 | `profile` | 107 | | |

Every icon is at the top level (`otttter_icon::heart`) and in its folder (`otttter_icon::love::heart`).

## Your own icons

An icon is a list of layers on a 24×24 grid. Each layer is an SVG path with a job:

```rust
use otttter_icon::{Icon, Layer::*};

pub fn drop() -> Icon {
    Icon::new(&[
        Body("M12 3c4 5 6 8 6 11a6 6 0 0 1-12 0c0-3 2-6 6-11Z"),
        Highlight("M9 13a1.4 0.8 -50 1 1 2 -2a1.4 0.8 -50 1 1 -2 2Z"),
        Line("M12 3c4 5 6 8 6 11a6 6 0 0 1-12 0c0-3 2-6 6-11Z"),
    ])
}
```

| Layer | In 3D | In 2D |
| :--- | :--- | :--- |
| `Body` | Soft gradient fill | Only with `.fill()` |
| `Shade(d, opacity)` | Tinted area | Hidden |
| `Dark` | Darker area | Hidden |
| `Line` | Outline | Outline |
| `Thin` | Thinner outline | Thinner outline |
| `Emboss(d, opacity)` | Inner ridge | Hidden |
| `Dot` | Filled detail | Filled detail |
| `Solid` | Glossy filled shape | Flat filled shape |
| `Contrast(d, width)` | Accent mark | Accent mark |
| `Rim(d, opacity)` | Accent ridge | Hidden |
| `Highlight` | Glossy shine | Hidden |
| `Shadow` | Shadow below | Hidden |
| `Paint(d, color)` | Fixed color | Fixed color |

`Icon::framed(width, height, layers)` takes another grid size.

## Contributing

Bug reports, icon requests and pull requests are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md), and report security
problems privately as described in [SECURITY.md](SECURITY.md). Changes are listed in [CHANGELOG.md](CHANGELOG.md).

## Sponsor

otttter-icon is free and open source. If it saves you time, please
[sponsor its development](https://github.com/sponsors/iplustsolution).

## Releasing

Raise `version` in `Cargo.toml`, move the `Unreleased` notes in `CHANGELOG.md` under that version, and push to `main`.
GitHub Actions tests it, publishes that version to crates.io and creates the matching GitHub release.
A push that keeps the same version is tested and not published.

## License

Our own code and icons: [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your choice.

The icons from [Lucide](https://lucide.dev/) are © Lucide Icons and Contributors under the ISC license, and the
ones Lucide took from Feather are © Cole Bemis under MIT. Both notices are in `LICENSE-LUCIDE`.

`apple` and `google_play` are trademarks of their owners. Use them only to link to their stores.

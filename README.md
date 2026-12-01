<div align="center">

<h1>otttter-icon</h1>

<p><b>64 icons with real depth, made for <a href="https://otttter.com/">otttter</a> and usable anywhere.</b><br>
Glossy 3D or clean 2D. Every color, stroke and background is yours to change, and none of it is required.</p>

<p>
  <img alt="A package for otttter" src="https://img.shields.io/badge/package%20for-otttter-FF8000?style=for-the-badge">
  <img alt="Zero dependencies" src="https://img.shields.io/badge/dependencies-zero-FF8000?style=for-the-badge">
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
use otttter_icon::*;

pub fn page() -> Node {
    div![markup(heart()), markup(user()), markup(shield())]
}
```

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

```rust
named("heart_filled").map(|icon| icon.size(32))
```

`ICONS` lists every name with its icon, for menus and galleries.

## All icons

| Folder | Icons |
| :--- | :--- |
| `action` | `plus` `check` `tick` `check_circle` `close` `cross` `download` `refresh` `rewind` `share` |
| `brand` | `apple` `google_play` |
| `communication` | `chat` `mail` `bell` `send` `paper_plane` |
| `love` | `heart` `heart_filled` `heart_crack` |
| `media` | `camera` `image` `video` `play` `pause` |
| `money` | `coin` `coin_filled` `crown` `gift` |
| `navigation` | `back` `chevron_right` `chevron_down` `arrow_right` `menu` `more` `logout` |
| `place` | `compass` `globe` `pin` |
| `profile` | `user` `users` |
| `security` | `lock` `shield` `block` `key` `eye` `eye_off` `verified` |
| `status` | `alert` `info` `help` `flag` `star` `sparkle` `smile` |
| `time` | `clock` `infinity` |
| `tool` | `settings` `search` `filter` `edit` `trash` `bin` `link` |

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

## Releasing

Raise `version` in `Cargo.toml` and push to `main`. GitHub Actions tests it and publishes that version to crates.io.
A push that keeps the same version is tested and not published.

## License

MIT or Apache-2.0, at your choice.

`apple` and `google_play` are trademarks of their owners. Use them only to link to their stores.

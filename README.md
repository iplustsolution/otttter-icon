<div align="center">

<h1>otttter-icon</h1>

<p><b>2,293 icons with real depth, made for <a href="https://otttter.com/">otttter</a> and usable anywhere.</b><br>
Every <a href="https://lucide.dev/icons/">Lucide</a> icon, the social platforms people link to, a family of otttter otters and
our own, all in glossy 3D or clean 2D.<br>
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

```rust
use otttter_icon::{heart, instagram, otter_wave};

pub fn page() -> Node {
    div![markup(heart()), markup(instagram()), markup(otter_wave())]
}
```

Anywhere else, an icon is an SVG string: `heart().to_string()`.

Every icon starts as a 24px 3D icon in the current text color. Change only what you need:

```rust
heart().size(48).color("#E3141C")
user().flat()
shield().background("#ffe1e2").radius(0.5)
loader().spin()
trash().title("Delete")
```

Icons are hidden from screen readers. Add a `title` when the icon says something the text around it does not.
`.spin()` and `.pulse()` use Tailwind classes and stand still for people who ask for less motion.

When the name comes from data, `try_named` explains a wrong one:

```rust
match otttter_icon::try_named("hart") {
    Ok(icon) => markup(icon),
    Err(error) => p![error.to_string()],
}
```

An app only contains the icons it calls. `named`, `try_named` and `ICONS` can reach every icon, so they add all of
them, about 2 MB.

Every option, every icon and a live search are in the
[documentation](https://otttter.com/package/otttter-icon).

## Contributing

Bug reports, icon requests and pull requests are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md) and
[SECURITY.md](SECURITY.md). Changes are listed in [CHANGELOG.md](CHANGELOG.md).

## License

Our own code and icons: [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your choice.
Lucide icons: ISC and MIT, see [LICENSE-LUCIDE](LICENSE-LUCIDE). Social logos: CC0 1.0 from
[Simple Icons](https://simpleicons.org/), see [LICENSE-SIMPLE-ICONS](LICENSE-SIMPLE-ICONS).
Every brand logo is a trademark of its owner; use it only to refer to that brand.

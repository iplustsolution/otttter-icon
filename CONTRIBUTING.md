# Contributing

Thanks for helping with otttter-icon. Bug reports, icon requests and pull requests are all welcome.

## Before you start

- For a bug or a missing icon, [open an issue](https://github.com/iplustsolution/otttter-icon/issues/new/choose) first.
- For a larger change, open an issue to talk it through before writing code.

## Setup

You need Rust 1.75 or newer.

```sh
git clone https://github.com/iplustsolution/otttter-icon
cd otttter-icon
cargo test
```

## Adding an icon

1. Pick the folder under `src/` that fits, such as `src/love/`.
2. Add a file named after the icon, such as `src/love/heart_spark.rs`, that returns an `Icon` drawn on a 24×24 grid.
   See the [documentation](https://otttter.com/package/otttter-icon) for the layer types.
3. Add `mod` and `pub use` lines for it in that folder's `mod.rs`.
4. Add it to `ICONS` in `src/lib.rs` and to `CATALOG` in `src/catalog.rs`, keeping both sorted by name.
5. Check it with `.flat()`, at 16px and at 48px, on light and dark backgrounds.

The tests fail if an icon file is missing from `ICONS`, or if a name is listed twice.

## Before you open a pull request

```sh
cargo clippy --all-targets -- -D warnings
cargo test
```

- Keep each pull request to one change.
- Add a line under `Unreleased` in [CHANGELOG.md](CHANGELOG.md).
- Icons copied from another set must come with a license that allows it, and that license must be named in the pull request.

## Releases

Maintainers release by raising `version` in `Cargo.toml` and pushing to `main`. CI publishes it to crates.io and
creates the matching GitHub release.

## License

By contributing, you agree that your work is licensed as MIT or Apache-2.0, at the user's choice, like the rest of the
project's own code and icons.

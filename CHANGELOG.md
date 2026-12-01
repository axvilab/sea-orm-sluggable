# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project adheres to
[Semantic Versioning](https://semver.org/).

## [0.1.3] - 2026-12-01

### Changed

- Crate metadata: the homepage points to the crate's page on axvi.dev.

## [0.1.2] - 2026-12-01

### Changed

- Docs: the README and crate description describe the crate on its own, without comparisons
  to other frameworks.

## [0.1.1] - 2026-11-30

### Fixed

- With `on_update`, saving the same source text again keeps the slug: `hello-1` is no longer
  renamed `hello` when `hello` has become free.
- A partial update that sets only some of several source columns leaves the slug alone
  instead of building it from part of the text.
- A suffixed slug fits `max_length`: the base is shortened to make room for the suffix.
- Cutting to `max_length` drops a partial multi-character separator at the end.

### Changed

- Docs: back the slug with a unique index, since two concurrent saves can pick the same
  slug; doc examples no longer `unwrap` columns that may be unset.

## [0.1.0] - 2026-11-29

### Added

- `Sluggable` trait and `fill_slug` / `fill_slug_with` to fill a slug column from
  `ActiveModelBehavior::before_save`.
- `SlugConfig`: one or several source columns, `on_create`, `on_update` (off by default,
  never collides with the row's own slug), `prevent_overwrite`, `skip_when`, `scope`.
- `SlugOptions`: separator, max length, suffix start, suffix on first, custom suffix
  generator, reserved words, pluggable transliteration.
- `unique_slug`, `find_by_slug` and `slugify` for use without a model.
- `Transliterator` trait with `AnyAscii` as the default.
- `languages::Ukrainian` behind the `uk` feature: official romanization
  (Cabinet of Ministers resolution No. 55, 2010).

[0.1.3]: https://github.com/axvilab/sea-orm-sluggable/releases/tag/v0.1.3
[0.1.2]: https://github.com/axvilab/sea-orm-sluggable/releases/tag/v0.1.2
[0.1.1]: https://github.com/axvilab/sea-orm-sluggable/releases/tag/v0.1.1
[0.1.0]: https://github.com/axvilab/sea-orm-sluggable/releases/tag/v0.1.0

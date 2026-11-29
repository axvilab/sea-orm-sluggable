# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project adheres to
[Semantic Versioning](https://semver.org/).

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

[0.1.0]: https://github.com/axvilab/sea-orm-sluggable/releases/tag/v0.1.0

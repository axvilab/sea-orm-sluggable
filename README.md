# sea-orm-sluggable

Unique, transliterated slugs for [SeaORM](https://www.sea-ql.org/SeaORM/) entities,
generated automatically on save.

- `"Rust for PHP developers"` -> `rust-for-php-developers`
- taken? -> `rust-for-php-developers-1`, `-2`, ...
- any script to ASCII out of the box, official national rules per language behind a feature
- one or several source columns, uniqueness within a scope, custom suffixes, reserved words
- `find_by_slug` for any entity

## Installation

```toml
[dependencies]
sea-orm-sluggable = "0.1"
```

## Usage

Describe the slug once:

```rust
use sea_orm_sluggable::{SlugConfig, Sluggable};

impl Sluggable for posts::ActiveModel {
    fn slug_config() -> SlugConfig<Self> {
        SlugConfig::new([posts::Column::Title], posts::Column::Slug)
    }
}
```

and fill it in the save hook:

```rust
#[async_trait::async_trait]
impl ActiveModelBehavior for posts::ActiveModel {
    async fn before_save<C: ConnectionTrait>(self, db: &C, insert: bool) -> Result<Self, DbErr> {
        Ok(sea_orm_sluggable::fill_slug(self, db, insert).await?)
    }
}
```

Every `insert` now gets a unique slug:

```rust
let post = posts::ActiveModel {
    title: Set("Hello, World!".to_string()),
    ..Default::default()
}
.insert(&db)
.await?;

assert_eq!(post.slug, "hello-world");
```

Find rows by slug:

```rust
let post = sea_orm_sluggable::find_by_slug::<posts::Entity, _>(&db, posts::Column::Slug, "hello-world").await?;
```

## When the slug is generated

```rust
SlugConfig::new([posts::Column::Title], posts::Column::Slug)
    .on_create(true)          // default: on
    .on_update(true)          // default: off, see below
    .prevent_overwrite(true)  // default: off; keep a slug an editor typed in
    .skip_when(|post: &posts::ActiveModel| post.draft.clone().unwrap());
```

`on_update` is off by default: changing a slug breaks every link to the old URL.
When it is on, the slug is rebuilt only if a source column changed, and the row
never collides with its own slug.

### Several source columns

```rust
SlugConfig::new([people::Column::FirstName, people::Column::LastName], people::Column::Slug)
// "Ada", "Lovelace" -> "ada-lovelace"; empty and NULL columns are skipped
```

### Unique within a scope

```rust
SlugConfig::new([posts::Column::Title], posts::Column::Slug)
    .scope(|post: &posts::ActiveModel| {
        Condition::all().add(posts::Column::CategoryId.eq(post.category_id.clone().unwrap()))
    })
// "hello" can exist once per category
```

## Options

```rust
use sea_orm_sluggable::SlugOptions;

SlugConfig::new([posts::Column::Title], posts::Column::Slug).options(
    SlugOptions::default()
        .separator("_")          // default "-"
        .max_length(100)         // default 250, cut before the suffix is added
        .suffix_start(2)         // default 1: "title", "title-1", "title-2"
        .suffix_on_first(true)   // default off: "title-1" even when "title" is free
        .suffix_with(|_slug, attempt| format!("v{attempt}")), // "title-v1"
        .reserved(["new", "edit", "feed"]),                   // default none
)
```

### Reserved words

Slugs your routes already use must not be taken by a row: a post titled "New" would
shadow `/posts/new`. List them, and such a slug gets a suffix instead (`new-1`).
The comparison ignores case. The idea comes from Rails' FriendlyId.

Without a model, build a slug or a unique slug directly:

```rust
let slug = sea_orm_sluggable::slugify("Hello, World!", &SlugOptions::default());
let slug = sea_orm_sluggable::unique_slug::<posts::Entity, _>(&db, posts::Column::Slug, "Hello", &options).await?;
```

## Languages

The default transliteration, `AnyAscii`, handles every script but knows no national rules.
For those, enable a language feature:

```toml
sea-orm-sluggable = { version = "0.1", features = ["uk"] }
```

```rust
use sea_orm_sluggable::{languages::Ukrainian, SlugOptions};

let options = SlugOptions::default().transliterator(Ukrainian);
// "Юрій Яковенко" -> "yurii-yakovenko"   (AnyAscii: "yuriy-yakovenko")
```

| Feature | Language | Rules |
|---|---|---|
| `uk` | Ukrainian | Cabinet of Ministers resolution No. 55 (2010) |

### Your own language

Implement `Transliterator` in your app and pass it to `SlugOptions::transliterator`:

```rust
use sea_orm_sluggable::Transliterator;

struct Polish;

impl Transliterator for Polish {
    fn transliterate(&self, text: &str) -> String {
        // your table here
        text.to_string()
    }
}
```

### Adding a language to the package

1. Copy `src/languages/uk.rs` to `src/languages/<code>.rs` and replace the table.
2. Add tests built from the official examples of your national standard.
3. Add the feature to `Cargo.toml` and a `#[cfg(feature = "<code>")]` export in
   `src/languages/mod.rs`.
4. Add a row to the table above and open a pull request.

## Errors

`fill_slug` returns `SlugError::Empty` when the source has no letters or digits
(for example `"!!!"`), and `SlugError::Db` when the uniqueness query fails. Inside
`before_save` the `?` turns both into `DbErr`.

## Testing

The package tests run against in-memory SQLite, no database server needed:

```sh
cargo test --all-features
```

## License

MIT

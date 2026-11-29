//! Unique, transliterated slugs for [SeaORM](https://www.sea-ql.org/SeaORM/) entities.
//!
//! Describe the slug once, and it is filled in on every save:
//!
//! ```
//! # mod categories {
//! #     use sea_orm::entity::prelude::*;
//! #     #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
//! #     #[sea_orm(table_name = "categories")]
//! #     pub struct Model {
//! #         #[sea_orm(primary_key)]
//! #         pub id: i32,
//! #         pub title: String,
//! #         pub slug: String,
//! #     }
//! #     #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
//! #     pub enum Relation {}
//! # }
//! use sea_orm::entity::prelude::*;
//! use sea_orm_sluggable::{SlugConfig, Sluggable};
//!
//! impl Sluggable for categories::ActiveModel {
//!     fn slug_config() -> SlugConfig<Self> {
//!         SlugConfig::new([categories::Column::Title], categories::Column::Slug)
//!     }
//! }
//!
//! #[async_trait::async_trait]
//! impl ActiveModelBehavior for categories::ActiveModel {
//!     async fn before_save<C: ConnectionTrait>(self, db: &C, insert: bool) -> Result<Self, DbErr> {
//!         // "Rust for PHP developers" -> "rust-for-php-developers",
//!         // or "rust-for-php-developers-1" when that one is taken.
//!         Ok(sea_orm_sluggable::fill_slug(self, db, insert).await?)
//!     }
//! }
//! # fn main() {}
//! ```
//!
//! Text is transliterated to ASCII first. The default, [`AnyAscii`], handles any
//! script; enable a language feature (for example `uk`) for official national
//! rules, or implement [`Transliterator`] for your own language.

mod config;
mod db;
mod error;
mod model;
mod text;
mod transliterate;

#[cfg(feature = "uk")]
pub mod languages;

pub use config::SlugOptions;
pub use db::{find_by_slug, unique_slug};
pub use error::SlugError;
pub use model::{fill_slug, fill_slug_with, SlugConfig, Sluggable};
pub use text::slugify;
pub use transliterate::{AnyAscii, Transliterator};

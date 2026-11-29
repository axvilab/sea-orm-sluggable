use std::fmt;

use sea_orm::DbErr;

/// Why a slug could not be generated.
#[derive(Debug)]
#[non_exhaustive]
pub enum SlugError {
    /// The text had no letters or digits left after transliteration, e.g. "!!!".
    Empty,
    /// The uniqueness check failed in the database.
    Db(DbErr),
}

impl fmt::Display for SlugError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "the text produces an empty slug"),
            Self::Db(err) => write!(f, "slug uniqueness check failed: {err}"),
        }
    }
}

impl std::error::Error for SlugError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Empty => None,
            Self::Db(err) => Some(err),
        }
    }
}

impl From<DbErr> for SlugError {
    fn from(err: DbErr) -> Self {
        Self::Db(err)
    }
}

/// Lets `before_save` use `?` on [`fill_slug`](crate::fill_slug): `SeaORM` hooks
/// must return `DbErr`.
impl From<SlugError> for DbErr {
    fn from(err: SlugError) -> Self {
        match err {
            SlugError::Db(err) => err,
            SlugError::Empty => Self::Custom(err.to_string()),
        }
    }
}

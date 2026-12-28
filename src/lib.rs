//! `Minifex` library support for the application crate.

/// Returns the generated application greeting.
///
/// # Examples
///
/// ```
/// use minifex::greet;
///
/// assert_eq!(greet(), "Hello from Minifex!");
/// ```
#[must_use]
pub const fn greet() -> &'static str { "Hello from Minifex!" }

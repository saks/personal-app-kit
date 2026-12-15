//! Sheet height: a parsed [`Percent`] of the dynamic viewport height, applied
//! through inline CSS variables (`--kit-sheet-max`, `--kit-sheet-h`) that
//! `css/sheet.css` reads. No generated class names, no raw numbers in the DOM.

use std::fmt;

/// A percentage of `dvh` in `1..=100`: [`Percent::new`] for literals (checked
/// at compile time), [`TryFrom<u8>`] for runtime values.
///
/// ```
/// use kit_ui::sheet::{Percent, SheetHeight};
///
/// let height = SheetHeight::Max(Percent::new::<85>());
/// assert_eq!(height.style().as_deref(), Some("--kit-sheet-max: 85dvh;"));
/// ```
///
/// An out-of-range literal does not build:
///
/// ```compile_fail
/// let _ = kit_ui::sheet::Percent::new::<0>();
/// ```
///
/// ```compile_fail
/// let _ = kit_ui::sheet::Percent::new::<101>();
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Percent(u8);

impl Percent {
    /// `N` percent, checked at compile time: `N` outside `1..=100` fails the
    /// build, so nothing can fail at run time.
    pub const fn new<const N: u8>() -> Self {
        const { assert!(N >= 1 && N <= 100, "Percent must be in 1..=100") };
        Self(N)
    }

    /// The value, always in `1..=100`.
    pub const fn get(self) -> u8 {
        self.0
    }
}

/// Why a number is not a [`Percent`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PercentError {
    /// `0`: a sheet with no height.
    Zero,
    /// Above `100`.
    TooLarge(u8),
}

impl fmt::Display for PercentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Zero => f.write_str("sheet height percent must be at least 1"),
            Self::TooLarge(value) => write!(f, "sheet height percent {value} is above 100"),
        }
    }
}

impl std::error::Error for PercentError {}

impl TryFrom<u8> for Percent {
    type Error = PercentError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Err(PercentError::Zero),
            1..=100 => Ok(Self(value)),
            _ => Err(PercentError::TooLarge(value)),
        }
    }
}

/// Sheet panel height in `dvh`, before the keyboard cap
/// (`100dvh - --ime-bottom - --safe-top - 1rem`), which always applies.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SheetHeight {
    /// Content height, capped at the default 85dvh.
    #[default]
    Auto,
    /// Content height, capped at this percentage.
    Max(Percent),
    /// Exactly this percentage (still under the keyboard cap); the body scrolls.
    Fixed(Percent),
}

impl SheetHeight {
    /// Inline `style` for the panel: the CSS variables `css/sheet.css` reads.
    /// `None` for [`SheetHeight::Auto`], which uses the stylesheet default.
    pub fn style(self) -> Option<String> {
        match self {
            Self::Auto => None,
            Self::Max(max) => Some(format!("--kit-sheet-max: {}dvh;", max.get())),
            Self::Fixed(height) => Some(format!(
                "--kit-sheet-max: {h}dvh; --kit-sheet-h: {h}dvh;",
                h = height.get()
            )),
        }
    }
}

#[cfg(test)]
mod tests;

use std::fmt;

/// Typed errors for date validation.
///
/// Each variant maps to a specific user-facing message in the UI layer.
#[derive(Debug, Clone, PartialEq)]
pub enum DateError {
    /// Day is outside valid range (0 or > 31)
    InvalidDay,
    /// Month is outside 1-12
    InvalidMonth,
    /// Year is outside acceptable range (e.g., 0)
    InvalidYear,
    /// Day is valid in isolation but impossible for the given month/year
    /// (e.g., Feb 30, Apr 31, Feb 29 on non-leap year)
    ImpossibleDate,
}

impl fmt::Display for DateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DateError::InvalidDay => write!(f, "Day must be between 1 and 31"),
            DateError::InvalidMonth => write!(f, "Month must be between 1 and 12"),
            DateError::InvalidYear => write!(f, "Year must be greater than 0"),
            DateError::ImpossibleDate => {
                write!(f, "This date does not exist for the given month/year")
            }
        }
    }
}

impl std::error::Error for DateError {}

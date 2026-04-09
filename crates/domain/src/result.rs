use crate::birth_date::BirthDate;
use crate::zodiac_sign::ZodiacSign;

/// Packages a zodiac calculation result with its context.
#[derive(Debug, Clone, PartialEq)]
pub struct ZodiacResult {
    pub sign: ZodiacSign,
    pub message: String,
    pub date: BirthDate,
}

impl ZodiacResult {
    /// Creates a new `ZodiacResult` from a validated `BirthDate`.
    pub fn from_birth_date(date: BirthDate) -> Self {
        let sign = date.zodiac_sign();
        let message = format!(
            "Born on {}/{}/{} — you are {} {}!",
            date.day(),
            date.month(),
            date.year(),
            sign.emoji(),
            sign.name(),
        );
        Self {
            sign,
            message,
            date,
        }
    }
}

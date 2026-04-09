use crate::error::DateError;
use crate::zodiac_sign::ZodiacSign;

/// A validated birth date. Construction via `BirthDate::new()` guarantees
/// the date is valid — parse-don't-validate pattern.
#[derive(Debug, Clone, PartialEq)]
pub struct BirthDate {
    day: u32,
    month: u32,
    year: u32,
}

impl BirthDate {
    /// Validates and constructs a `BirthDate`.
    ///
    /// Returns `Err(DateError)` if the date is invalid.
    /// Uses parse-don't-validate: if this returns `Ok`, the date is guaranteed valid.
    pub fn new(day: u32, month: u32, year: u32) -> Result<Self, DateError> {
        if year == 0 {
            return Err(DateError::InvalidYear);
        }
        if month == 0 || month > 12 {
            return Err(DateError::InvalidMonth);
        }
        if day == 0 || day > 31 {
            return Err(DateError::InvalidDay);
        }

        let max_day = Self::days_in_month(month, year);
        if day > max_day {
            return Err(DateError::ImpossibleDate);
        }

        Ok(Self { day, month, year })
    }

    /// Returns the maximum number of days for the given month/year.
    fn days_in_month(month: u32, year: u32) -> u32 {
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 => {
                if Self::is_leap_year(year) {
                    29
                } else {
                    28
                }
            }
            _ => unreachable!("month already validated to 1-12"),
        }
    }

    /// Determines whether a year is a leap year.
    ///
    /// Leap year rules:
    /// - Divisible by 4 → leap year
    /// - EXCEPT divisible by 100 → NOT a leap year
    /// - EXCEPT divisible by 400 → leap year
    fn is_leap_year(year: u32) -> bool {
        (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
    }

    /// Calculates the western zodiac sign for this birth date.
    ///
    /// Date ranges per western astrology:
    /// Capricorn: Dec 22 - Jan 19  |  Aquarius:    Jan 20 - Feb 18
    /// Pisces:    Feb 19 - Mar 20  |  Aries:       Mar 21 - Apr 19
    /// Taurus:    Apr 20 - May 20  |  Gemini:      May 21 - Jun 20
    /// Cancer:    Jun 21 - Jul 22  |  Leo:         Jul 23 - Aug 22
    /// Virgo:     Aug 23 - Sep 22  |  Libra:       Sep 23 - Oct 22
    /// Scorpio:   Oct 23 - Nov 21  |  Sagittarius: Nov 22 - Dec 21
    pub fn zodiac_sign(&self) -> ZodiacSign {
        match (self.month, self.day) {
            (1, 1..=19) => ZodiacSign::Capricorn,
            (1, 20..=31) => ZodiacSign::Aquarius,
            (2, 1..=18) => ZodiacSign::Aquarius,
            (2, 19..=29) => ZodiacSign::Pisces,
            (3, 1..=20) => ZodiacSign::Pisces,
            (3, 21..=31) => ZodiacSign::Aries,
            (4, 1..=19) => ZodiacSign::Aries,
            (4, 20..=30) => ZodiacSign::Taurus,
            (5, 1..=20) => ZodiacSign::Taurus,
            (5, 21..=31) => ZodiacSign::Gemini,
            (6, 1..=20) => ZodiacSign::Gemini,
            (6, 21..=30) => ZodiacSign::Cancer,
            (7, 1..=22) => ZodiacSign::Cancer,
            (7, 23..=31) => ZodiacSign::Leo,
            (8, 1..=22) => ZodiacSign::Leo,
            (8, 23..=31) => ZodiacSign::Virgo,
            (9, 1..=22) => ZodiacSign::Virgo,
            (9, 23..=30) => ZodiacSign::Libra,
            (10, 1..=22) => ZodiacSign::Libra,
            (10, 23..=31) => ZodiacSign::Scorpio,
            (11, 1..=21) => ZodiacSign::Scorpio,
            (11, 22..=30) => ZodiacSign::Sagittarius,
            (12, 1..=21) => ZodiacSign::Sagittarius,
            (12, 22..=31) => ZodiacSign::Capricorn,
            _ => unreachable!("BirthDate is validated — month/day always in range"),
        }
    }

    pub fn day(&self) -> u32 {
        self.day
    }

    pub fn month(&self) -> u32 {
        self.month
    }

    pub fn year(&self) -> u32 {
        self.year
    }
}

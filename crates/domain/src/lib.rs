// Domain engine: date validation and western zodiac sign calculation.
// Pure Rust — zero UI dependencies.

mod birth_date;
mod error;
mod result;
mod zodiac_sign;

pub use birth_date::BirthDate;
pub use error::DateError;
pub use result::ZodiacResult;
pub use zodiac_sign::ZodiacSign;

#[cfg(test)]
mod tests {
    use super::*;

    // ── Date Validation: Valid dates ────────────────────────────────

    #[test]
    fn valid_standard_date() {
        let result = BirthDate::new(15, 6, 1990);
        assert!(result.is_ok());
    }

    #[test]
    fn valid_leap_year_feb_29() {
        // 2000 is a leap year (divisible by 400)
        let result = BirthDate::new(29, 2, 2000);
        assert!(result.is_ok());
    }

    #[test]
    fn valid_leap_year_feb_29_divisible_by_4() {
        // 2024 is a leap year (divisible by 4, not by 100)
        let result = BirthDate::new(29, 2, 2024);
        assert!(result.is_ok());
    }

    #[test]
    fn valid_jan_31() {
        let result = BirthDate::new(31, 1, 1990);
        assert!(result.is_ok());
    }

    #[test]
    fn valid_dec_31() {
        let result = BirthDate::new(31, 12, 1990);
        assert!(result.is_ok());
    }

    // ── Date Validation: Invalid dates ─────────────────────────────

    #[test]
    fn invalid_month_zero() {
        let result = BirthDate::new(1, 0, 1990);
        assert_eq!(result, Err(DateError::InvalidMonth));
    }

    #[test]
    fn invalid_month_13() {
        let result = BirthDate::new(1, 13, 1990);
        assert_eq!(result, Err(DateError::InvalidMonth));
    }

    #[test]
    fn invalid_day_zero() {
        let result = BirthDate::new(0, 6, 1990);
        assert_eq!(result, Err(DateError::InvalidDay));
    }

    #[test]
    fn invalid_day_32() {
        let result = BirthDate::new(32, 1, 1990);
        assert_eq!(result, Err(DateError::InvalidDay));
    }

    #[test]
    fn invalid_year_zero() {
        let result = BirthDate::new(1, 1, 0);
        assert_eq!(result, Err(DateError::InvalidYear));
    }

    // ── Date Validation: Impossible dates ──────────────────────────

    #[test]
    fn impossible_feb_30() {
        let result = BirthDate::new(30, 2, 2000);
        assert_eq!(result, Err(DateError::ImpossibleDate));
    }

    #[test]
    fn impossible_feb_29_non_leap() {
        // 2001 is NOT a leap year
        let result = BirthDate::new(29, 2, 2001);
        assert_eq!(result, Err(DateError::ImpossibleDate));
    }

    #[test]
    fn impossible_feb_29_century_non_leap() {
        // 1900 is NOT a leap year (divisible by 100 but not 400)
        let result = BirthDate::new(29, 2, 1900);
        assert_eq!(result, Err(DateError::ImpossibleDate));
    }

    #[test]
    fn impossible_apr_31() {
        let result = BirthDate::new(31, 4, 1990);
        assert_eq!(result, Err(DateError::ImpossibleDate));
    }

    #[test]
    fn impossible_jun_31() {
        let result = BirthDate::new(31, 6, 1990);
        assert_eq!(result, Err(DateError::ImpossibleDate));
    }

    #[test]
    fn impossible_sep_31() {
        let result = BirthDate::new(31, 9, 1990);
        assert_eq!(result, Err(DateError::ImpossibleDate));
    }

    #[test]
    fn impossible_nov_31() {
        let result = BirthDate::new(31, 11, 1990);
        assert_eq!(result, Err(DateError::ImpossibleDate));
    }

    // ── Zodiac Sign: Mid-range dates for all 12 signs ─────────────

    #[test]
    fn zodiac_aries_midrange() {
        let bd = BirthDate::new(5, 4, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Aries);
    }

    #[test]
    fn zodiac_taurus_midrange() {
        let bd = BirthDate::new(5, 5, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Taurus);
    }

    #[test]
    fn zodiac_gemini_midrange() {
        let bd = BirthDate::new(5, 6, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Gemini);
    }

    #[test]
    fn zodiac_cancer_midrange() {
        let bd = BirthDate::new(5, 7, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Cancer);
    }

    #[test]
    fn zodiac_leo_midrange() {
        let bd = BirthDate::new(15, 8, 1995).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Leo);
    }

    #[test]
    fn zodiac_virgo_midrange() {
        let bd = BirthDate::new(5, 9, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Virgo);
    }

    #[test]
    fn zodiac_libra_midrange() {
        let bd = BirthDate::new(5, 10, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Libra);
    }

    #[test]
    fn zodiac_scorpio_midrange() {
        let bd = BirthDate::new(5, 11, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Scorpio);
    }

    #[test]
    fn zodiac_sagittarius_midrange() {
        let bd = BirthDate::new(5, 12, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Sagittarius);
    }

    #[test]
    fn zodiac_capricorn_midrange_dec() {
        let bd = BirthDate::new(25, 12, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Capricorn);
    }

    #[test]
    fn zodiac_capricorn_midrange_jan() {
        let bd = BirthDate::new(10, 1, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Capricorn);
    }

    #[test]
    fn zodiac_aquarius_midrange() {
        let bd = BirthDate::new(5, 2, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Aquarius);
    }

    #[test]
    fn zodiac_pisces_midrange() {
        let bd = BirthDate::new(5, 3, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Pisces);
    }

    // ── Zodiac Sign: Boundary dates ───────────────────────────────

    // Capricorn boundaries (year-wrapping)
    #[test]
    fn boundary_capricorn_start_dec22() {
        let bd = BirthDate::new(22, 12, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Capricorn);
    }

    #[test]
    fn boundary_capricorn_end_jan19() {
        let bd = BirthDate::new(19, 1, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Capricorn);
    }

    #[test]
    fn boundary_sagittarius_end_dec21() {
        let bd = BirthDate::new(21, 12, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Sagittarius);
    }

    // Capricorn → Aquarius boundary
    #[test]
    fn boundary_aquarius_start_jan20() {
        let bd = BirthDate::new(20, 1, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Aquarius);
    }

    #[test]
    fn boundary_aquarius_end_feb18() {
        let bd = BirthDate::new(18, 2, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Aquarius);
    }

    // Aquarius → Pisces boundary
    #[test]
    fn boundary_pisces_start_feb19() {
        let bd = BirthDate::new(19, 2, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Pisces);
    }

    #[test]
    fn boundary_pisces_end_mar20() {
        let bd = BirthDate::new(20, 3, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Pisces);
    }

    // Pisces → Aries boundary
    #[test]
    fn boundary_aries_start_mar21() {
        let bd = BirthDate::new(21, 3, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Aries);
    }

    #[test]
    fn boundary_aries_end_apr19() {
        let bd = BirthDate::new(19, 4, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Aries);
    }

    // Aries → Taurus boundary
    #[test]
    fn boundary_taurus_start_apr20() {
        let bd = BirthDate::new(20, 4, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Taurus);
    }

    #[test]
    fn boundary_taurus_end_may20() {
        let bd = BirthDate::new(20, 5, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Taurus);
    }

    // Taurus → Gemini boundary
    #[test]
    fn boundary_gemini_start_may21() {
        let bd = BirthDate::new(21, 5, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Gemini);
    }

    #[test]
    fn boundary_gemini_end_jun20() {
        let bd = BirthDate::new(20, 6, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Gemini);
    }

    // Gemini → Cancer boundary
    #[test]
    fn boundary_cancer_start_jun21() {
        let bd = BirthDate::new(21, 6, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Cancer);
    }

    #[test]
    fn boundary_cancer_end_jul22() {
        let bd = BirthDate::new(22, 7, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Cancer);
    }

    // Cancer → Leo boundary
    #[test]
    fn boundary_leo_start_jul23() {
        let bd = BirthDate::new(23, 7, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Leo);
    }

    #[test]
    fn boundary_leo_end_aug22() {
        let bd = BirthDate::new(22, 8, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Leo);
    }

    // Leo → Virgo boundary
    #[test]
    fn boundary_virgo_start_aug23() {
        let bd = BirthDate::new(23, 8, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Virgo);
    }

    #[test]
    fn boundary_virgo_end_sep22() {
        let bd = BirthDate::new(22, 9, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Virgo);
    }

    // Virgo → Libra boundary
    #[test]
    fn boundary_libra_start_sep23() {
        let bd = BirthDate::new(23, 9, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Libra);
    }

    #[test]
    fn boundary_libra_end_oct22() {
        let bd = BirthDate::new(22, 10, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Libra);
    }

    // Libra → Scorpio boundary
    #[test]
    fn boundary_scorpio_start_oct23() {
        let bd = BirthDate::new(23, 10, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Scorpio);
    }

    #[test]
    fn boundary_scorpio_end_nov21() {
        let bd = BirthDate::new(21, 11, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Scorpio);
    }

    // Scorpio → Sagittarius boundary
    #[test]
    fn boundary_sagittarius_start_nov22() {
        let bd = BirthDate::new(22, 11, 1990).unwrap();
        assert_eq!(bd.zodiac_sign(), ZodiacSign::Sagittarius);
    }

    // Note: boundary_sagittarius_end_dec21 is tested above in the Capricorn section

    // ── ZodiacSign methods ─────────────────────────────────────────

    #[test]
    fn sign_name_returns_correct_string() {
        assert_eq!(ZodiacSign::Aries.name(), "Aries");
        assert_eq!(ZodiacSign::Capricorn.name(), "Capricorn");
    }

    #[test]
    fn sign_emoji_returns_unicode() {
        assert_eq!(ZodiacSign::Aries.emoji(), "\u{2648}");
        assert_eq!(ZodiacSign::Pisces.emoji(), "\u{2653}");
    }

    #[test]
    fn sign_date_range_returns_correct_string() {
        assert_eq!(ZodiacSign::Capricorn.date_range(), "Dec 22 - Jan 19");
        assert_eq!(ZodiacSign::Aries.date_range(), "Mar 21 - Apr 19");
    }

    #[test]
    fn sign_display_includes_emoji_and_name() {
        let display = format!("{}", ZodiacSign::Leo);
        assert!(display.contains("Leo"));
        assert!(display.contains("\u{264C}"));
    }

    // ── DateError Display ─────────────────────────────────────────

    #[test]
    fn date_error_display() {
        assert_eq!(
            format!("{}", DateError::InvalidMonth),
            "Month must be between 1 and 12"
        );
        assert_eq!(
            format!("{}", DateError::ImpossibleDate),
            "This date does not exist for the given month/year"
        );
    }

    // ── ZodiacResult ──────────────────────────────────────────────

    #[test]
    fn zodiac_result_from_birth_date() {
        let bd = BirthDate::new(15, 8, 1995).unwrap();
        let result = ZodiacResult::from_birth_date(bd);
        assert_eq!(result.sign, ZodiacSign::Leo);
        assert!(result.message.contains("Leo"));
        assert_eq!(result.date.day(), 15);
        assert_eq!(result.date.month(), 8);
        assert_eq!(result.date.year(), 1995);
    }
}

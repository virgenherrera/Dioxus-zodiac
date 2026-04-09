# Domain Specification

## Purpose

Pure Rust domain engine: date validation and western zodiac sign calculation.
Zero UI dependencies.

## Requirement: Date Validation

The system MUST reject invalid dates and return a typed `DateError`.
The system MUST accept leap year dates (Feb 29) for valid leap years.
The system MUST NOT accept month outside 1-12, day outside 1-31, or day
exceeding month max.

| Type | Variants |
|------|----------|
| `BirthDate` | `{ day: u32, month: u32, year: u32 }` |
| `DateError` | `InvalidDay`, `InvalidMonth`, `InvalidYear`, `ImpossibleDate` |

### Scenario: Valid standard date

- GIVEN day=15, month=6, year=1990
- WHEN `BirthDate::new()` is called
- THEN it MUST return `Ok(BirthDate)`

### Scenario: Leap year Feb 29

- GIVEN day=29, month=2, year=2000
- WHEN `BirthDate::new()` is called
- THEN it MUST return `Ok(BirthDate)`

### Scenario: Non-leap year Feb 29

- GIVEN day=29, month=2, year=2001
- WHEN `BirthDate::new()` is called
- THEN it MUST return `Err(DateError::ImpossibleDate)`

### Scenario: Invalid month

- GIVEN day=1, month=13, year=1990
- WHEN `BirthDate::new()` is called
- THEN it MUST return `Err(DateError::InvalidMonth)`

### Scenario: Day exceeds month max

- GIVEN day=31, month=4, year=1990
- WHEN `BirthDate::new()` is called
- THEN it MUST return `Err(DateError::ImpossibleDate)`

## Requirement: Zodiac Sign Calculation

The system MUST calculate the correct western zodiac sign for all 12 signs.
The system MUST handle boundary dates (first and last day of each sign).

| Sign | Start | End |
|------|-------|-----|
| Capricorn | Dec 22 | Jan 19 |
| Aquarius | Jan 20 | Feb 18 |
| Pisces | Feb 19 | Mar 20 |
| Aries | Mar 21 | Apr 19 |
| Taurus | Apr 20 | May 20 |
| Gemini | May 21 | Jun 20 |
| Cancer | Jun 21 | Jul 22 |
| Leo | Jul 23 | Aug 22 |
| Virgo | Aug 23 | Sep 22 |
| Libra | Sep 23 | Oct 22 |
| Scorpio | Oct 23 | Nov 21 |
| Sagittarius | Nov 22 | Dec 21 |

### Scenario: Mid-range date (Aries)

- GIVEN a valid BirthDate with day=5, month=4
- WHEN `calculate_sign()` is called
- THEN it MUST return `ZodiacSign::Aries`

### Scenario: Boundary start (Capricorn Dec 22)

- GIVEN a valid BirthDate with day=22, month=12
- WHEN `calculate_sign()` is called
- THEN it MUST return `ZodiacSign::Capricorn`

### Scenario: Boundary end (Capricorn Jan 19)

- GIVEN a valid BirthDate with day=19, month=1
- WHEN `calculate_sign()` is called
- THEN it MUST return `ZodiacSign::Capricorn`

### Scenario: Capricorn-Aquarius boundary

- GIVEN a valid BirthDate with day=20, month=1
- WHEN `calculate_sign()` is called
- THEN it MUST return `ZodiacSign::Aquarius`

## Requirement: ZodiacResult Packaging

The system MUST return a `ZodiacResult` containing the sign, a message,
and the original date.

| Type | Fields |
|------|--------|
| `ZodiacResult` | `sign: ZodiacSign`, `message: String`, `date: BirthDate` |

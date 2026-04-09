# Testing Specification

## Purpose

Coverage matrix across 4 platforms with tool assignments.

## Requirement: Unit Test Coverage

Unit tests MUST cover all 12 signs, all boundary dates, invalid dates,
and leap years via `cargo test -p domain`.

### Unit Test Cases

| Category | Cases |
|----------|-------|
| Valid dates | Standard date, leap year Feb 29 |
| Invalid dates | Invalid month (13), invalid day (0, 32), impossible date (Feb 30, Apr 31) |
| Leap years | Feb 29 on leap year (2000, 2024), Feb 29 on non-leap year (2001, 1900) |
| All 12 signs | Mid-range representative date for each sign |
| Boundary dates | First and last day of each zodiac sign |
| Cross-year | Capricorn Dec 22 and Jan 19 (same sign, different calendar year) |

## Requirement: E2E Platform Matrix

| Platform | Tool | Scope |
|----------|------|-------|
| Web | Playwright | Full flow + errors + 12 signs |
| Desktop | Playwright | Full flow + errors |
| Android | Maestro | Full flow + errors |
| iOS | Maestro | Smoke (happy path) |

## Requirement: Playwright E2E Scope

### Web (Chromium)

- Valid date: enter date, see correct sign
- Invalid date: enter impossible date, see error message
- All 12 signs: representative date for each, verify sign name
- Boundary dates: Jan 19 (Capricorn) vs Jan 20 (Aquarius)

### Desktop (Electron/WebView)

- Valid date: enter date, see correct sign
- Invalid date: enter impossible date, see error message

## Requirement: Maestro E2E Scope

### Android (Emulator)

- Happy path: valid date, see sign
- Invalid date: impossible date, see error
- All 12 signs: representative dates

### iOS (Simulator)

- Happy path: valid date, see sign (smoke test)
- Invalid date: impossible date, see error

## Test Commands

```bash
# Unit tests
cargo test -p domain

# E2E Web
pnpm --prefix e2e/playwright test:web

# E2E Desktop
pnpm --prefix e2e/playwright test:desktop

# E2E Mobile
maestro test e2e/maestro/flows/happy-path.yaml
```

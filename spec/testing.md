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

| Platform | Tool | Driver | Scope |
|----------|------|--------|-------|
| Web | Playwright | Chromium (desktop) | Full flow + errors + 12 signs |
| Android | Playwright | Chromium (Pixel 7 emulation) | Full flow + errors + 12 signs |
| Android (device) | Playwright | Chrome via ADB (optional) | Full flow + errors |
| Desktop | Playwright | Electron/WebView | Full flow + errors |
| iOS | Maestro | iOS Simulator | Smoke (happy path only) |

Playwright covers Web, Android, and Desktop using the same POM and TypeScript assertions.
Maestro is limited to iOS smoke tests because Playwright cannot automate mobile Safari.

## Requirement: Playwright E2E Scope

### Web (Chromium)

- Valid date: enter date, see correct sign
- Invalid date: enter impossible date, see error message
- All 12 signs: representative date for each, verify sign name
- Boundary dates: Jan 19 (Capricorn) vs Jan 20 (Aquarius)

### Android (Pixel 7 Emulation)

- Valid date: enter date, see correct sign
- Invalid date: enter impossible date, see error message
- All 12 signs: representative date for each, verify sign name
- Boundary dates: Jan 19 (Capricorn) vs Jan 20 (Aquarius)

Same POM as Web. Uses `devices["Pixel 7"]` Playwright preset (mobile viewport, touch, mobile UA).

### Android Device via ADB (Optional)

- Valid date: enter date, see correct sign
- Invalid date: enter impossible date, see error message

Uses `playwright._android` experimental API. Connects to AVD emulator or physical device.
Same POM -- `device.launchBrowser()` returns a standard `BrowserContext`.

### Desktop (Electron/WebView)

- Valid date: enter date, see correct sign
- Invalid date: enter impossible date, see error message

## Requirement: Maestro E2E Scope (iOS Only)

### iOS (Simulator)

- Happy path: valid date, see sign (smoke test only)

Maestro is NOT used for Android. Playwright handles Android via device emulation and ADB.
Maestro is limited to iOS because Playwright cannot automate mobile Safari on iOS devices.

## Test Commands

All test workflows are available as `just` recipes. Run `just --list` to see them all.

```bash
# Full CI pipeline (clean → static-checks → build → test)
just ci

# All tests (unit + E2E web + E2E android)
just test

# Unit tests
just test-unit

# E2E Web (Chromium)
just test-e2e-web

# E2E Android (Pixel 7 emulation)
just test-e2e-android

# All E2E tests (web + android)
just test-e2e

# E2E iOS (Maestro smoke only -- not in justfile, run manually)
maestro test e2e/maestro/flows/happy-path.yaml
```

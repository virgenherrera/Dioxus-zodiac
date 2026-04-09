# UI Specification

## Purpose

Dioxus components consuming the domain engine. Zero business logic in UI.

## Requirement: DatePicker Component

The UI MUST present a date input (day, month, year).
The UI MUST call domain validation on submit.
The UI MUST NOT contain date validation logic.

### Scenario: User submits valid date

- GIVEN the date picker is displayed
- WHEN user enters day=15, month=8, year=1995 and submits
- THEN the UI MUST display the ZodiacResult (Leo)

### Scenario: User submits invalid date

- GIVEN the date picker is displayed
- WHEN user enters day=31, month=2, year=1990 and submits
- THEN the UI MUST display an error message

## Requirement: ZodiacResult Component

The UI MUST display the zodiac sign name, emoji, and date range message.
The component MUST receive a `ZodiacResult` as input.
The component MUST NOT perform any calculation.

## Requirement: ErrorDisplay Component

The UI MUST map each `DateError` variant to a user-facing message:

| Variant | Message |
|---------|---------|
| `InvalidDay` | "Invalid day" |
| `InvalidMonth` | "Invalid month" |
| `InvalidYear` | "Invalid year" |
| `ImpossibleDate` | "This date does not exist" |

## Requirement: Accessibility

The UI SHOULD use semantic labels on all interactive elements.
The UI MUST expose `aria-label` or equivalent for E2E selector targeting.

## Layout

Single-screen app:

1. Header with app title
2. DatePicker component (day, month, year inputs + submit button)
3. Result area: ZodiacResult OR ErrorDisplay (mutually exclusive)

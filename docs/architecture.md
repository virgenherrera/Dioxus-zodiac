# Zodiac POC - Architecture

## Goal

Cross-platform zodiac sign calculator POC. The feature is trivially simple by design:
user selects birthdate, app validates it, calculates western zodiac sign, shows result.

The REAL goal is proving a **test-driven E2E pipeline** covers **all 4 UI platforms**:
Web, Desktop, Android, and iOS.

## Stack Decision History

```mermaid
%% Decision flow that led to the final stack
flowchart TD
    A([Initial idea]) --> B{Dioxus - Rust}
    B -->|Blocker| C[Homebrew Rust cannot add wasm32 target]
    C --> D{Pivot to React Native + Expo}
    D -->|Problem| E[No native Desktop platform]
    E --> F{Back to Dioxus + Podman}
    F -->|Solution| G([Containerized builds solve toolchain friction])
```

**Final decision**: Dioxus (Rust) with Podman for reproducible builds.
Rustup installed locally for Desktop macOS and iOS targets.

## Platform Coverage

```mermaid
%% All 4 UI platforms and their test tools
flowchart TD
    subgraph Platforms ["4 UI Platforms"]
        P1[Web - WASM in browser]
        P2[Desktop - Native macOS app]
        P3[Android - Native mobile]
        P4[iOS - Native mobile]
    end

    subgraph Build ["Build Strategy"]
        B1[Podman container - Web + Android]
        B2[Local rustup - Desktop + iOS]
    end

    subgraph E2E ["E2E Testing"]
        T1[Playwright - Web]
        T2[Playwright - Desktop]
        T3[Maestro - Android]
        T4[Maestro - iOS]
    end

    B1 --> P1
    B1 --> P3
    B2 --> P2
    B2 --> P4

    P1 --> T1
    P2 --> T2
    P3 --> T3
    P4 --> T4
```

## Architecture Layers

```mermaid
%% Strict separation of concerns
flowchart LR
    subgraph UI ["UI Layer (Dioxus)"]
        direction TB
        U1[DatePicker Component]
        U2[ZodiacResult Component]
        U3[ErrorDisplay Component]
    end

    subgraph Domain ["Domain Engine (Pure Rust)"]
        direction TB
        D1[BirthDate]
        D2[ZodiacSign]
        D3[ZodiacResult]
        D4["validate_date()"]
        D5["calculate_sign()"]
    end

    subgraph Test ["Testing Layer"]
        direction TB
        T1[Unit Tests - cargo test]
        T2[E2E Web + Desktop - Playwright POM]
        T3[E2E iOS + Android - Maestro]
    end

    UI -->|consumes| Domain
    Test -->|verifies| Domain
    Test -->|verifies| UI
```

### Golden Rules

- **UI has ZERO business logic** - only renders and calls domain
- **Domain knows NOTHING about UI** - pure Rust module, testable in isolation
- **E2E tests interact via UI only** - like a real user, never call domain directly

## Domain Model

```mermaid
%% Domain engine types
classDiagram
    class BirthDate {
        +u32 day
        +u32 month
        +u32 year
        +new(day, month, year) Result~BirthDate, DateError~
        +is_valid() bool
    }

    class ZodiacSign {
        <<enumeration>>
        Aries
        Taurus
        Gemini
        Cancer
        Leo
        Virgo
        Libra
        Scorpio
        Sagittarius
        Capricorn
        Aquarius
        Pisces
        +name() String
        +date_range() String
        +emoji() String
    }

    class ZodiacResult {
        +ZodiacSign sign
        +String message
        +BirthDate date
    }

    class DateError {
        <<enumeration>>
        InvalidDay
        InvalidMonth
        InvalidYear
        ImpossibleDate
    }

    BirthDate --> ZodiacSign : calculate_sign()
    BirthDate --> DateError : validation can fail
    ZodiacSign --> ZodiacResult : packaged into
    BirthDate --> ZodiacResult : packaged into
```

## Testing Strategy

```mermaid
%% Test pyramid with tools per layer
flowchart TD
    subgraph Unit ["Unit Tests (cargo test)"]
        UT1[Date validation]
        UT2[All 12 signs calculation]
        UT3[Boundary dates between signs]
        UT4[Invalid dates]
        UT5[Leap years]
    end

    subgraph E2EWeb ["E2E Web + Desktop (Playwright POM + AAA)"]
        ET1[Full flow - valid date]
        ET2[Invalid date handling]
        ET3[All 12 signs coverage]
        ET4[Edge cases]
    end

    subgraph E2EMobile ["E2E Mobile (Maestro)"]
        MT1[iOS - Full flow]
        MT2[iOS - Invalid date]
        MT3[Android - Full flow]
        MT4[Android - Invalid date]
    end

    Unit -->|fast, no UI| E2EWeb
    E2EWeb -->|browser + desktop| E2EMobile
```

### Playwright (Web + Desktop)

- **Page Object Model**: one page object, reused for web and desktop
- **AAA pattern**: Arrange (navigate, prepare), Act (pick date, submit), Assert (verify sign)
- **Drivers**: browser for web, Electron/WebView for desktop
- **Selectors**: semantic (role, text, label), `data-testid` as fallback

### Maestro (iOS + Android)

- **Same YAML flows** run on both platforms
- **Declarative**: `tapOn`, `inputText`, `assertVisible`
- **No code needed**: YAML only
- **Scope**: full flows, not just smoke tests

## Build Strategy

```mermaid
%% Podman container vs local builds
flowchart LR
    subgraph Container ["Podman Container"]
        direction TB
        C1[rustup + stable toolchain]
        C2[wasm32-unknown-unknown target]
        C3[dioxus-cli dx]
        C4[Android SDK]
        C1 --> C2 --> C3
    end

    subgraph Local ["Local macOS"]
        direction TB
        L1[rustup + stable]
        L2[Xcode + CocoaPods]
        L3[dioxus-cli dx]
    end

    Container -->|builds| W[Web WASM]
    Container -->|builds| A[Android APK]
    Local -->|builds| D[Desktop macOS]
    Local -->|builds| I[iOS App]
```

## Repo Structure

```text
zodiac/
  Containerfile              -- Podman build environment
  Cargo.toml                 -- Workspace root
  Dioxus.toml                -- Dioxus config (generated by dx)
  docs/
    architecture.md          -- This document
    prompt.md                -- Fresh agent bootstrap prompt
  spec/
    domain.md                -- Domain engine spec
    ui.md                    -- UI spec
    testing.md               -- Testing spec
    pom.md                   -- Page Object Model spec
  crates/
    domain/
      Cargo.toml             -- Pure crate, no UI deps
      src/
        lib.rs
        birth_date.rs        -- BirthDate + validation
        zodiac_sign.rs       -- ZodiacSign enum + calculation
        result.rs            -- ZodiacResult
  src/
    main.rs                  -- Dioxus entry point (generated by dx)
    components/
      date_picker.rs         -- Date selection component
      zodiac_result.rs       -- Result display component
  e2e/
    playwright/
      package.json           -- Playwright deps
      playwright.config.ts   -- Config with web + desktop projects
      pages/
        base.page.ts         -- Base page class
        zodiac.page.ts       -- Zodiac page object
      tests/
        zodiac.spec.ts       -- E2E tests (AAA pattern)
    maestro/
      flows/
        happy-path.yaml      -- Valid date, see sign
        invalid-date.yaml    -- Invalid date, see error
        all-signs.yaml       -- All 12 signs
  public/                    -- Static assets (generated by dx)
```

## Commands

```bash
# Build (container)
podman build -t zodiac-builder .
podman run zodiac-builder dx build --platform web

# Development (local)
dx serve                           # Web dev server
dx serve --platform desktop        # Desktop dev server

# Unit tests
cargo test -p domain               # Domain engine only

# E2E Web
pnpm --prefix e2e/playwright test:web

# E2E Desktop
pnpm --prefix e2e/playwright test:desktop

# E2E Mobile
maestro test e2e/maestro/flows/happy-path.yaml
```

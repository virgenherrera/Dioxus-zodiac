# Zodiac POC - Architecture

## Table of Contents

- [Goal](#goal)
- [Stack Decision History](#stack-decision-history)
- [Platform Coverage](#platform-coverage)
- [Architecture Layers](#architecture-layers)
  - [Golden Rules](#golden-rules)
- [Domain Model](#domain-model)
- [Testing Strategy](#testing-strategy)
  - [Playwright (Web + Android)](#playwright-web--android)
  - [Maestro (iOS Smoke Only)](#maestro-ios-smoke-only)
- [Build Strategy](#build-strategy)
- [Repo Structure](#repo-structure)
- [Commands](#commands)

## Goal

Cross-platform zodiac sign calculator POC. The feature is trivially simple by design:
user selects birthdate, app validates it, calculates western zodiac sign, shows result.

The REAL goal is proving a **test-driven E2E pipeline** covers **all 4 UI platforms**:
Web, Desktop, Android, and iOS.

[↑ Back to top](#table-of-contents)

## Stack Decision History

```mermaid
%% Decision flow that led to the final stack
flowchart TD
    A([Initial idea]) --> B{Dioxus - Rust}
    B -->|Blocker| C[Homebrew Rust cannot add wasm32 target]
    C --> D{Pivot to React Native + Expo}
    D -->|Problem| E[No native Desktop platform]
    E --> F{Back to Dioxus + local rustup}
    F -->|Solution| G([Local rustup with targets solves toolchain friction])
```

**Final decision**: Dioxus (Rust) with local rustup for all builds.
Targets added via `rustup target add` for each platform.

[↑ Back to top](#table-of-contents)

## Platform Coverage

```mermaid
%% All 4 UI platforms and their test tools
flowchart TD
    subgraph Platforms ["4 UI Platforms"]
        P1[Web - WASM in browser]
        P2[Desktop - Native macOS app]
        P3[Android - WASM in Chrome]
        P4[iOS - Native mobile]
    end

    subgraph Build ["Build Strategy - Local Only"]
        B1[rustup + wasm32 target - Web]
        B2[rustup + desktop target - Desktop]
        B3[rustup + Android SDK - Android]
        B4[rustup + Xcode - iOS]
    end

    subgraph E2E ["E2E Testing"]
        T1[Playwright - Web Chromium]
        T2[Playwright - Android Pixel 7 emulation]
        T3[Maestro - iOS smoke only]
    end

    B1 --> P1
    B2 --> P2
    B3 --> P3
    B4 --> P4

    P1 --> T1
    P3 --> T2
    P4 --> T3
```

> **Note:** Desktop E2E (Playwright Electron/WebView) is planned but not yet wired up.
> The Playwright config has a commented-out desktop project placeholder.

[↑ Back to top](#table-of-contents)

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
        D4[DateError]
    end

    subgraph Test ["Testing Layer"]
        direction TB
        T1[Unit Tests - cargo test]
        T2[E2E Web + Android - Playwright POM]
        T3[E2E iOS smoke - Maestro]
    end

    UI -->|consumes| Domain
    Test -->|verifies| Domain
    Test -->|verifies| UI
```

### Golden Rules

- **UI has ZERO business logic** -- only renders and calls domain
- **Domain knows NOTHING about UI** -- pure Rust module, testable in isolation
- **E2E tests interact via UI only** -- like a real user, never call domain directly

[↑ Back to top](#table-of-contents)

## Domain Model

```mermaid
%% Domain engine types (matches crates/domain/src/)
classDiagram
    class BirthDate {
        -u32 day
        -u32 month
        -u32 year
        +new(day, month, year) Result~BirthDate, DateError~
        +zodiac_sign() ZodiacSign
        +day() u32
        +month() u32
        +year() u32
        -days_in_month(month, year) u32
        -is_leap_year(year) bool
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
        +name() str
        +emoji() str
        +date_range() str
        +fmt::Display
    }

    class ZodiacResult {
        +ZodiacSign sign
        +String message
        +BirthDate date
        +from_birth_date(BirthDate) ZodiacResult
    }

    class DateError {
        <<enumeration>>
        InvalidDay
        InvalidMonth
        InvalidYear
        ImpossibleDate
        +fmt::Display
        +std::error::Error
    }

    BirthDate --> ZodiacSign : zodiac_sign()
    BirthDate --> DateError : new() can fail with
    ZodiacResult --> ZodiacSign : contains
    ZodiacResult --> BirthDate : contains
```

[↑ Back to top](#table-of-contents)

## Testing Strategy

```mermaid
%% Test pyramid with tools per layer
flowchart TD
    subgraph Unit ["Unit Tests (cargo test -p domain)"]
        UT1[Date validation - valid, invalid, impossible]
        UT2[All 12 signs - mid-range dates]
        UT3[Boundary dates - sign transitions]
        UT4[Leap years - 2000, 2024, 1900, 2001]
        UT5[ZodiacSign methods - name, emoji, date_range, Display]
        UT6[DateError Display messages]
        UT7[ZodiacResult::from_birth_date]
    end

    subgraph E2EPlaywright ["E2E Web + Android (Playwright POM + AAA)"]
        ET1[Happy path - valid date shows sign]
        ET2[Error path - impossible date shows error]
        ET3[All 12 signs - parameterized]
        ET4[Boundary dates - all sign transitions]
    end

    subgraph E2EiOS ["E2E iOS Smoke (Maestro)"]
        MT1[Happy path - valid date shows sign]
        MT2[Invalid date - shows error message]
    end

    Unit -->|fast, no UI| E2EPlaywright
    E2EPlaywright -->|browser + mobile emulation| E2EiOS
```

### Playwright (Web + Android)

- **Page Object Model**: `ZodiacPage` extends `BasePage`, reused for web and android projects
- **AAA pattern**: Arrange (navigate, wait for WASM hydration), Act (select date, submit), Assert (verify sign)
- **Projects**: `web` (Desktop Chrome) and `android` (Pixel 7 mobile emulation)
- **Desktop**: placeholder in config, not yet active
- **Selectors**: semantic-first (role, label), `data-testid` as fallback
- **Key advantage**: same TypeScript assertions, same POM, same test runner across platforms

### Maestro (iOS Smoke Only)

- **Scope**: two YAML flows -- happy path and invalid date
- **Declarative**: `tapOn`, `inputText`, `assertVisible`
- **No code needed**: YAML only
- **Why limited**: Playwright cannot automate mobile Safari; Maestro fills this gap minimally
- **Why not more**: YAML DSL lacks assertions, POM, code reuse -- unsuitable for intensive E2E

[↑ Back to top](#table-of-contents)

## Build Strategy

```mermaid
%% Local builds only -- no containers
flowchart LR
    subgraph Local ["Local macOS (rustup + dx)"]
        direction TB
        L1[rustup + stable toolchain]
        L2[wasm32-unknown-unknown target]
        L3[dioxus-cli dx]
        L4[Android SDK + NDK]
        L5[Xcode + CocoaPods]
    end

    Local -->|dx build --platform web| W[Web WASM]
    Local -->|dx build --platform android| A[Android APK]
    Local -->|dx build --platform desktop| D[Desktop macOS]
    Local -->|dx build --platform ios| I[iOS App]
```

[↑ Back to top](#table-of-contents)

## Repo Structure

```text
zodiac/
  .claude/
    settings.json              -- Claude Code settings
  .vscode/
    extensions.json            -- Recommended extensions (7)
    launch.json                -- Debug configs (5)
    tasks.json                 -- Dev/build/test tasks (10)
    settings.json              -- Rust-analyzer + test explorer
  .gitignore
  AGENTS.md                    -- Agent instructions
  Cargo.toml                   -- Workspace root (dioxus 0.7.1 + domain crate)
  Cargo.lock
  Dioxus.toml                  -- Dioxus config (web app title, resources)
  justfile                     -- CI, build, test, and release recipes
  assets/
    favicon.ico
    header.svg
    main.css                   -- Global stylesheet
  docs/
    architecture.md            -- This document
    playwright-android-viability.md -- Playwright Android research
    tutorial.md                -- SDD workflow tutorial
  spec/
    domain.md                  -- Domain engine spec
    ui.md                      -- UI spec
    testing.md                 -- Testing spec
    pom.md                     -- Page Object Model spec
  crates/
    domain/
      Cargo.toml               -- Pure crate, no UI deps
      src/
        lib.rs                 -- Public API + unit tests
        birth_date.rs          -- BirthDate struct + validation + zodiac_sign()
        zodiac_sign.rs         -- ZodiacSign enum + name/emoji/date_range/Display
        result.rs              -- ZodiacResult + from_birth_date()
        error.rs               -- DateError enum + Display + Error
  src/
    main.rs                    -- Dioxus entry point (App component)
    components/
      mod.rs                   -- Module declarations
      date_picker.rs           -- Date selection component
      zodiac_result.rs         -- Result display component
      error_display.rs         -- Error display component
  e2e/
    playwright/
      .gitignore
      package.json             -- Playwright deps + test scripts
      pnpm-lock.yaml
      tsconfig.json
      playwright.config.ts     -- Projects: web + android (desktop placeholder)
      pages/
        base.page.ts           -- BasePage: goto() + waitForRender()
        zodiac.page.ts         -- ZodiacPage: selectDate(), submit(), queries
      tests/
        zodiac.spec.ts         -- E2E tests (AAA pattern, parameterized)
    maestro/
      flows/
        happy-path.yaml        -- Valid date, see sign (Leo)
        invalid-date.yaml      -- Impossible date (Feb 31), see error
```

[↑ Back to top](#table-of-contents)

## Commands

All build, test, and CI workflows are orchestrated via `justfile`. Run `just --list`
to see every available recipe.

```bash
# Development
just dev                           # Web dev server (localhost:8080)
dx serve --platform desktop        # Desktop dev server

# CI pipeline (clean → static-checks → build → test)
just ci

# Static checks
just static-checks                 # lint + format check
just lint                          # clippy with deny warnings
just fmt-check                     # cargo fmt --check

# Tests
just test                          # All tests (unit + E2E)
just test-unit                     # Domain unit tests (60)
just test-e2e-web                  # Playwright web E2E (38)
just test-e2e-android              # Playwright android E2E (38)

# Build
just build                         # Web + desktop release builds
just build-web                     # Web WASM only
just build-desktop                 # Desktop macOS only

# Release artifacts (→ release/{platform}/)
just release                       # All 4 platforms
just release-web                   # Web → release/web/
just release-desktop               # Desktop → release/desktop/
just release-android               # Android → release/android/
just release-ios                   # iOS → release/ios/

# Cleanup
just clean                         # Remove dist/, release/, target/dx/
just nuke                          # clean + cargo clean
```

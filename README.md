# Zodiac

A cross-platform zodiac sign calculator built with Dioxus (Rust) targeting Web,
Desktop, Android, and iOS from a single codebase.

The feature is trivially simple **by design**. User picks a birthdate, the app
validates it, calculates the western zodiac sign, shows the result. That is the
entire feature. The real goal was never the calculator -- it was proving that a
**spec-driven, test-first E2E pipeline** can cover all 4 UI platforms with clean
architecture and zero business logic in the UI layer.

## Table of Contents

- [Test Coverage](#test-coverage)
- [Why This Architecture](#why-this-architecture)
- [Stack](#stack)
- [Quick Start](#quick-start)
  - [Prerequisites](#prerequisites)
  - [Run the App](#run-the-app)
  - [Run Tests](#run-tests)
  - [Local CI Pipeline](#local-ci-pipeline)
  - [Build for Production](#build-for-production)
  - [Release Artifacts](#release-artifacts)
  - [Cleanup](#cleanup)
- [Project Structure](#project-structure)
- [Architecture](#architecture)
- [Testing Strategy](#testing-strategy)
- [Lessons Learned](#lessons-learned)
- [Deep Dives](#deep-dives)

## Test Coverage

| Layer | Tool | Count | Scope |
|-------|------|------:|-------|
| Unit | `cargo test` | 60 | Domain engine: all 12 signs, boundaries, invalid dates, leap years |
| E2E Web | Playwright (Chromium) | 38 | Full flow + errors + all 12 signs + boundaries |
| E2E Android | Playwright (Pixel 7 emulation) | 38 | Same suite, mobile viewport + touch + mobile UA |
| E2E iOS | Maestro (Simulator) | smoke | Happy path only (YAML declarative) |
| **Total** | | **136+** | |

[↑ Back to top](#table-of-contents)

## Why This Architecture

The zodiac calculator is a means to an end. Here is what actually matters:

- **Spec-first**: Every line of code was preceded by specs. Every spec was
  preceded by a proposal. Nothing was implemented without a written contract.
- **TDD at every layer**: Unit tests defined before domain code. E2E scenarios
  defined before UI code. Red-green-refactor throughout.
- **Clean separation**: Pure Rust domain engine with zero UI dependencies.
  Dioxus UI shell that only renders and calls domain functions. No business
  logic leaks into components.
- **Unified E2E**: One Page Object Model, one test runner (Playwright), same
  TypeScript assertions across Web, Android, and Desktop. Maestro fills the
  iOS gap where Playwright cannot reach.
- **Spec-Driven Development (SDD)**: The full pipeline --
  `proposal -> specs/design -> tasks -> apply -> verify -> archive` -- was
  used to plan and execute every phase.

[↑ Back to top](#table-of-contents)

## Stack

- **UI**: [Dioxus](https://dioxuslabs.com/) 0.7 (Rust) -- single codebase for
  Web (WASM), Desktop (native), Android, iOS
- **Domain**: Pure Rust crate -- zero dependencies, testable in isolation
- **Build**: Local `rustup` with platform targets (`wasm32-unknown-unknown`, etc.)
- **CI/Build**: [just](https://just.systems/) task runner (`justfile`) -- CI pipeline,
  builds, tests, releases, cleanup
- **E2E**: Playwright with POM + AAA pattern (Web, Android, Desktop) and
  Maestro YAML flows (iOS smoke)
- **Unit Tests**: `cargo test` on the domain crate

[↑ Back to top](#table-of-contents)

## Quick Start

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) via `rustup`
- WASM target: `rustup target add wasm32-unknown-unknown`
- [Dioxus CLI](https://dioxuslabs.com/): `cargo install dioxus-cli`
- [just](https://just.systems/): `brew install just` (task runner for CI/build/test recipes)
- [Node.js](https://nodejs.org/) + [pnpm](https://pnpm.io/) (for Playwright)
- Playwright browsers: `pnpm --prefix e2e/playwright install && pnpm --prefix e2e/playwright exec playwright install`

### Run the App

```bash
dx serve                          # Web dev server (localhost)
dx serve --platform desktop       # Desktop dev server
```

### Run Tests

```bash
just test                          # All tests (unit + E2E web + E2E android)
just test-unit                     # Unit tests only (domain engine, 60 tests)
just test-e2e                      # All E2E tests (web + android)
just test-e2e-web                  # E2E Web only (Chromium, 38 tests)
just test-e2e-android              # E2E Android only (Pixel 7 emulation, 38 tests)
```

### Local CI Pipeline

```bash
just ci                            # clean → static-checks → build → test
just static-checks                 # lint (clippy) + format check
just lint                          # clippy with deny warnings
just fmt-check                     # cargo fmt --check
```

### Build for Production

```bash
just build                         # Build all platforms (web + desktop)
just build-web                     # Web WASM only
just build-desktop                 # Desktop macOS only
```

### Release Artifacts

```bash
just release                       # All platforms → release/{platform}/
just release-web                   # Web → release/web/
just release-desktop               # Desktop → release/desktop/
just release-android               # Android → release/android/
just release-ios                   # iOS → release/ios/
```

### Cleanup

```bash
just clean                         # Remove dist/, release/, target/dx/
just nuke                          # clean + cargo clean (nuclear option)
```

[↑ Back to top](#table-of-contents)

## Project Structure

```text
zodiac/
  Cargo.toml                       -- Workspace root
  Dioxus.toml                      -- Dioxus project config (generated by dx)
  justfile                         -- CI, build, test, and release recipes
  AGENTS.md                        -- Agent persona and project rules
  .vscode/
    extensions.json                -- Recommended extensions (7)
    launch.json                    -- Debug configs (5)
    tasks.json                     -- Dev/build/test tasks (10)
    settings.json                  -- Rust-analyzer + test explorer
  crates/
    domain/
      src/
        lib.rs                     -- Module root, re-exports, 60 unit tests
        birth_date.rs              -- BirthDate struct + validation + sign calculation
        zodiac_sign.rs             -- ZodiacSign enum (12 signs, name, emoji, date range)
        result.rs                  -- ZodiacResult (sign + message + date)
        error.rs                   -- DateError enum (InvalidDay, InvalidMonth, etc.)
  src/
    main.rs                        -- Dioxus entry point, AppState management
    components/
      mod.rs                       -- Component module declarations
      date_picker.rs               -- Date selection (calls domain, zero logic)
      zodiac_result.rs             -- Result display (sign + message)
      error_display.rs             -- Validation error display
  e2e/
    playwright/
      playwright.config.ts         -- Projects: web + android (Pixel 7) + desktop
      pages/
        base.page.ts               -- Base page class
        zodiac.page.ts             -- Zodiac page object (shared across platforms)
      tests/
        zodiac.spec.ts             -- 38 E2E tests (AAA pattern)
    maestro/
      flows/
        happy-path.yaml            -- iOS smoke: valid date, see sign
        invalid-date.yaml          -- iOS smoke: invalid date, see error
  spec/
    domain.md                      -- Domain engine contracts and test scenarios
    ui.md                          -- UI components, layout, accessibility
    testing.md                     -- Coverage matrix across all platforms
    pom.md                         -- Page Object Model structure and selectors
  docs/
    architecture.md                -- Full architecture with Mermaid diagrams
    tutorial.md                    -- Step-by-step build tutorial using SDD
    playwright-android-viability.md -- Playwright Android research notes
```

[↑ Back to top](#table-of-contents)

## Architecture

The architecture enforces three golden rules:

1. **UI has ZERO business logic** -- components only render and call domain functions
2. **Domain knows NOTHING about UI** -- pure Rust module, testable in isolation
3. **E2E tests interact via UI only** -- like a real user, never calling domain directly

```text
+------------------+     +---------------------+     +------------------+
|   UI Layer       |     |   Domain Engine      |     |  Testing Layer   |
|   (Dioxus)       |---->|   (Pure Rust)        |<----|  (cargo + PW)    |
|                  |     |                      |     |                  |
|  DatePicker      |     |  BirthDate           |     |  60 unit tests   |
|  ZodiacResult    |     |  ZodiacSign          |     |  38 web E2E      |
|  ErrorDisplay    |     |  ZodiacResult        |     |  38 android E2E  |
|                  |     |  DateError           |     |  Maestro smoke   |
+------------------+     +---------------------+     +------------------+
```

For the full architecture with Mermaid diagrams, decision history, and domain
model: [docs/architecture.md](docs/architecture.md).

[↑ Back to top](#table-of-contents)

## Testing Strategy

Playwright is the backbone. One POM, one test runner, three platforms:

- **Web**: Chromium desktop browser
- **Android**: Chromium with Pixel 7 device emulation (mobile viewport, touch events, mobile UA)
- **Android Device** (optional): Chrome on a real device or AVD emulator via `_android` experimental API
- **Desktop**: Electron/WebView driver

Maestro covers the gap Playwright cannot reach:

- **iOS**: Declarative YAML smoke tests on iOS Simulator (Playwright cannot automate mobile Safari)

All Playwright tests follow **POM + AAA**:

- **Page Object Model**: Selectors and interactions encapsulated in page classes
- **Arrange-Act-Assert**: Every test has clear setup, interaction, and verification phases
- **Semantic selectors**: `role`, `text`, `label` first; `data-testid` as fallback

For the full coverage matrix and test case breakdown: [spec/testing.md](spec/testing.md).

[↑ Back to top](#table-of-contents)

## Lessons Learned

1. **Use CLI scaffolding.** The `AGENTS.md` checklist said `dx new`. A sub-agent
   ignored it and hand-crafted the build config. Hours of WASM compilation
   failures followed. The fix was doing what the checklist said in the first
   place. Framework CLIs encode hundreds of hours of community experience.
   Use them.

2. **Use project tools, not system tools.** Homebrew Rust cannot add cross-compilation
   targets. Local `rustup` can. This single discovery unblocked the entire
   project after an initial pivot to React Native.

3. **Test before commit.** Every domain function had tests before it had an
   implementation. Every UI component had E2E scenarios defined before it was
   built. Red-green-refactor is not a suggestion.

4. **Verify against the original proposal.** The original plan called for Podman
   containers. The user asked "why containerize if the tools are local?" The
   plan was wrong. Two `rustup` commands replaced an entire build infrastructure
   layer. Plans are not sacred.

For the full build story with SDD walkthrough: [docs/tutorial.md](docs/tutorial.md).

[↑ Back to top](#table-of-contents)

## Deep Dives

| Document | What it covers |
|----------|----------------|
| [docs/architecture.md](docs/architecture.md) | Full architecture, Mermaid diagrams, domain model, build strategy |
| [docs/tutorial.md](docs/tutorial.md) | Step-by-step SDD tutorial from proposal to working app |
| [spec/domain.md](spec/domain.md) | Domain engine contracts, types, invariants, test scenarios |
| [spec/ui.md](spec/ui.md) | UI component specs, layout, accessibility requirements |
| [spec/testing.md](spec/testing.md) | Testing strategy, platform coverage matrix, commands |
| [spec/pom.md](spec/pom.md) | Page Object Model structure, selector strategy, AAA examples |
| [AGENTS.md](AGENTS.md) | Agent persona, project rules, progress checklist |

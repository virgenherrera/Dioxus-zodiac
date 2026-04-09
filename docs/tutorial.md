# Building a Cross-Platform App with Claude Code and SDD

A step-by-step tutorial on using Claude Code with the Spec-Driven Development workflow
to build a Rust/Dioxus project from scratch -- from idea to 136 passing tests across
Web, Android, and iOS.

## Table of Contents

- [Introduction](#introduction)
- [The SDD Workflow](#the-sdd-workflow)
- [Prerequisites](#prerequisites)
- [Phase 1: Foundation -- Define the Agent and Workspace](#phase-1-foundation----define-the-agent-and-workspace)
  - [Step 1.1: AGENTS.md -- The Agent Persona](#step-11-agentsmd----the-agent-persona)
  - [Step 1.2: docs/architecture.md -- The Blueprint](#step-12-docsarchitecturemd----the-blueprint)
  - [Step 1.3: SDD Propose](#step-13-sdd-propose)
  - [Step 1.4: Spec and Design in Parallel](#step-14-spec-and-design-in-parallel)
  - [Step 1.5: Task Breakdown](#step-15-task-breakdown)
- [Phase 2: Domain Engine TDD -- 60 Tests, RED to GREEN](#phase-2-domain-engine-tdd----60-tests-red-to-green)
- [Phase 3: UI Shell -- Dioxus Components, Zero Business Logic](#phase-3-ui-shell----dioxus-components-zero-business-logic)
- [Phase 4: Build and Serve -- The dx CLI Scaffolding Lesson](#phase-4-build-and-serve----the-dx-cli-scaffolding-lesson)
  - [Dropping the Containerfile](#dropping-the-containerfile)
  - [The Manual Scaffolding Disaster](#the-manual-scaffolding-disaster)
  - [The Fix](#the-fix)
- [Phase 5: Playwright Web E2E -- POM + AAA, 38 Tests](#phase-5-playwright-web-e2e----pom--aaa-38-tests)
  - [Setup](#setup)
  - [Page Object Model](#page-object-model)
  - [The 38 Tests](#the-38-tests)
  - [Playwright Config](#playwright-config)
- [Phase 6: Android + iOS -- Playwright Emulation and Maestro Smoke](#phase-6-android--ios----playwright-emulation-and-maestro-smoke)
  - [Android: Playwright Device Emulation](#android-playwright-device-emulation)
  - [The Three-Tier Android Strategy](#the-three-tier-android-strategy)
  - [iOS: Maestro Smoke Tests](#ios-maestro-smoke-tests)
- [When the AI Gets It Wrong](#when-the-ai-gets-it-wrong)
  - [Failure 1: Manual Scaffolding Instead of dx CLI](#failure-1-manual-scaffolding-instead-of-dx-cli)
  - [Failure 2: Python HTTP Server Detour](#failure-2-python-http-server-detour)
  - [Failure 3: Telefono Descompuesto (Specs Drifting from Proposal)](#failure-3-telefono-descompuesto-specs-drifting-from-proposal)
- [Mobile Testing Over LAN](#mobile-testing-over-lan)
  - [Step 1: dx serve Binds to Localhost](#step-1-dx-serve-binds-to-localhost)
  - [Step 2: macOS Firewall Prompt](#step-2-macos-firewall-prompt)
  - [Step 3: Find Your Mac's LAN IP](#step-3-find-your-macs-lan-ip)
  - [Step 4: Release Mode for Mobile](#step-4-release-mode-for-mobile)
  - [Step 5: Hot-Reload Caveat](#step-5-hot-reload-caveat)
  - [The Result](#the-result)
- [Key Takeaways](#key-takeaways)
  - [SDD gives structure to AI-assisted development](#sdd-gives-structure-to-ai-assisted-development)
  - [Parallel phases save real time](#parallel-phases-save-real-time)
  - [Engram makes multi-session work possible](#engram-makes-multi-session-work-possible)
  - [The caffeinate trick](#the-caffeinate-trick)
  - [TDD works naturally with SDD](#tdd-works-naturally-with-sdd)
  - [ALWAYS use framework CLI scaffolding](#always-use-framework-cli-scaffolding)
  - [Use the project's own dev server](#use-the-projects-own-dev-server)
  - [Question the AI, always](#question-the-ai-always)
  - [Watch for telefono descompuesto](#watch-for-telefono-descompuesto)
  - [Specs before code is not optional](#specs-before-code-is-not-optional)
  - [Architecture docs are living documents](#architecture-docs-are-living-documents)
  - [POM reuse is the killer feature of Playwright for cross-platform](#pom-reuse-is-the-killer-feature-of-playwright-for-cross-platform)
  - [Release mode for mobile testing](#release-mode-for-mobile-testing)
- [Final Test Count](#final-test-count)

---

## Introduction

This tutorial documents the real process of building **Zodiac**, a cross-platform zodiac
sign calculator. The feature itself is trivially simple on purpose: user picks a birthdate,
the app validates it, calculates the western zodiac sign, and shows the result.

The real goal was never the zodiac calculator. It was proving that a **test-driven E2E
pipeline** can cover all 4 UI platforms (Web, Desktop, Android, iOS) from a single Rust
codebase using Dioxus.

More importantly, this project was built entirely through **Spec-Driven Development (SDD)**
orchestrated by Claude Code. Every line of code was preceded by specs, every spec was
preceded by a proposal, and every decision was documented before implementation began.

The final scorecard:

| Layer | Tests | Status |
|-------|-------|--------|
| Unit (cargo test) | 60 | All green |
| E2E Web (Playwright) | 38 | All green |
| E2E Android (Playwright) | 38 | All green |
| E2E iOS (Maestro) | 2 YAML flows | Written, pending simulator validation |
| **Total** | **136 + 2 flows** | |

This is not a polished marketing story. This is a post-mortem. The AI made mistakes. We
made mistakes. The scaffolding failed spectacularly. A Python HTTP server detour went
nowhere. Specs drifted from the original proposal like a game of telephone. And through all
of it, the SDD discipline is what kept the project recoverable.

[↑ Back to top](#table-of-contents)

---

## The SDD Workflow

SDD (Spec-Driven Development) is the structured planning layer that prevents AI coding
sessions from drifting into chaos. Here is the pipeline:

```text
proposal -> specs --> tasks -> apply -> verify -> archive
              ^
            design
```

Specs and design run in parallel -- they both depend only on the proposal, not on each
other. Everything else is sequential. The pipeline enforces the discipline of thinking
before coding.

Each phase produces a concrete artifact:

| Phase | What it produces | Persisted to |
|-------|-----------------|--------------|
| **Propose** | Change proposal: intent, scope, risks, success criteria | `sdd/remote-control/proposal` |
| **Spec** | Requirement docs with test scenarios | `sdd/remote-control/spec` |
| **Design** | ADRs, module structure, state management strategy | `sdd/remote-control/design` |
| **Tasks** | Ordered implementation checklist with dependencies | `sdd/remote-control/tasks` |
| **Apply** | Actual code, written in batches per phase | Working tree |
| **Verify** | Validation that implementation matches specs | `sdd/remote-control/verify-report` |
| **Archive** | Delta specs merged back, change closed | `sdd/remote-control/archive-report` |

Every artifact was persisted to engram (Claude Code's persistent memory plugin) under
structured topic keys. This means any future session -- or any sub-agent spawned during the
current session -- can recover the full context without the user re-explaining anything.

[↑ Back to top](#table-of-contents)

---

## Prerequisites

Before starting, make sure you have:

- **Claude Code** installed and configured
- **Engram** (persistent memory plugin for Claude Code) -- this lets context survive across
  sessions and compactions
- **Rust toolchain** via rustup (`brew install rustup && rustup-init`)
- **Git** initialized in your project directory
- A terminal you can leave running -- long SDD sessions benefit from `caffeinate -dims`
  to prevent your Mac from sleeping mid-generation

Optional but recommended:

- **AGENTS.md** conventions for your Claude Code agent (personality, rules, workflow)
- Familiarity with the SDD commands: `/sdd-propose`, `/sdd-spec`, `/sdd-design`,
  `/sdd-tasks`, `/sdd-apply`, `/sdd-verify`, `/sdd-archive`

[↑ Back to top](#table-of-contents)

---

## Phase 1: Foundation -- Define the Agent and Workspace

Before writing any code, define WHO is building your project and WHAT the rules are.

### Step 1.1: AGENTS.md -- The Agent Persona

The `AGENTS.md` file at the project root tells Claude Code how to behave in this specific
project. Ours defined:

- **Personality**: Senku Ishigami -- a scientist obsessed with reproducibility and clean
  architecture, speaking in Rioplatense Spanish
- **Context**: What the project IS and what it is NOT (POC, not production)
- **Stack decisions**: Dioxus (Rust) for cross-platform, with the reasoning behind it
- **Workflow rules**: Specs before code, domain before UI, TDD discipline, conventional
  commits with approval required
- **A progress checklist**: Tracking what has been done and what remains
- **Rust-vs-JS analogies**: A reference table for developers coming from the JS ecosystem

The key insight: a well-written `AGENTS.md` means you spend less time repeating context
in every prompt. The agent already knows the rules.

### Step 1.2: docs/architecture.md -- The Blueprint

The architecture document was created with Mermaid diagrams covering:

- **Stack decision flow**: How we arrived at Dioxus (tried it, hit a blocker with Homebrew
  Rust, pivoted to React Native, came back when we found the solution)
- **Platform coverage**: Which build tool targets which platform
- **Architecture layers**: UI (Dioxus) -> Domain (pure Rust) -> Testing
- **Domain model**: Class diagram with `BirthDate`, `ZodiacSign`, `ZodiacResult`, `DateError`
- **Testing strategy pyramid**: Unit tests at the base, Playwright E2E for web/desktop/android,
  Maestro for mobile
- **Repo structure**: The complete directory layout

This document became the single source of truth that every subsequent SDD phase referenced.

### Step 1.3: SDD Propose

With the foundation in place, the first SDD phase is creating a **change proposal**.

```text
/sdd-propose remote-control
```

The proposal defines:

- **Intent**: What we are building and WHY (cross-platform zodiac POC; the trivial feature
  is deliberate because the real goal is the E2E pipeline)
- **Scope**: What is IN (domain engine, Dioxus UI, Playwright E2E, Maestro E2E) and what
  is OUT (production error handling, i18n, analytics)
- **Approach**: The implementation order -- specs first, then domain, then UI, then builds,
  then E2E
- **Affected areas**: Which parts of the codebase will be created or modified
- **Risks**: What could go wrong (Dioxus mobile maturity, Podman on macOS friction)
- **Success criteria**: How we know we are done (60+ unit tests green, E2E on all 4
  platforms)
- **Rollback plan**: How to undo if things go sideways

The proposal was persisted to engram under the topic key `sdd/remote-control/proposal`.

### Step 1.4: Spec and Design in Parallel

Here is where SDD gets interesting. The spec and design phases have no dependency on
each other -- they both depend only on the proposal. So we launched them simultaneously
as background agents.

```text
/sdd-spec remote-control    (background agent 1)
/sdd-design remote-control   (background agent 2)
```

**What sdd-spec produced** -- four spec documents covering distinct domains:

- **spec/domain.md**: Types, invariants, and 7 test scenarios for the domain engine
- **spec/ui.md**: Component definitions, layout, interactions, accessibility requirements
- **spec/testing.md**: Coverage matrix mapping test types to platforms
- **spec/pom.md**: Page Object Model structure with selector strategy and AAA examples

**What sdd-design produced** -- a technical design document with:

- **8 Architecture Decision Records (ADRs)**: Each decision (like "pure domain crate with
  zero deps" or "signal-based UI state") documented with context, decision, and consequences
- **Module structure**: How crates and source files are organized
- **UI state management**: Dioxus signals for reactive state (no external state library)
- **E2E strategy**: Playwright POM+AAA for Web and Desktop, Maestro YAML flows for mobile

Both phases ran as background agents simultaneously. While one agent was writing specs,
the other was writing the technical design. This is a massive time savings compared to
running them sequentially. The SDD dependency graph explicitly allows this -- both `specs`
and `design` point back to `proposal` only. No arrow connects them to each other.

### Step 1.5: Task Breakdown

Once both spec and design were complete, we generated the implementation task list.

```text
/sdd-tasks remote-control
```

The tasks phase retrieved the proposal, specs, and design from engram, then produced
**31 tasks across 6 phases**:

| Phase | Name | Tasks | Description |
|-------|------|-------|-------------|
| 1 | Foundation | 6 | Workspace setup, crate scaffolding, spec files |
| 2 | Domain TDD | 7 | Error types, ZodiacSign, BirthDate, Result, tests |
| 3 | UI Shell | 5 | Dioxus config, entry point, components |
| 4 | Build Infra | 2 | Containerfile, build scripts |
| 5 | Playwright E2E | 6 | Setup, page objects, test specs |
| 6 | Maestro E2E | 5 | Setup, YAML flows for iOS and Android |

Each task had strict dependency ordering. Phase 2 could not start until Phase 1 was done.
Within a phase, some tasks depended on others (for example, you cannot write BirthDate
tests until the BirthDate type exists).

With the plan complete, implementation began:

```text
/sdd-apply remote-control
```

The first apply batch created the project skeleton:

- `Cargo.toml` -- workspace root with `crates/domain` as a member
- `crates/domain/Cargo.toml` -- pure crate, zero dependencies
- `crates/domain/src/lib.rs` -- module root placeholder
- Four spec files: `spec/domain.md`, `spec/ui.md`, `spec/testing.md`, `spec/pom.md`

Nothing compiles yet, and that is fine. The foundation is structural, not functional.

[↑ Back to top](#table-of-contents)

---

## Phase 2: Domain Engine TDD -- 60 Tests, RED to GREEN

This was the meatiest phase, and it followed strict TDD discipline:

1. **Write RED tests first** -- tests that call functions with `todo!()` stubs, guaranteed
   to fail
2. **Implement until GREEN** -- fill in the real logic
3. **Refactor** -- clean up without breaking tests

The domain crate ended up with five files:

- `error.rs` -- `DateError` enum with `InvalidDay`, `InvalidMonth`, `InvalidYear`,
  `ImpossibleDate` variants, each implementing `Display` with human-readable messages
- `zodiac_sign.rs` -- `ZodiacSign` enum (all 12 signs) with `name()`, `emoji()`,
  `date_range()` methods and `Display` implementation
- `birth_date.rs` -- `BirthDate` struct using the parse-do-not-validate pattern, with full
  leap year handling (divisible by 4, not by 100, unless by 400)
- `result.rs` -- `ZodiacResult` struct packaging the sign, message, and date together
- `lib.rs` -- module declarations, re-exports, and **60 unit tests**

The tests covered:

| Category | Count | What it tests |
|----------|-------|---------------|
| Valid dates | 5 | Standard date, leap years (2000, 2024), month boundaries |
| Invalid dates | 5 | Month 0, month 13, day 0, day 32, year 0 |
| Impossible dates | 5 | Feb 30, Feb 29 on non-leap, Apr 31, Jun 31, Sep 31, Nov 31 |
| All 12 signs (mid-range) | 13 | Representative date for each sign, Capricorn tested in both Dec and Jan |
| Boundary dates | 24 | The exact day where one sign ends and the next begins |
| ZodiacSign methods | 4 | `name()`, `emoji()`, `date_range()`, `Display` formatting |
| DateError display | 1 | Human-readable error messages |
| ZodiacResult | 1 | `from_birth_date()` packages sign, message, and date correctly |

The Capricorn year-wrap deserves special mention: Dec 22 to Jan 19 spans two calendar
years. The domain logic handles this by checking Capricorn first (if month is 12 and
day >= 22, OR if month is 1 and day <= 19).

```bash
cargo test -p domain  # 60/60 green, clippy clean
```

The golden rule throughout: **the domain crate has ZERO dependencies on the UI**. It is
pure Rust, testable in complete isolation. This is the foundation everything else builds on.

[↑ Back to top](#table-of-contents)

---

## Phase 3: UI Shell -- Dioxus Components, Zero Business Logic

With the domain engine solid and tested, the UI layer was built on top:

- `Dioxus.toml` -- Dioxus project configuration (generated by the `dx` CLI)
- `src/main.rs` -- Entry point with `AppState` enum for managing application state
- `src/components/mod.rs` -- Component module declarations
- `src/components/date_picker.rs` -- Date selection with day/month/year dropdowns
- `src/components/zodiac_result.rs` -- Result display with sign name, emoji, date range
- `src/components/error_display.rs` -- Validation error display

The golden rule was enforced throughout: **ZERO business logic in the UI**. Components
only call domain functions and render the result. All validation, calculation, and error
handling lives in the domain crate. The UI is a thin shell.

Every component included:

- Semantic HTML elements (`select`, `button`, `h2`)
- `aria-label` attributes for accessibility (tested for free by Playwright's semantic selectors)
- `id` attributes for E2E test targeting (`#date-picker`, `#zodiac-result`, `#error-display`)

One minor deviation from the original design: `PartialEq` had to be derived on
`ZodiacResult` because Dioxus Props requires it for virtual DOM diffing. This is the kind
of small pragmatic adjustment that happens in real projects -- the spec says one thing, the
framework requires another, and you adapt.

[↑ Back to top](#table-of-contents)

---

## Phase 4: Build and Serve -- The dx CLI Scaffolding Lesson

This step contains two important stories: the plan that got simplified, and the scaffolding
that went wrong.

### Dropping the Containerfile

The original design called for a **Podman container** to handle Web and Android builds --
the architecture doc even had a Mermaid diagram showing the container strategy.

Then a simple question was asked: "Why containerize if the tools are already local?"

Instead of blindly following the plan, we verified:

- rustup was already installed locally
- The only missing pieces were the `wasm32-unknown-unknown` target and the `dx` CLI

The decision: **skip the Containerfile entirely**. For a POC, container overhead adds
complexity without proportional value. Two commands replaced an entire build infrastructure
layer:

```bash
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli
```

This is a critical skill when working with AI: **question its suggestions**. The SDD
workflow produced a reasonable plan, but plans are not sacred. When reality provides a
simpler path, take it.

### The Manual Scaffolding Disaster

The AGENTS.md checklist had a clear item:

```text
- [ ] Proyecto scaffoldeado con `dx new` o `dx init`
```

Use the framework CLI. Four words. Impossible to misinterpret.

Instead, a sub-agent decided it was smarter than the CLI. It manually created `Cargo.toml`,
`Dioxus.toml`, `src/main.rs`, and all the configuration files by hand. Why use a
battle-tested scaffold when you can artisanally hand-craft your build configuration from
first principles?

The manually-crafted setup compiled fine for native targets. But the moment we tried to
build for WASM (the entire point of a web app), the dominoes started falling:

1. **getrandom wasm_js error**: The `getrandom` crate needs a `js` feature flag when
   targeting `wasm32-unknown-unknown`. The `dx new` template handles this automatically.
   Our hand-crafted setup did not.

2. **openssl-sys WASM compilation failure**: Some dependency pulled in `openssl-sys`, which
   cannot compile to WASM. The official template avoids these dependency chains. Our manual
   setup walked right into them.

3. **Hours of debugging**: We tried adding `getrandom/js` features. We tried patching
   `Cargo.toml`. We tried conditional compilation. Each fix revealed another problem
   underneath. It was turtles all the way down.

The irony: we spent more time debugging the manual scaffold than the actual domain engine
and UI components combined.

### The Fix

Delete everything. Start over. Use the CLI.

```bash
# Save the good parts
cp -r crates/domain /tmp/zodiac-domain-backup
cp -r spec /tmp/zodiac-spec-backup
cp -r docs /tmp/zodiac-docs-backup

# Nuke from orbit
rm -rf crates/ spec/ docs/ src/ target/ Cargo.toml Cargo.lock Dioxus.toml

# Use the CLI like the checklist said
dx new zodiac  # or dx init in an existing directory

# Restore the parts that actually worked
cp -r /tmp/zodiac-domain-backup crates/domain
```

The dx-scaffolded project compiled for WASM on the first try. No getrandom hacks. No
openssl workarounds. No dependency patching. It just worked.

The resulting `Cargo.toml` uses feature flags cleanly:

```toml
[features]
default = ["web"]
web = ["dioxus/web"]
desktop = ["dioxus/desktop"]
mobile = ["dioxus/mobile"]
```

**Lesson: ALWAYS use framework CLI scaffolding.** Framework CLIs encode hundreds of hours
of community experience with build configurations, target-specific quirks, feature flags,
and dependency resolution. When Angular says `ng new`, when React says `create-vite`, when
Dioxus says `dx new` -- they are saving you from exactly this kind of cascading failure.

[↑ Back to top](#table-of-contents)

---

## Phase 5: Playwright Web E2E -- POM + AAA, 38 Tests

With the app compiling and serving via `dx serve`, the E2E test layer was built.

### Setup

```bash
mkdir -p e2e/playwright && cd e2e/playwright
pnpm init
pnpm add -D @playwright/test
npx playwright install chromium
```

### Page Object Model

Following `spec/pom.md`, two page objects were created:

**`pages/base.page.ts`** -- shared navigation for all page objects:

```typescript
class BasePage {
  async goto(): Promise<void>;       // navigate to "/"
  async waitForRender(): Promise<void>; // wait for WASM hydration
}
```

The `waitForRender()` method is critical for Dioxus WASM apps. Unlike server-rendered
pages, the HTML is empty until the WASM module mounts. The method waits for `#date-picker`
to become visible before proceeding.

**`pages/zodiac.page.ts`** -- the zodiac calculator page object:

```typescript
class ZodiacPage extends BasePage {
  async selectDate(day: number, month: number, year: number): Promise<void>;
  async submit(): Promise<void>;
  async getResultSign(): Promise<string>;
  async getResultEmoji(): Promise<string>;
  async getResultDateRange(): Promise<string>;
  async getErrorMessage(): Promise<string>;
  async isResultVisible(): Promise<boolean>;
  async isErrorVisible(): Promise<boolean>;
}
```

Selectors follow the priority order from the spec: semantic first (`getByLabel("Day")`,
`getByRole("button", { name: "Find My Sign" })`), then `id`/`class` as fallback for
result containers. Semantic selectors test accessibility for free -- if the label is wrong,
both the test and the screen reader break.

### The 38 Tests

All tests follow the AAA (Arrange-Act-Assert) pattern:

```typescript
test("shows Leo for August 15", async () => {
  // Arrange -- page already loaded in beforeEach
  // Act
  await zodiac.selectDate(15, 8, 1995);
  await zodiac.submit();
  // Assert
  expect(await zodiac.isResultVisible()).toBe(true);
  expect(await zodiac.getResultSign()).toBe("Leo");
  expect(await zodiac.getResultEmoji()).toBeTruthy();
  expect(await zodiac.getResultDateRange()).toBe("Jul 23 - Aug 22");
});
```

The test suite covers:

| Category | Tests | What it validates |
|----------|-------|-------------------|
| Happy path | 1 | Full flow: date selection, submission, sign + emoji + date range |
| Error path | 1 | February 31 shows "does not exist" error |
| All 12 signs | 12 | Mid-range date for each sign, verify sign name |
| Boundary dates | 24 | All 12 sign transitions (last day + first day of each) |
| **Total** | **38** | |

### Playwright Config

```typescript
// playwright.config.ts
export default defineConfig({
  testDir: "./tests",
  use: {
    baseURL: "http://localhost:8080",
    screenshot: "only-on-failure",
    video: "retain-on-failure",
    trace: "on-first-retry",
  },
  projects: [
    {
      name: "web",
      use: { ...devices["Desktop Chrome"] },
    },
  ],
});
```

```bash
# Terminal 1: serve the app
dx serve

# Terminal 2: run E2E tests
pnpm --prefix e2e/playwright test:web  # 38/38 green
```

[↑ Back to top](#table-of-contents)

---

## Phase 6: Android + iOS -- Playwright Emulation and Maestro Smoke

### Android: Playwright Device Emulation

Here is the key insight that made Android testing trivial: **our app is a WASM web app
served through a browser.** We are NOT testing a native Android app. We are testing a web
app that happens to run in Chrome on a mobile device.

This means Playwright's device emulation -- which runs desktop Chromium with a mobile
viewport, touch support, and mobile user agent -- covers approximately 95% of what matters.
The rendering engine (Blink/V8) is the same. The WASM execution is the same. The only
things you miss are Android OS behaviors (back button, app lifecycle, permissions), which
are irrelevant for a web app.

Adding Android to the Playwright config was a single project entry:

```typescript
{
  name: "android",
  use: { ...devices["Pixel 7"] },
}
```

That is it. The SAME 38 tests. The SAME page objects. The SAME assertions. Zero code
changes. Playwright runs them against a Chromium instance configured with the Pixel 7
profile (412x915 viewport, mobile UA, touch enabled, device scale factor).

```bash
pnpm --prefix e2e/playwright test:android  # 38/38 green
```

### The Three-Tier Android Strategy

The full research is documented in `docs/playwright-android-viability.md`. In summary,
there are three approaches to Android E2E with Playwright:

**Tier 1 -- Device Emulation (our default, zero setup)**

Uses `devices["Pixel 7"]` in the Playwright config. Desktop Chromium with mobile profile.
Same V8/Blink engine as real Chrome on Android. Perfect for WASM web apps where the
rendering and JS/WASM execution are functionally identical.

Pros: zero infrastructure, same speed as desktop tests, works in CI with no special setup.
Cons: no real Android OS behavior, no mobile Chrome quirks (scroll momentum, address bar).

**Tier 2 -- Real Android via ADB (optional, for pre-release validation)**

Playwright exposes an experimental `_android` module (since v1.20) that connects to a real
Android device or AVD emulator via ADB. The critical detail: `device.launchBrowser()`
returns a standard `BrowserContext`, which means you get a normal `Page` object. The same
POM works without modification.

```typescript
import { _android as android } from "playwright";
const [device] = await android.devices();
const context = await device.launchBrowser({
  baseURL: "http://10.0.2.2:8080", // host machine from emulator
});
const page = await context.newPage();
// From here: standard Playwright. Same POM. Same assertions.
```

Requires: Android SDK, AVD emulator or physical device, Chrome 87+, ADB running.
Note: `_android` is experimental (underscore prefix). v1.54 had a breaking regression
fixed in v1.55. Touch gestures (swipe, pinch) are NOT supported. Only available in
JavaScript (not Python, .NET, or Java bindings).

**Tier 3 -- Cloud Device Farms (overkill for POC)**

LambdaTest, BrowserStack, etc. Real device matrix in CI. Paid service. Not needed here.

For the Zodiac POC, Tier 1 was sufficient. The POM reuse story is the fundamental win:
`ZodiacPage` does not care whether its `Page` object came from a desktop Chromium instance,
a Pixel 7 emulation, or a real device connected via ADB. It just works.

### iOS: Maestro Smoke Tests

Playwright has NO support for real iOS devices or iOS simulators. Playwright's WebKit mode
emulates desktop WebKit, NOT mobile Safari. For iOS, Maestro fills the gap -- but only for
smoke testing.

Why Maestro is limited to smoke tests:

- **No code reuse with Playwright**: YAML and TypeScript share zero logic. Every test
  written in Maestro is written from scratch.
- **No POM**: YAML has no classes, no inheritance, no composition.
- **No assertion library**: Only `assertVisible` and `assertNotVisible`. No `expect().toBe()`,
  no custom matchers, no soft assertions.
- **No variables, loops, or conditionals**: Testing all 12 signs would require 12 separate
  YAML files or hacky GraalJS scripting.
- **Debugging**: No IDE breakpoints, no trace viewer. Screenshot-on-failure is the primary
  tool.

Two YAML flows were created:

**`flows/happy-path.yaml`** -- valid date returns Leo:

```yaml
appId: com.zodiac.app
---
- launchApp
- tapOn:
    id: "month"
- inputText: "8"
- tapOn:
    id: "day"
- inputText: "15"
- tapOn:
    id: "year"
- inputText: "1995"
- tapOn: "Find My Sign"
- assertVisible: "Leo"
- assertVisible: "Jul 23 - Aug 22"
```

**`flows/invalid-date.yaml`** -- February 31 shows error:

```yaml
- tapOn: "Find My Sign"
- assertVisible: "does not exist"
```

```bash
# Requires iOS Simulator running
maestro test e2e/maestro/flows/happy-path.yaml
```

These flows are pending real device/simulator validation. The YAML is written and ready,
but Maestro needs a running iOS Simulator with the app installed to execute.

[↑ Back to top](#table-of-contents)

---

## When the AI Gets It Wrong

This project was a collaboration between a human and Claude Code. The AI got a lot right.
It also got several things spectacularly wrong. Documenting both is the point.

### Failure 1: Manual Scaffolding Instead of dx CLI

Already covered in Phase 4, but worth repeating: the AGENTS.md checklist explicitly said
`dx new`. A sub-agent ignored it and hand-crafted the build configuration. Hours of WASM
compilation failures followed. The fix was doing what the checklist said in the first place.

**Root cause**: The AI is confident even when it is wrong. It will hand-craft a `Cargo.toml`
with the conviction of someone who has done it a thousand times, and then be equally
confident while debugging the mess it created.

### Failure 2: Python HTTP Server Detour

At some point during the build phase, when `dx serve` was having issues, the AI suggested
serving the WASM output with Python's `http.server` or `npx serve`. This is the kind of
reasonable-sounding suggestion that wastes time.

`dx serve` is not just a static file server. It handles WASM-specific headers
(`Content-Type: application/wasm`), hot-reload WebSocket injection, and Dioxus-specific
asset management. A generic Python server does not know about any of this. Using the
project's own tooling is not optional -- it is the only correct approach.

**Lesson**: ALWAYS use the project's own dev server. Not Python. Not npx serve. Not "let
me just quickly host these files." The framework dev server exists for a reason.

### Failure 3: Telefono Descompuesto (Specs Drifting from Proposal)

This one is subtle and dangerous. SDD uses sub-agents: the orchestrator spawns background
agents for spec, design, and apply phases. Each sub-agent gets the relevant context (the
proposal, previous artifacts) and produces the next artifact.

The problem is that context degrades through each handoff -- like the telephone game
("telefono descompuesto" in Spanish). The proposal says one thing. The spec phase
interprets it slightly differently. The design phase interprets the proposal differently
again. By the time the apply phase starts coding, the intent has drifted.

In our case, this manifested as:

- The proposal said Playwright for Web + Desktop, Maestro for iOS + Android
- After the Android viability research, the strategy shifted to Playwright for Android too
- But some specs still referenced the old Maestro-for-Android approach
- Sub-agents reading those stale specs would produce code that contradicted the updated plan

**Lesson**: Always verify sub-agent output against the ORIGINAL proposal, not just the
immediate input. The orchestrator (you, the human) must catch drift. Specs are living
documents -- when a decision changes upstream, the downstream specs must be updated too.

[↑ Back to top](#table-of-contents)

---

## Mobile Testing Over LAN

One of the project goals was verifying the app on a real phone. Here is the journey from
"I want to see this on my iPhone" to actually seeing it.

### Step 1: dx serve Binds to Localhost

By default, `dx serve` binds to `127.0.0.1:8080`. This means only the local machine can
access it. A phone on the same Wi-Fi network cannot reach `localhost` on your Mac.

The fix:

```bash
dx serve --addr 0.0.0.0
```

This binds to all network interfaces, making the dev server accessible from any device on
the LAN.

### Step 2: macOS Firewall Prompt

The first time `dx serve` binds to `0.0.0.0`, macOS will pop up a firewall dialog asking
if you want to allow incoming connections. You MUST click "Allow." There is no CLI
workaround -- this is a system-level security prompt.

If you accidentally click "Deny," go to System Settings > Network > Firewall > Options
and add the `dx` binary to the allowed list.

### Step 3: Find Your Mac's LAN IP

```bash
ipconfig getifaddr en0  # Wi-Fi interface
# Example output: 192.168.1.42
```

On your phone, open Safari/Chrome and navigate to `http://192.168.1.42:8080`.

### Step 4: Release Mode for Mobile

This was a non-obvious discovery. Debug WASM builds are enormous and unoptimized. On a
phone, the debug build caused noticeable lag, heat, and battery drain. The fix:

```bash
dx serve --release --addr 0.0.0.0
```

The `--release` flag produces an optimized WASM binary. The first build takes longer, but
subsequent rebuilds cache well (~500ms). The app runs smoothly on the phone.

### Step 5: Hot-Reload Caveat

`dx serve` injects a hot-reload WebSocket into the page. On LAN clients (your phone), this
WebSocket connection targets `localhost`, which does not resolve to anything on the phone.
In release mode this is mitigated -- the WebSocket is less aggressive -- but you may still
see console errors about failed WebSocket connections. The app itself works fine; the
errors are cosmetic.

### The Result

After all of that: the Zodiac calculator running on an iPhone over LAN, served from a Mac
via `dx serve --release --addr 0.0.0.0`. Date picker works. Sign calculation works. The
same WASM binary that passes 38 Playwright tests runs correctly on a real mobile browser.

[↑ Back to top](#table-of-contents)

---

## Key Takeaways

### SDD gives structure to AI-assisted development

Without SDD, AI coding sessions tend to drift. You ask for a feature, the AI starts
writing code, and 30 minutes later you have a working thing you do not fully understand.
SDD forces the thinking to happen BEFORE the coding: proposal, specs, design, tasks,
then implementation. Every phase produces an artifact you can review, challenge, and
approve.

### Parallel phases save real time

The spec and design phases have no dependency on each other. Launching them as
simultaneous background agents cuts the wall-clock time significantly. Look for these
opportunities in the SDD dependency graph.

### Engram makes multi-session work possible

Every SDD artifact was persisted to engram with a structured topic key
(`sdd/remote-control/proposal`, `sdd/remote-control/spec`, etc.). This means:

- If your session gets compacted, context is recoverable
- If you start a new session tomorrow, the agent can pick up where it left off
- If a sub-agent needs the proposal to write specs, it fetches it from engram

Without persistent memory, long projects require re-explaining everything each session.

### The caffeinate trick

Long SDD sessions (especially the apply phase) can take a while. On macOS, prevent your
machine from sleeping:

```bash
caffeinate -dims
```

Run it in a separate terminal tab before starting. The `-dims` flags prevent display
sleep, idle sleep, and system sleep. Your Mac stays awake until you kill the command.

### TDD works naturally with SDD

The spec phase defines test scenarios BEFORE any code exists. When the apply phase begins,
the agent already knows what tests to write. This is TDD at the workflow level: the specs
ARE your red tests, defined before implementation.

### ALWAYS use framework CLI scaffolding

This cannot be overstated. `dx new`, `ng new`, `create-vite` -- these tools encode
hundreds of hours of community experience with build quirks, target-specific feature flags,
and dependency resolution. The AI will confidently hand-craft configurations that look
correct and fail in subtle, cascading ways. Use the CLI. Every time. No exceptions.

### Use the project's own dev server

Not Python's `http.server`. Not `npx serve`. Not anything that is not the framework's own
dev server. Framework dev servers handle WASM content types, hot reload, asset pipelines,
and platform-specific behaviors. Generic servers do not.

### Question the AI, always

The Containerfile decision is the perfect example. The AI proposed a reasonable
architecture, but the user questioned whether it was necessary for a POC. The answer was
no. AI is a tool -- you direct, it executes. Never follow a plan just because the AI
generated it. Challenge assumptions, verify claims, and simplify when the situation allows.

### Watch for telefono descompuesto

When using sub-agents, context degrades through handoffs. The orchestrator (the human)
must periodically verify that downstream artifacts still match the original intent. Update
specs when upstream decisions change. Do not let stale documents mislead future phases.

### Specs before code is not optional

Every spec file existed before the first line of implementation code was written.
`spec/domain.md` defined the types and invariants. `spec/ui.md` defined the components.
`spec/testing.md` defined the coverage matrix. `spec/pom.md` defined the E2E structure.
When it came time to implement, there was no ambiguity about WHAT to build.

### Architecture docs are living documents

The `docs/architecture.md` file was created early and updated when decisions changed
(like dropping the Containerfile, or switching Android E2E from Maestro to Playwright).
Mermaid diagrams made the architecture visual and reviewable. Treat architecture docs as
code: they evolve with the project.

### POM reuse is the killer feature of Playwright for cross-platform

One `ZodiacPage` class. Three platforms (Web, Android emulation, Android ADB device). The
POM does not care where the `Page` object came from. This is fundamentally impossible with
Maestro's YAML-only approach, and it is the main reason Playwright handles 3 out of 4
platforms while Maestro is relegated to iOS smoke tests only.

### Release mode for mobile testing

Debug WASM builds are too heavy for phones. Use `dx serve --release` when testing over LAN.
The first build is slow, but cache hits are fast (~500ms). Your phone will thank you.

[↑ Back to top](#table-of-contents)

---

## Final Test Count

```text
cargo test -p domain                          # 60 unit tests
pnpm --prefix e2e/playwright test:web         # 38 E2E tests (Chromium)
pnpm --prefix e2e/playwright test:android     # 38 E2E tests (Pixel 7 emulation)
maestro test e2e/maestro/flows/happy-path.yaml  # iOS smoke (pending simulator)
maestro test e2e/maestro/flows/invalid-date.yaml # iOS smoke (pending simulator)
```

**136 automated tests passing.** All from a single Rust codebase, with specs written before
code, tests written before implementation, and every decision documented before a single
line was committed.

The feature is a zodiac calculator. The achievement is the pipeline.

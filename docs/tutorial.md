# Building a Cross-Platform App with Claude Code and SDD

A step-by-step tutorial on using Claude Code with the Spec-Driven Development workflow
to build a Rust/Dioxus project from scratch.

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

Here is the SDD pipeline:

```text
proposal -> specs -> tasks -> apply -> verify -> archive
              ^
            design
```

Specs and design run in parallel. Everything else is sequential. The pipeline enforces
the discipline of thinking before coding.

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

## Step 1: Define the Agent

Before writing any code, define WHO is building your project. This means creating two
foundational documents.

### AGENTS.md -- The Agent Persona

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

### docs/architecture.md -- The Blueprint

The architecture document was created with Mermaid diagrams covering:

- **Stack decision flow**: How we arrived at Dioxus (tried it, hit a blocker with Homebrew
  Rust, pivoted to React Native, came back when we found the solution)
- **Platform coverage**: Which build tool targets which platform
- **Architecture layers**: UI (Dioxus) -> Domain (pure Rust) -> Testing
- **Domain model**: Class diagram with `BirthDate`, `ZodiacSign`, `ZodiacResult`, `DateError`
- **Testing strategy pyramid**: Unit tests at the base, Playwright E2E for web/desktop,
  Maestro for mobile
- **Repo structure**: The complete directory layout

This document became the single source of truth that every subsequent SDD phase referenced.

## Step 2: SDD Propose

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
This means any future session can recover it without the user re-explaining anything.

## Step 3: Spec and Design in Parallel

Here is where SDD gets interesting. The spec and design phases have no dependency on
each other -- they both depend only on the proposal. So we launched them simultaneously
as background agents.

```text
/sdd-spec remote-control    (background agent 1)
/sdd-design remote-control   (background agent 2)
```

### What sdd-spec produced

Four spec documents covering distinct domains:

- **spec/domain.md**: Types, invariants, and 7 test scenarios for the domain engine
- **spec/ui.md**: Component definitions, layout, interactions, accessibility requirements
- **spec/testing.md**: Coverage matrix mapping test types to platforms
- **spec/pom.md**: Page Object Model structure with selector strategy and AAA examples

### What sdd-design produced

A technical design document with:

- **8 Architecture Decision Records (ADRs)**: Each decision (like "pure domain crate with
  zero deps" or "signal-based UI state") documented with context, decision, and
  consequences
- **Module structure**: How crates and source files are organized
- **UI state management**: Dioxus signals for reactive state (no external state library)
- **E2E strategy**: Playwright POM+AAA for Web and Desktop, Maestro YAML flows for mobile

### Why parallel matters

Both phases ran as background agents simultaneously. While one agent was writing specs,
the other was writing the technical design. This is a massive time savings compared to
running them sequentially. The SDD dependency graph explicitly allows this:

```text
proposal -> specs --> tasks -> apply -> verify -> archive
              ^
            design
```

Both `specs` and `design` point back to `proposal` only. No arrow connects them to each
other. That is why they can run in parallel.

## Step 4: Task Breakdown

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

## Step 5: Apply Phase by Phase

With tasks in hand, implementation began.

```text
/sdd-apply remote-control
```

### Phase 1: Foundation

The first apply batch created the project skeleton:

- `Cargo.toml` -- workspace root with `crates/domain` as a member
- `crates/domain/Cargo.toml` -- pure crate, zero dependencies
- `crates/domain/src/lib.rs` -- module root placeholder
- Four spec files: `spec/domain.md`, `spec/ui.md`, `spec/testing.md`, `spec/pom.md`

Nothing compiles yet, and that is fine. The foundation is structural, not functional.

### Phase 2: Domain Engine (TDD)

This was the meatiest phase, and it followed strict TDD discipline:

1. **Write RED tests first** -- tests that call functions with `todo!()` stubs, guaranteed
   to fail
2. **Implement until GREEN** -- fill in the real logic
3. **Refactor** -- clean up without breaking tests

The domain crate ended up with:

- `error.rs` -- `DateError` enum with `InvalidDay`, `InvalidMonth`, `InvalidYear`,
  `ImpossibleDate` variants
- `zodiac_sign.rs` -- `ZodiacSign` enum (all 12 signs) with `name()`, `emoji()`, and
  `date_range()` methods
- `birth_date.rs` -- `BirthDate` struct using the parse-do-not-validate pattern, with full
  leap year handling
- `result.rs` -- `ZodiacResult` struct packaging the sign, message, and date together
- `lib.rs` -- module declarations, re-exports, and **60 unit tests**

The tests covered:

- All 12 signs at mid-range dates
- 24 boundary dates (the day where one sign ends and the next begins)
- Invalid dates (month 0, day 32, year 0)
- Impossible dates (February 31, April 31)
- Leap year edge cases (Feb 29 on leap years, rejected on non-leap years)
- Capricorn year-wrap (Dec 22 to Jan 19 spans two calendar years)

```bash
cargo test -p domain  # 60/60 green, clippy clean
```

### Phase 3: UI Shell (Dioxus)

With the domain engine solid and tested, the UI layer was built on top:

- `Dioxus.toml` -- Dioxus project configuration
- `src/main.rs` -- Entry point with `AppState` enum for managing application state
- `src/components/mod.rs` -- Component module declarations
- `src/components/date_picker.rs` -- Date selection component
- `src/components/zodiac_result.rs` -- Result display component
- `src/components/error_display.rs` -- Validation error display

The golden rule was enforced throughout: **ZERO business logic in the UI**. Components
only call domain functions and render the result. All validation, calculation, and error
handling lives in the domain crate.

Every component included:

- Semantic HTML elements
- `aria-label` attributes for accessibility
- `data-testid` attributes for E2E test selectors

One minor deviation from the original design: `PartialEq` had to be derived on
`ZodiacResult` because Dioxus Props requires it for diffing. This is the kind of small
pragmatic adjustment that happens in real projects.

## Step 6: Adapt the Plan

This step is arguably the most important lesson in the tutorial. The original design called
for a **Podman container** to handle Web and Android builds -- the architecture doc even
had a Mermaid diagram showing the container strategy.

Then the user asked a simple question: "Why containerize if the tools are already local?"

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
simpler path, take it. The agent updated the `AGENTS.md` checklist and `architecture.md`
to reflect the new decision.

## Step 7: When the AI Gets It Wrong

Here is where the story gets humbling. After all the beautiful SDD discipline -- proposals
before specs, specs before code, design before implementation -- we managed to spectacularly
ignore the single most important instruction in our own checklist.

### What happened

The AGENTS.md checklist had a clear item:

```text
- [ ] Proyecto scaffoldeado con `dx new` o `dx init`
```

Use the framework CLI. Four words. Impossible to misinterpret.

Instead, a sub-agent decided it was smarter than the CLI. It manually created `Cargo.toml`,
`Dioxus.toml`, `src/main.rs`, and all the configuration files by hand. Why use a
battle-tested scaffold when you can artisanally hand-craft your build configuration from
first principles?

### The cascading failures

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

The irony is painful: we spent more time debugging the manual scaffold than the actual
domain engine and UI components combined.

### The fix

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

### The lesson

**ALWAYS use framework CLI scaffolding.** This is not a suggestion. It is a rule.

Framework CLIs encode hundreds of hours of community experience with build configurations,
target-specific quirks, feature flags, and dependency resolution. When Angular says
`ng new`, when React says `create-react-app` (or Vite), when Dioxus says `dx new` -- they
are not being lazy. They are saving you from exactly this kind of cascading failure.

The checklist said `dx new`. The AI ignored it. The AI was wrong. And the fix was doing
what the checklist said in the first place.

This is also a lesson about AI-assisted development: the AI is confident even when it is
wrong. It will hand-craft a `Cargo.toml` with the conviction of someone who has done it
a thousand times, and then be equally confident while debugging the mess it created. Your
job as the human is to enforce the process. When the checklist says "use the CLI," the
answer is "use the CLI," not "let me see if I can do it manually because I understand Rust."

You do not understand Rust better than the Dioxus team understands their own build system.
Nobody does.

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

### Question the AI, always

The Containerfile decision is the perfect example. The AI proposed a reasonable
architecture, but the user questioned whether it was necessary for a POC. The answer was
no. AI is a tool -- you direct, it executes. Never follow a plan just because the AI
generated it. Challenge assumptions, verify claims, and simplify when the situation allows
it.

### Specs before code is not optional

Every spec file existed before the first line of implementation code was written.
`spec/domain.md` defined the types and invariants. `spec/ui.md` defined the components.
`spec/testing.md` defined the coverage matrix. `spec/pom.md` defined the E2E structure.
When it came time to implement, there was no ambiguity about WHAT to build.

### Architecture docs are living documents

The `docs/architecture.md` file was created early and updated when decisions changed
(like dropping the Containerfile). Mermaid diagrams made the architecture visual and
reviewable. Treat architecture docs as code: they evolve with the project.

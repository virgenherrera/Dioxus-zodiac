# Getting Started with Zodiac

A beginner-friendly guide for frontend developers who know JavaScript/TypeScript
but have never touched Rust, Dioxus, or this project.

## Table of Contents

- [What Is This?](#what-is-this)
- [If You Know JS, You Already Know This](#if-you-know-js-you-already-know-this)
- [Install Everything](#install-everything)
- [Run the App](#run-the-app)
- [Run the Tests](#run-the-tests)
- [How the Code Is Organized](#how-the-code-is-organized)
- [The Key Idea](#the-key-idea)
- [Want to Learn More?](#want-to-learn-more)

## What Is This?

Zodiac is a zodiac sign calculator. You pick your birthday, it tells you your
sign. That is the entire feature -- and it is simple on purpose. The real point
of this project is showing how to build a **test-driven app that runs on web,
desktop, and mobile from ONE codebase** using Rust and Dioxus. Think of it as a
proof of concept: one language, four platforms, 136+ automated tests, and zero
business logic in the UI layer.

[Back to top](#table-of-contents)

## If You Know JS, You Already Know This

Rust has different names for things you already understand. Here is a cheat
sheet:

| Rust | JS/TS Equivalent | What it means |
|------|-------------------|---------------|
| `rustup` | `nvm` | Manages which version of Rust is installed on your machine |
| `cargo` | `npm` / `pnpm` | Package manager AND build tool, all in one |
| crate | package | A reusable library or app, like an npm package |
| `Cargo.toml` | `package.json` | Declares your project name, version, and dependencies |
| `cargo test` | `pnpm test` | Runs all unit tests in the project |
| `cargo add` | `pnpm add` | Adds a dependency to your project |
| `mod` | `import` | Brings a module into scope so you can use it |
| `pub` | `export` | Makes something visible outside its module |
| `Result<T, E>` | a function that throws / `Either` | A value that is either success (`T`) or error (`E`) |
| `Option<T>` | `T \| undefined` | A value that might or might not exist |
| `enum` | discriminated union | A type that can be one of several named variants |
| `struct` | `interface` / `type` | A shape with named fields, like a TypeScript interface |
| `impl` | class methods | Where you attach methods to a struct |
| `trait` | interface (behavior) | A contract that types can implement, like a TS interface |

You do not need to memorize this. Come back to this table when you see something
unfamiliar in the code.

[Back to top](#table-of-contents)

## Install Everything

These commands assume macOS. Each one has a comment explaining what it does.

```bash
# Install Rust via rustup (like installing Node via nvm)
brew install rustup && rustup-init

# Add the web target so Rust can compile to WebAssembly
rustup target add wasm32-unknown-unknown

# Install the Dioxus CLI (like create-react-app but for Dioxus)
cargo install dioxus-cli

# Install just (task runner -- like make but modern)
brew install just

# Install Node.js if you don't have it (needed for Playwright)
brew install node

# Install pnpm if you don't have it (like npm but faster)
brew install pnpm

# Install Playwright test dependencies
pnpm --prefix e2e/playwright install

# Download the Chromium browser for E2E tests
pnpm --prefix e2e/playwright exec playwright install chromium
```

After this, you have everything you need.

[Back to top](#table-of-contents)

## Run the App

```bash
dx serve --release --platform web --port 8080
```

Open <http://localhost:8080> in your browser.

Here is what just happened: the Rust source code was compiled to **WebAssembly**
(WASM), and the Dioxus dev server is serving it in your browser. It is like a
React app, but instead of JavaScript running in the browser, it is Rust compiled
to WASM. Same browser, different engine under the hood.

Pick a date, hit the button, and see your zodiac sign.

[Back to top](#table-of-contents)

## Run the Tests

There are `just` recipes for every test level. Run `just --list` to see them all.

```bash
# All tests at once (unit + web E2E + android E2E)
just test
```

Or run each level individually:

```bash
# Unit tests -- 60 tests, pure Rust logic, no browser needed
just test-unit
```

This runs the domain engine tests. Date validation, zodiac calculation, boundary
dates, leap years. All pure logic, no UI involved. Think of it like testing a
utility library.

```bash
# Web E2E -- 38 tests, opens a real browser, clicks real buttons
just test-e2e-web
```

This launches Chromium, loads the app, fills in dates, clicks submit, and checks
the results. Same Playwright you may have used in JS projects. The tests are
written in TypeScript.

```bash
# Android E2E -- 38 tests, same suite but with mobile viewport
just test-e2e-android
```

Same 38 tests, but Playwright emulates a Pixel 7 phone: mobile viewport, touch
events, mobile user agent. No actual Android device needed.

There is also a full CI pipeline that runs everything in order:

```bash
# clean → static-checks (lint + fmt) → build → test
just ci
```

[Back to top](#table-of-contents)

## How the Code Is Organized

Here is the project tree with JS/TS equivalents in comments:

```text
zodiac/
  Cargo.toml                   <- like package.json
  Dioxus.toml                  <- Dioxus project config (like next.config.js)
  justfile                     <- CI/build/test recipes (like a Makefile but simpler)
  .vscode/                     <- editor config (debug, tasks, extensions)
  crates/
    domain/                    <- like a shared library package
      src/
        lib.rs                 <- module root, re-exports everything
        birth_date.rs          <- date validation logic
        zodiac_sign.rs         <- the 12 zodiac signs (enum + methods)
        result.rs              <- the result type (sign + message + date)
        error.rs               <- error types (InvalidDay, InvalidMonth, etc.)
  src/
    main.rs                    <- like index.tsx (app entry point)
    components/
      mod.rs                   <- like components/index.ts (barrel file)
      date_picker.rs           <- the form (like a React form component)
      zodiac_result.rs         <- shows the result (like a presentational component)
      error_display.rs         <- shows errors (like an error boundary)
  e2e/
    playwright/                <- same Playwright you know from JS projects
      playwright.config.ts     <- test runner config
      tests/
        zodiac.spec.ts         <- 38 E2E tests, normal TypeScript
      pages/
        base.page.ts           <- base page class
        zodiac.page.ts         <- Page Object Model for the zodiac page
  spec/                        <- written contracts BEFORE any code was implemented
    domain.md                  <- what the domain engine must do
    ui.md                      <- what the UI must look like
    testing.md                 <- what must be tested and how
    pom.md                     <- Page Object Model structure
```

[Back to top](#table-of-contents)

## The Key Idea

All the smart stuff -- date validation, zodiac calculation, error handling --
lives in `crates/domain/`. The UI components in `src/components/` ONLY call the
domain and display results. Zero business logic in the UI layer. This means you
can test all the logic with `cargo test` (fast, no browser needed), and the UI
is just a thin shell that renders what the domain tells it to. If you have used
the container-presentational pattern in React, this is the same idea taken to
its logical extreme: the domain is the container, the UI is the presenter.

[Back to top](#table-of-contents)

## Want to Learn More?

- [docs/architecture.md](architecture.md) -- Full architecture with diagrams,
  domain model, and build strategy
- [docs/tutorial.md](tutorial.md) -- The complete build story, including
  mistakes, detours, and lessons learned
- [spec/](../spec/) -- The written specifications that came BEFORE any code

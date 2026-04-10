# Zodiac — Local CI & Build Scripts
# Run `just --list` to see all available recipes.

set shell := ["bash", "-euo", "pipefail", "-c"]

# --- Variables ---

port := "8080"
desktop_app := "target/dx/zodiac/release/macos/Zodiac.app"
smoke_dir := "smoke-results"

# ANSI color codes
green := '\033[0;32m'
yellow := '\033[0;33m'
red := '\033[0;31m'
cyan := '\033[0;36m'
reset := '\033[0m'

# --- Build ---

# Build web (WASM) release bundle
build-web:
    @echo -e "{{cyan}}[build-web]{{reset}} Building web release..."
    @start=$(date +%s); \
    dx build --release --platform web; \
    end=$(date +%s); \
    echo -e "{{green}}[build-web]{{reset}} Done in $((end - start))s"

# Build macOS desktop release app
build-desktop:
    @echo -e "{{cyan}}[build-desktop]{{reset}} Building desktop release..."
    @start=$(date +%s); \
    dx build --release --platform desktop; \
    end=$(date +%s); \
    echo -e "{{green}}[build-desktop]{{reset}} Done in $((end - start))s"

# Build all platforms (web + desktop)
build-all: build-web build-desktop
    @echo -e "{{green}}[build-all]{{reset}} All builds complete."

# --- Test ---

# Run domain unit tests
test-unit:
    @echo -e "{{cyan}}[test-unit]{{reset}} Running domain unit tests..."
    @start=$(date +%s); \
    cargo test -p domain; \
    end=$(date +%s); \
    echo -e "{{green}}[test-unit]{{reset}} Done in $((end - start))s"

# Run E2E web tests (Playwright auto-starts dx serve)
test-e2e-web:
    @echo -e "{{cyan}}[test-e2e-web]{{reset}} Running Playwright web E2E tests..."
    @start=$(date +%s); \
    pnpm --prefix e2e/playwright test:web; \
    end=$(date +%s); \
    echo -e "{{green}}[test-e2e-web]{{reset}} Done in $((end - start))s"

# Run E2E android tests (Playwright auto-starts dx serve)
test-e2e-android:
    @echo -e "{{cyan}}[test-e2e-android]{{reset}} Running Playwright android E2E tests..."
    @start=$(date +%s); \
    pnpm --prefix e2e/playwright test:android; \
    end=$(date +%s); \
    echo -e "{{green}}[test-e2e-android]{{reset}} Done in $((end - start))s"

# Run all E2E tests (web + android)
test-e2e: test-e2e-web test-e2e-android
    @echo -e "{{green}}[test-e2e]{{reset}} All E2E tests complete."

# Run all tests (unit + E2E)
test-all: test-unit test-e2e
    @echo -e "{{green}}[test-all]{{reset}} All tests complete."

# --- Smoke ---

# Smoke test: build desktop, launch, screenshot, kill
smoke-desktop: build-desktop
    @echo -e "{{cyan}}[smoke-desktop]{{reset}} Launching desktop app for smoke test..."
    @mkdir -p {{smoke_dir}}
    @open {{desktop_app}}
    @sleep 3
    @if pgrep -x zodiac > /dev/null; then \
        echo -e "{{green}}[smoke-desktop]{{reset}} App launched successfully."; \
        screencapture -x {{smoke_dir}}/desktop-$(date +%Y%m%d-%H%M%S).png 2>/dev/null && \
            echo -e "{{green}}[smoke-desktop]{{reset}} Screenshot saved to {{smoke_dir}}/" || \
            echo -e "{{yellow}}[smoke-desktop]{{reset}} Screenshot skipped (grant Screen Recording permission in System Settings)."; \
        pkill -x zodiac || true; \
    else \
        echo -e "{{red}}[smoke-desktop]{{reset}} App failed to launch!"; exit 1; \
    fi

# --- Dev ---

# Start dev server (web, port 8080)
dev:
    @echo -e "{{cyan}}[dev]{{reset}} Starting dx serve on port {{port}}..."
    dx serve --platform web --port {{port}}

# --- Meta ---

# Run full local CI pipeline: build-all -> test-all
ci-local: build-all test-all
    @echo -e "{{green}}[ci-local]{{reset}} All checks passed."

# Clean all build artifacts
clean:
    @echo -e "{{cyan}}[clean]{{reset}} Removing build artifacts..."
    cargo clean
    @rm -rf target/dx/
    @echo -e "{{green}}[clean]{{reset}} Clean complete."

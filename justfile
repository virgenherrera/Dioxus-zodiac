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

# --- Development ---

# Start dev server (web, port 8080)
dev:
    @echo -e "{{cyan}}[dev]{{reset}} Starting dx serve on port {{port}}..."
    dx serve --platform web --port {{port}}

# --- Static Checks ---

# Run clippy lints with deny warnings
lint:
    @echo -e "{{cyan}}[lint]{{reset}} Running clippy..."
    @start=$(date +%s); \
    cargo clippy --workspace --all-targets -- -D warnings; \
    end=$(date +%s); \
    echo -e "{{green}}[lint]{{reset}} Done in $((end - start))s"

# Check formatting without modifying files
fmt-check:
    @echo -e "{{cyan}}[fmt-check]{{reset}} Checking formatting..."
    @start=$(date +%s); \
    cargo fmt --all -- --check; \
    end=$(date +%s); \
    echo -e "{{green}}[fmt-check]{{reset}} Done in $((end - start))s"

# Run all static checks (lint + format check)
static-checks: lint fmt-check
    @echo -e "{{green}}[static-checks]{{reset}} All static checks passed."

# --- Tests ---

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
test: test-unit test-e2e
    @echo -e "{{green}}[test]{{reset}} All tests complete."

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
build: build-web build-desktop
    @echo -e "{{green}}[build]{{reset}} All builds complete."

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

# --- Release Builds ---


# Build web release artifact → release/web/
release-web:
    @echo -e "{{cyan}}[release-web]{{reset}} Building web release..."
    @start=$(date +%s); \
    dx bundle --release --platform web --out-dir dist/ && \
    mkdir -p release/web/ && \
    cp -r dist/* release/web/ && \
    rm -rf dist/ && \
    end=$(date +%s) && \
    echo -e "{{green}}[release-web]{{reset}} Done in $((end - start))s → release/web/"

# Build desktop release artifact → release/desktop/
release-desktop:
    @echo -e "{{cyan}}[release-desktop]{{reset}} Building desktop release..."
    @start=$(date +%s); \
    dx bundle --release --platform desktop --out-dir dist/ && \
    mkdir -p release/desktop/ && \
    cp -r dist/* release/desktop/ && \
    rm -rf dist/ && \
    end=$(date +%s) && \
    echo -e "{{green}}[release-desktop]{{reset}} Done in $((end - start))s → release/desktop/"

# Build Android release artifact → release/android/
release-android:
    @echo -e "{{cyan}}[release-android]{{reset}} Building Android release..."
    @start=$(date +%s); \
    dx bundle --release --platform android --package-types apk --out-dir dist/ && \
    mkdir -p release/android/ && \
    cp -r dist/* release/android/ && \
    rm -rf dist/ && \
    end=$(date +%s) && \
    echo -e "{{green}}[release-android]{{reset}} Done in $((end - start))s → release/android/"

# Build iOS release artifact → release/ios/
release-ios:
    @echo -e "{{cyan}}[release-ios]{{reset}} Building iOS release..."
    @start=$(date +%s); \
    dx bundle --release --platform ios --package-types ios --out-dir dist/ && \
    mkdir -p release/ios/ && \
    cp -r dist/* release/ios/ && \
    rm -rf dist/ && \
    end=$(date +%s) && \
    echo -e "{{green}}[release-ios]{{reset}} Done in $((end - start))s → release/ios/"

# Build all platform release artifacts
release:
    @echo ""
    @echo -e "📦 {{cyan}}Starting release pipeline...{{reset}}"
    @echo ""
    @echo -e "🌐 {{cyan}}[1/4] Web...{{reset}}"
    just release-web
    @echo ""
    @echo -e "🖥️  {{cyan}}[2/4] Desktop...{{reset}}"
    just release-desktop
    @echo ""
    @echo -e "🤖 {{cyan}}[3/4] Android...{{reset}}"
    just release-android
    @echo ""
    @echo -e "🍎 {{cyan}}[4/4] iOS...{{reset}}"
    just release-ios
    @echo ""
    @echo -e "✅ {{green}}Release pipeline complete — all artifacts ready.{{reset}}"

# --- CI Pipeline ---

# Run local CI pipeline: clean → static-checks → build → test
ci:
    @echo ""
    @echo -e "🚀 {{cyan}}Starting CI pipeline...{{reset}}"
    @echo ""
    @echo -e "🧹 {{cyan}}[1/4] Cleaning artifacts...{{reset}}"
    just clean
    @echo ""
    @echo -e "🔍 {{cyan}}[2/4] Running static checks...{{reset}}"
    just static-checks
    @echo ""
    @echo -e "🔨 {{cyan}}[3/4] Building...{{reset}}"
    just build
    @echo ""
    @echo -e "🧪 {{cyan}}[4/4] Running tests...{{reset}}"
    just test
    @echo ""
    @echo -e "✅ {{green}}CI pipeline complete — all checks passed.{{reset}}"

# --- Cleanup ---

# Clean build output (dist + release + dx cache)
clean:
    @echo -e "{{cyan}}[clean]{{reset}} Removing build artifacts..."
    @rm -rf dist/ release/ target/dx/
    @echo -e "{{green}}[clean]{{reset}} Clean complete."

# Nuclear clean (everything including cargo cache)
nuke:
    @echo -e "{{red}}[nuke]{{reset}} Removing ALL artifacts including cargo cache..."
    @rm -rf dist/ release/ target/dx/
    cargo clean
    @echo -e "{{green}}[nuke]{{reset}} Nuclear clean complete."

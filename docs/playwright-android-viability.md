# Playwright Android Viability Research

## Executive Summary

**Verdict: YES -- viable and recommended for our use case.**

Our app is a WASM web app served via `dx serve` and accessed through a browser. This is the
ideal scenario for Playwright on Android because we are NOT testing a native Android app -- we
are testing a web app running in Chrome on an Android device/emulator.

There are **three approaches**, ranked by reliability:

1. **Device emulation (recommended primary)**: Use `devices['Pixel 7']` in Playwright config.
   Same Chromium engine, simulated mobile viewport/touch/UA. Covers ~95% of test scenarios.
   Zero additional infrastructure. Same POM, same assertions, same test runner.

2. **Real Android via ADB (recommended secondary)**: Use `playwright._android` experimental API
   to connect to an AVD emulator or physical device, launch Chrome, and get a standard
   `BrowserContext` + `Page`. Same POM works. Catches real-device rendering issues.

3. **Cloud device farms (optional)**: LambdaTest, BrowserStack, etc. for CI pipelines that need
   real Android hardware without local emulators.

**Recommended strategy**: Use device emulation as the default Android project in Playwright
(runs everywhere, fast, no dependencies). Add ADB-connected emulator tests as a separate project
for pre-release verification when real-device fidelity matters.

## Approaches Investigated

### Approach 1 -- Device Emulation (Desktop Chromium with Mobile Profile)

Playwright ships with a registry of pre-configured device descriptors (`Pixel 5`, `Pixel 7`,
`Galaxy S9+`, etc.) that set viewport, user agent, touch support, and device scale factor.

```typescript
// playwright.config.ts
{
  name: "android",
  use: { ...devices["Pixel 7"] },
}
```

**What it does:**

- Runs desktop Chromium with mobile viewport (412x915), mobile UA, touch enabled
- NOT a real Android OS -- it is Chromium pretending to be a mobile browser
- Same rendering engine as Chrome on Android (Blink/V8)

**Pros:**

- Zero infrastructure -- no Android SDK, no ADB, no emulator
- Fast -- same speed as desktop Chromium tests
- Works in CI with no special setup
- Same `Page` object -- POM reuse is trivial
- WASM execution is identical (same V8 engine)

**Cons:**

- No real Android OS behavior (permissions, back button, app lifecycle)
- No real mobile Chrome quirks (scroll momentum, address bar resize)
- Not testing actual WASM performance on ARM

**Verdict:** Perfect for our case. A WASM web app in a browser does not care about Android OS
features. The rendering and JS/WASM execution are the same engine.

### Approach 2 -- Playwright Android API via ADB

Playwright exposes an experimental `_android` module (since v1.20) that connects to real Android
devices or AVD emulators via ADB.

```typescript
import { _android as android } from "playwright";

const [device] = await android.devices();
console.log(`Connected: ${device.model()} (${device.serial()})`);

// Launch Chrome and get a standard BrowserContext
const context = await device.launchBrowser({
  baseURL: "http://10.0.2.2:8080", // host machine from emulator
});
const page = await context.newPage();

// From here, it is STANDARD Playwright -- same Page, same selectors
await page.goto("/");
await page.getByRole("button", { name: "Calculate" }).click();

await context.close();
await device.close();
```

**Key insight**: `device.launchBrowser()` returns a `BrowserContext`. From that point on, you
have a normal `Page` object. **The same POM works without modification.**

**`launchBrowser()` options include:**

- `baseURL` -- for relative navigation
- `viewport`, `screen`, `deviceScaleFactor`
- `locale`, `timezoneId`, `geolocation`
- `colorScheme`, `reducedMotion`
- `ignoreHTTPSErrors`
- `recordVideo`, `recordHar`

**Requirements:**

- Android SDK Platform Tools (for `adb`)
- AVD emulator or physical device with USB debugging
- Chrome 87+ on the device
- `chrome://flags` -> "Enable command line on non-rooted devices" -> Enabled
- ADB daemon running (`adb devices` must list the device)

**Pros:**

- Real Android Chrome -- actual mobile rendering
- Standard `Page` object after `launchBrowser()` -- full POM reuse
- Can test on real ARM hardware for performance validation
- Catches mobile-specific CSS/layout issues

**Cons:**

- Experimental API -- `_android` prefix indicates instability
- Known regression in v1.54 (fixed in v1.55): `launchBrowser()` threw
  "Launching more browsers is not allowed"
- Requires Android SDK + running emulator (CI complexity)
- Device must stay awake for screenshots
- Touch gestures (swipe, pinch) NOT supported
- "Not all tests have been run against the device" per official docs
- Only available in JavaScript (not Python, .NET, or Java bindings)

**Verdict:** Viable for secondary validation. The fact that `launchBrowser()` returns a standard
`BrowserContext` is the key enabler -- it means our POM works as-is.

### Approach 3 -- Cloud Device Farms

Services like LambdaTest and BrowserStack now offer Playwright Android support on real devices.

**Pros:**

- No local Android SDK needed
- Real device matrix (multiple Android versions, screen sizes)
- CI-friendly

**Cons:**

- Paid service
- Network latency affects test speed
- Third-party dependency
- Overkill for a POC

**Verdict:** Not needed for this project. Useful for production-scale apps.

## Recommended Approach

For the Zodiac POC, the recommended strategy has two tiers:

### Tier 1 -- Device Emulation (default, always runs)

Add a `Pixel 7` project to the Playwright config. This runs in every CI pipeline, every
developer machine, with zero extra setup. Since our app is a WASM web app rendered in a
browser, the rendering behavior between "Chromium with Pixel 7 profile" and "Chrome on a real
Pixel 7" is functionally identical for our test scenarios.

### Tier 2 -- ADB Emulator (optional, pre-release)

A separate Playwright project that connects to a running AVD emulator via ADB. This validates
that the app works in actual mobile Chrome with real touch events and mobile viewport behavior.
Run manually or in a dedicated CI job.

## Setup Requirements

### Tier 1 (Device Emulation) -- No extra setup

Already included in `@playwright/test`. Just add the project to the config.

### Tier 2 (ADB Emulator) -- Android SDK needed

```bash
# Install Android SDK command-line tools (macOS)
brew install --cask android-commandlinetools

# Install platform tools (adb) and an emulator image
sdkmanager "platform-tools" "emulator" "system-images;android-34;google_apis;arm64-v8a"

# Create an AVD
avdmanager create avd -n zodiac-test -k "system-images;android-34;google_apis;arm64-v8a"

# Start the emulator
emulator -avd zodiac-test -no-audio -no-window &

# Verify ADB connection
adb devices
# List of devices attached
# emulator-5554   device

# In Chrome on emulator: navigate to chrome://flags
# Search for "Enable command line on non-rooted devices" -> Enabled
# Restart Chrome
```

**Note on network access from emulator:** The AVD emulator maps `10.0.2.2` to the host machine's
`localhost`. So if `dx serve` runs on `localhost:8080`, the emulator accesses it at
`http://10.0.2.2:8080`.

## Playwright Config Changes

```typescript
import { defineConfig, devices } from "@playwright/test";

export default defineConfig({
  testDir: "./tests",
  outputDir: "./test-results",
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 2 : 0,
  workers: process.env.CI ? 1 : undefined,
  reporter: [
    ["html", { outputFolder: "./playwright-report", open: "never" }],
    ["json", { outputFile: "./playwright-report/results.json" }],
    ["list"],
  ],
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
    {
      name: "android",
      use: { ...devices["Pixel 7"] },
    },
    // Desktop project placeholder -- requires Electron/WebView driver setup
    // {
    //   name: "desktop",
    //   use: { ... },
    // },
  ],
});
```

### ADB-Connected Emulator (Separate Test File)

The ADB approach cannot use the standard `@playwright/test` project system because it requires
the `_android` API to obtain the `BrowserContext`. Instead, create a custom fixture:

```typescript
// e2e/playwright/fixtures/android.fixture.ts
import { test as base, type BrowserContext, type Page } from "@playwright/test";
import { _android as android } from "playwright";

type AndroidFixtures = {
  androidContext: BrowserContext;
  androidPage: Page;
};

export const test = base.extend<AndroidFixtures>({
  androidContext: async ({}, use) => {
    const [device] = await android.devices();
    const context = await device.launchBrowser({
      baseURL: "http://10.0.2.2:8080",
    });
    await use(context);
    await context.close();
    await device.close();
  },
  androidPage: async ({ androidContext }, use) => {
    const page = await androidContext.newPage();
    await use(page);
  },
});

export { expect } from "@playwright/test";
```

```typescript
// e2e/playwright/tests/android-device.spec.ts
import { test, expect } from "../fixtures/android.fixture";
import { ZodiacPage } from "../pages/zodiac.page";

test("shows Leo for August 15 on real Android Chrome", async ({ androidPage }) => {
  // The SAME POM works -- that is the whole point
  const zodiac = new ZodiacPage(androidPage);
  await zodiac.goto();

  await zodiac.selectDate(15, 8, 1995);
  await zodiac.submit();

  const sign = await zodiac.getResultSign();
  expect(sign).toBe("Leo");
});
```

### NPM Scripts Update

```json
{
  "scripts": {
    "test:web": "playwright test --project=web",
    "test:android": "playwright test --project=android",
    "test:android-device": "playwright test tests/android-device.spec.ts",
    "test:desktop": "playwright test --project=desktop"
  }
}
```

## Limitations and Risks

### Experimental API Stability

- The `_android` module uses the `_` prefix convention, signaling it is NOT part of the stable
  public API
- Breaking changes have occurred: v1.54 broke `launchBrowser()` (fixed in v1.55)
- Playwright team has stated: "Not all tests have been run against the device, so not everything
  may work as expected"

### Touch Gesture Support

- Playwright on Android does NOT support swipe, pinch-to-zoom, or multi-touch gestures
- Our app (date picker + button) does not need these, so this is a non-issue for Zodiac

### CI Complexity for ADB Approach

- Running an AVD emulator in CI requires hardware acceleration (KVM on Linux, HAXM on macOS)
- GitHub Actions supports Android emulator via `reactivecircus/android-emulator-runner`
- Adds 2-3 minutes of setup time per CI run

### Network Access

- The emulator accesses the host via `10.0.2.2`, not `localhost`
- The `baseURL` in the ADB fixture must use this address
- Physical devices need the host machine's LAN IP instead

### WASM-Specific Considerations

- WASM execution in desktop Chromium vs mobile Chrome uses the same V8 engine
- Performance characteristics differ (ARM vs x86), but functional behavior is identical
- No WASM-specific issues reported with Playwright Android

## Testing Strategy Update

### Updated Platform Matrix

| Platform | Tool | Driver | Scope | POM Reuse |
|----------|------|--------|-------|-----------|
| Web | Playwright | Chromium (desktop) | Full: flow + errors + 12 signs | Yes |
| Android | Playwright | Chromium (Pixel 7 emulation) | Full: flow + errors + 12 signs | Yes |
| Android (device) | Playwright | Chrome via ADB (optional) | Full: flow + errors | Yes |
| Desktop | Playwright | Electron/WebView | Full: flow + errors | Yes |
| iOS | Maestro | iOS Simulator | Smoke: happy path only | No (YAML) |

### Key Insight -- POM Reuse

The same `ZodiacPage` class works across Web, Android (emulation), Android (ADB device), and
Desktop. The only difference is how the `Page` object is obtained:

- **Web/Android emulation**: Standard Playwright project -> `page` fixture
- **Android ADB**: Custom fixture -> `androidPage` from `device.launchBrowser()`
- **Desktop**: Electron launch -> `page` from Electron context

The POM does not care where the `Page` came from. This is the fundamental advantage over Maestro.

## Maestro Pain Points

Maestro is limited to iOS smoke tests in our strategy for these reasons:

### No Code Reuse with Playwright

- Maestro uses YAML, Playwright uses TypeScript
- Zero shared logic between the two -- every test is written twice
- POM pattern is impossible in YAML

### YAML Limitations for Intensive Testing

- No variables, no loops, no conditional logic (without GraalJS workarounds)
- Complex data-driven tests (all 12 signs) require 12 separate YAML files or hacky scripting
- No assertion library -- limited to `assertVisible` and `assertNotVisible`
- No `expect().toBe()`, no custom matchers, no soft assertions
- Error messages on failure are minimal compared to Playwright's diff output

### Debugging Experience

- No IDE integration for breakpoints or step-through
- No trace viewer equivalent
- Screenshot-on-failure is the primary debugging tool
- YAML syntax errors produce cryptic messages

### Maintenance Burden

- YAML flows drift from Playwright tests -- two sources of truth
- Selector changes require updates in both YAML and TypeScript
- No type safety -- a typo in a selector is only caught at runtime

### Why Keep Maestro for iOS at All

- Playwright has NO support for real iOS devices or simulators
- Playwright's WebKit emulation is desktop WebKit, NOT mobile Safari
- Maestro is the only practical option for iOS E2E without Appium's complexity
- Limiting to smoke tests keeps the maintenance burden minimal

## Sources

- [Playwright Android API (official docs)](https://playwright.dev/docs/api/class-android)
- [Playwright AndroidDevice API](https://playwright.dev/docs/api/class-androiddevice)
- [Playwright Emulation docs](https://playwright.dev/docs/emulation)
- [Playwright GitHub Issue #1122 -- Real mobile device support](https://github.com/microsoft/playwright/issues/1122)
- [Playwright GitHub Issue #36911 -- launchBrowser regression in v1.54](https://github.com/microsoft/playwright/issues/36911)
- [Playwright Android guide (ray.run)](https://ray.run/blog/playwright-mobile-app-testing-for-android-a-comprehensive-guide)
- [Playwright Mobile Testing (BrowserStack)](https://www.browserstack.com/guide/playwright-mobile-automation)
- [Playwright vs Maestro (Panto)](https://www.getpanto.ai/blog/playwright-vs-maestro)
- [TestMu AI -- Playwright Android on real devices](https://www.testmu.ai/blog/playwright-android-automation-on-real-device/)

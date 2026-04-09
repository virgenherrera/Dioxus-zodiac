# Page Object Model Specification

## Purpose

Page Object Model abstraction for Playwright E2E tests.

## Requirement: Page Object Structure

Playwright tests MUST use a `ZodiacPage` POM class.
Selectors MUST prefer `role`, `text`, `label`; `data-testid` as fallback.
Tests MUST follow AAA (Arrange-Act-Assert) pattern.

## Requirement: BasePage Class

```typescript
class BasePage {
  constructor(protected page: Page) {}
  async goto(): Promise<void>;
}
```

Provides shared navigation and utility methods for all page objects.

## Requirement: ZodiacPage Class

```typescript
class ZodiacPage extends BasePage {
  async selectDate(day: number, month: number, year: number): Promise<void>;
  async submit(): Promise<void>;
  async getResultSign(): Promise<string>;
  async getResultEmoji(): Promise<string>;
  async getErrorMessage(): Promise<string>;
  async isResultVisible(): Promise<boolean>;
  async isErrorVisible(): Promise<boolean>;
}
```

## Requirement: Selector Strategy

| Priority | Strategy | Example |
|----------|----------|---------|
| 1 | Role | `page.getByRole('button', { name: 'Calculate' })` |
| 2 | Text | `page.getByText('Leo')` |
| 3 | Label | `page.getByLabel('Day')` |
| 4 (fallback) | data-testid | `page.getByTestId('zodiac-result')` |

Semantic selectors test accessibility for free. `data-testid` is reserved
for cases where Dioxus rendering does not expose semantic attributes.

## Requirement: AAA Test Pattern

Every test MUST follow Arrange-Act-Assert:

### Scenario: AAA happy path

```typescript
test('shows Leo for August 15', async ({ page }) => {
  // Arrange
  const zodiac = new ZodiacPage(page);
  await zodiac.goto();

  // Act
  await zodiac.selectDate(15, 8, 1995);
  await zodiac.submit();

  // Assert
  const sign = await zodiac.getResultSign();
  expect(sign).toBe('Leo');
});
```

### Scenario: AAA error path

```typescript
test('shows error for February 31', async ({ page }) => {
  // Arrange
  const zodiac = new ZodiacPage(page);
  await zodiac.goto();

  // Act
  await zodiac.selectDate(31, 2, 1990);
  await zodiac.submit();

  // Assert
  const error = await zodiac.getErrorMessage();
  expect(error).toContain('does not exist');
});
```

## Requirement: Playwright Config

Two projects sharing the same page objects:

| Project | Browser | Target |
|---------|---------|--------|
| `web` | Chromium | `dx serve` (localhost) |
| `desktop` | Electron/WebView | Desktop app binary |

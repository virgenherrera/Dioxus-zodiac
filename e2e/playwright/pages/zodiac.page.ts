import { type Page } from "@playwright/test";
import { BasePage } from "./base.page";

/**
 * Page Object for the Zodiac Sign Calculator.
 *
 * Selector strategy (per spec/pom.md):
 *   1. role / label (semantic — tests accessibility for free)
 *   2. text
 *   3. data-testid (fallback)
 *
 * Actual selectors are derived from the Dioxus component source:
 *   - select#day   with aria-label="Day"
 *   - select#month with aria-label="Month"
 *   - select#year  with aria-label="Year"
 *   - button text  "Find My Sign"
 *   - div#zodiac-result  (.sign-emoji, h2 for sign name, .date-range, .message)
 *   - div#error-display  (.error-message)
 */
export class ZodiacPage extends BasePage {
  constructor(page: Page) {
    super(page);
  }

  // ── Locators (semantic-first) ──────────────────────────────────────

  private get daySelect() {
    return this.page.getByLabel("Day");
  }

  private get monthSelect() {
    return this.page.getByLabel("Month");
  }

  private get yearSelect() {
    return this.page.getByLabel("Year");
  }

  private get submitButton() {
    return this.page.getByRole("button", { name: "Find My Sign" });
  }

  private get resultContainer() {
    return this.page.locator("#zodiac-result");
  }

  private get errorContainer() {
    return this.page.locator("#error-display");
  }

  // ── Actions ────────────────────────────────────────────────────────

  /**
   * Select a date in the day/month/year dropdowns.
   * Month is 1-indexed (1 = January).
   */
  async selectDate(
    day: number,
    month: number,
    year: number,
  ): Promise<void> {
    await this.daySelect.selectOption(String(day));
    await this.monthSelect.selectOption(String(month));
    await this.yearSelect.selectOption(String(year));
  }

  /** Click the "Find My Sign" submit button. */
  async submit(): Promise<void> {
    await this.submitButton.click();
  }

  // ── Queries ────────────────────────────────────────────────────────

  /** Get the zodiac sign name text (e.g. "Leo"). */
  async getResultSign(): Promise<string> {
    const heading = this.resultContainer.locator("h2");
    return (await heading.textContent()) ?? "";
  }

  /** Get the zodiac emoji text (e.g. the Leo symbol). */
  async getResultEmoji(): Promise<string> {
    const emoji = this.resultContainer.locator(".sign-emoji");
    return (await emoji.textContent()) ?? "";
  }

  /** Get the date range text (e.g. "Jul 23 - Aug 22"). */
  async getResultDateRange(): Promise<string> {
    const range = this.resultContainer.locator(".date-range");
    return (await range.textContent()) ?? "";
  }

  /** Get the result message text. */
  async getResultMessage(): Promise<string> {
    const message = this.resultContainer.locator(".message");
    return (await message.textContent()) ?? "";
  }

  /** Get the error message text. */
  async getErrorMessage(): Promise<string> {
    const error = this.errorContainer.locator(".error-message");
    return (await error.textContent()) ?? "";
  }

  /** Check whether the zodiac result section is visible. */
  async isResultVisible(): Promise<boolean> {
    return this.resultContainer.isVisible();
  }

  /** Check whether the error display section is visible. */
  async isErrorVisible(): Promise<boolean> {
    return this.errorContainer.isVisible();
  }
}

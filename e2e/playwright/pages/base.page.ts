import { type Page } from "@playwright/test";

/**
 * Base page class providing shared navigation and utility methods.
 * All page objects extend this class.
 */
export class BasePage {
  constructor(protected readonly page: Page) {}

  /** Navigate to the application root. */
  async goto(): Promise<void> {
    await this.page.goto("/");
    await this.page.waitForLoadState("networkidle");
  }

  /** Wait for the page to finish any pending renders. */
  async waitForRender(): Promise<void> {
    // Dioxus WASM apps hydrate asynchronously — give the WASM module
    // time to mount by waiting for a known root element.
    await this.page.locator("#date-picker").waitFor({ state: "visible" });
  }
}

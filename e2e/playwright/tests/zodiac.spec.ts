import { test, expect } from "@playwright/test";
import { ZodiacPage } from "../pages/zodiac.page";

test.describe("Zodiac Sign Calculator", () => {
  let zodiac: ZodiacPage;

  test.beforeEach(async ({ page }) => {
    zodiac = new ZodiacPage(page);
    await zodiac.goto();
    await zodiac.waitForRender();
  });

  // ── Happy Path ───────────────────────────────────────────────────

  test("shows Leo for August 15", async () => {
    // Arrange — page already loaded in beforeEach

    // Act
    await zodiac.selectDate(15, 8, 1995);
    await zodiac.submit();

    // Assert
    expect(await zodiac.isResultVisible()).toBe(true);
    expect(await zodiac.getResultSign()).toBe("Leo");
    expect(await zodiac.getResultEmoji()).toBeTruthy();
    expect(await zodiac.getResultDateRange()).toBe("Jul 23 - Aug 22");
  });

  // ── Invalid Date (Error Path) ────────────────────────────────────

  test("shows error for February 31", async () => {
    // Arrange — page already loaded

    // Act
    await zodiac.selectDate(31, 2, 1990);
    await zodiac.submit();

    // Assert
    expect(await zodiac.isErrorVisible()).toBe(true);
    const error = await zodiac.getErrorMessage();
    expect(error).toContain("does not exist");
  });

  // ── All 12 Signs ─────────────────────────────────────────────────

  const allSigns: Array<{ day: number; month: number; sign: string }> = [
    { day: 5, month: 4, sign: "Aries" },        // Apr 5
    { day: 10, month: 5, sign: "Taurus" },       // May 10
    { day: 5, month: 6, sign: "Gemini" },        // Jun 5
    { day: 10, month: 7, sign: "Cancer" },       // Jul 10
    { day: 15, month: 8, sign: "Leo" },          // Aug 15
    { day: 10, month: 9, sign: "Virgo" },        // Sep 10
    { day: 5, month: 10, sign: "Libra" },        // Oct 5
    { day: 5, month: 11, sign: "Scorpio" },      // Nov 5
    { day: 5, month: 12, sign: "Sagittarius" },  // Dec 5
    { day: 5, month: 1, sign: "Capricorn" },     // Jan 5
    { day: 5, month: 2, sign: "Aquarius" },      // Feb 5
    { day: 5, month: 3, sign: "Pisces" },        // Mar 5
  ];

  for (const { day, month, sign } of allSigns) {
    test(`shows ${sign} for day=${day} month=${month}`, async () => {
      // Arrange — page already loaded

      // Act
      await zodiac.selectDate(day, month, 1995);
      await zodiac.submit();

      // Assert
      expect(await zodiac.isResultVisible()).toBe(true);
      expect(await zodiac.getResultSign()).toBe(sign);
    });
  }

  // ── Boundary Dates (Sign Transitions) ────────────────────────────

  const boundaryDates: Array<{ day: number; month: number; sign: string; label: string }> = [
    // Capricorn / Aquarius boundary
    { day: 19, month: 1, sign: "Capricorn", label: "Jan 19 is Capricorn (last day)" },
    { day: 20, month: 1, sign: "Aquarius", label: "Jan 20 is Aquarius (first day)" },

    // Aquarius / Pisces boundary
    { day: 18, month: 2, sign: "Aquarius", label: "Feb 18 is Aquarius (last day)" },
    { day: 19, month: 2, sign: "Pisces", label: "Feb 19 is Pisces (first day)" },

    // Pisces / Aries boundary
    { day: 20, month: 3, sign: "Pisces", label: "Mar 20 is Pisces (last day)" },
    { day: 21, month: 3, sign: "Aries", label: "Mar 21 is Aries (first day)" },

    // Aries / Taurus boundary
    { day: 19, month: 4, sign: "Aries", label: "Apr 19 is Aries (last day)" },
    { day: 20, month: 4, sign: "Taurus", label: "Apr 20 is Taurus (first day)" },

    // Taurus / Gemini boundary
    { day: 20, month: 5, sign: "Taurus", label: "May 20 is Taurus (last day)" },
    { day: 21, month: 5, sign: "Gemini", label: "May 21 is Gemini (first day)" },

    // Gemini / Cancer boundary
    { day: 20, month: 6, sign: "Gemini", label: "Jun 20 is Gemini (last day)" },
    { day: 21, month: 6, sign: "Cancer", label: "Jun 21 is Cancer (first day)" },

    // Cancer / Leo boundary
    { day: 22, month: 7, sign: "Cancer", label: "Jul 22 is Cancer (last day)" },
    { day: 23, month: 7, sign: "Leo", label: "Jul 23 is Leo (first day)" },

    // Leo / Virgo boundary
    { day: 22, month: 8, sign: "Leo", label: "Aug 22 is Leo (last day)" },
    { day: 23, month: 8, sign: "Virgo", label: "Aug 23 is Virgo (first day)" },

    // Virgo / Libra boundary
    { day: 22, month: 9, sign: "Virgo", label: "Sep 22 is Virgo (last day)" },
    { day: 23, month: 9, sign: "Libra", label: "Sep 23 is Libra (first day)" },

    // Libra / Scorpio boundary
    { day: 22, month: 10, sign: "Libra", label: "Oct 22 is Libra (last day)" },
    { day: 23, month: 10, sign: "Scorpio", label: "Oct 23 is Scorpio (first day)" },

    // Scorpio / Sagittarius boundary
    { day: 21, month: 11, sign: "Scorpio", label: "Nov 21 is Scorpio (last day)" },
    { day: 22, month: 11, sign: "Sagittarius", label: "Nov 22 is Sagittarius (first day)" },

    // Sagittarius / Capricorn boundary
    { day: 21, month: 12, sign: "Sagittarius", label: "Dec 21 is Sagittarius (last day)" },
    { day: 22, month: 12, sign: "Capricorn", label: "Dec 22 is Capricorn (first day)" },
  ];

  for (const { day, month, sign, label } of boundaryDates) {
    test(`boundary: ${label}`, async () => {
      // Arrange — page already loaded

      // Act
      await zodiac.selectDate(day, month, 1995);
      await zodiac.submit();

      // Assert
      expect(await zodiac.isResultVisible()).toBe(true);
      expect(await zodiac.getResultSign()).toBe(sign);
    });
  }
});

use dioxus::prelude::*;
use domain::{BirthDate, DateError, ZodiacResult};

use super::error_display::ErrorDisplay;
use super::zodiac_result::ZodiacResultView;

#[component]
pub fn DatePicker() -> Element {
    let mut day = use_signal(|| 1u32);
    let mut month = use_signal(|| 1u32);
    let mut year = use_signal(|| 2000u32);
    let mut result = use_signal(|| None::<Result<ZodiacResult, DateError>>);

    let on_submit = move |_| {
        let outcome = BirthDate::new(day(), month(), year()).map(ZodiacResult::from_birth_date);
        result.set(Some(outcome));
    };

    rsx! {
        div { id: "date-picker",
            h1 { "What's Your Zodiac Sign?" }

            div { class: "form-group",
                label { r#for: "day", "Day" }
                select {
                    id: "day",
                    "aria-label": "Day",
                    value: "{day}",
                    onchange: move |evt| {
                        if let Ok(v) = evt.value().parse::<u32>() {
                            day.set(v);
                        }
                    },
                    for d in 1..=31 {
                        option { value: "{d}", "{d}" }
                    }
                }
            }

            div { class: "form-group",
                label { r#for: "month", "Month" }
                select {
                    id: "month",
                    "aria-label": "Month",
                    value: "{month}",
                    onchange: move |evt| {
                        if let Ok(v) = evt.value().parse::<u32>() {
                            month.set(v);
                        }
                    },
                    for (i, name) in MONTH_NAMES.iter().enumerate() {
                        { let val = i + 1; rsx! { option { value: "{val}", "{name}" } } }
                    }
                }
            }

            div { class: "form-group",
                label { r#for: "year", "Year" }
                select {
                    id: "year",
                    "aria-label": "Year",
                    value: "{year}",
                    onchange: move |evt| {
                        if let Ok(v) = evt.value().parse::<u32>() {
                            year.set(v);
                        }
                    },
                    for y in (1924..=2025).rev() {
                        option { value: "{y}", "{y}" }
                    }
                }
            }

            button {
                onclick: on_submit,
                "Find My Sign"
            }

            match result() {
                Some(Ok(zodiac)) => rsx! { ZodiacResultView { result: zodiac } },
                Some(Err(error)) => rsx! { ErrorDisplay { error } },
                None => rsx! {},
            }
        }
    }
}

const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

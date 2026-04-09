use dioxus::prelude::*;
use domain::ZodiacResult;

#[component]
pub fn ZodiacResultView(result: ZodiacResult) -> Element {
    rsx! {
        div { id: "zodiac-result",
            div { class: "sign-emoji", "{result.sign.emoji()}" }
            h2 { "{result.sign.name()}" }
            p { class: "date-range", "{result.sign.date_range()}" }
            p { class: "message", "{result.message}" }
        }
    }
}

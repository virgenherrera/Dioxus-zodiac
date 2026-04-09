use dioxus::prelude::*;
use domain::DateError;

#[component]
pub fn ErrorDisplay(error: DateError) -> Element {
    rsx! {
        div { id: "error-display",
            p { class: "error-message", "{error}" }
        }
    }
}

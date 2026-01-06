use crate::models::Category;
use crate::server::create_manual_entry;
use dioxus::prelude::*;

#[component]
pub fn ManualEntryForm(on_entry_created: EventHandler<()>) -> Element {
    let mut selected_category = use_signal(|| Category::Engineering);
    let mut date = use_signal(String::new);
    let mut start_time = use_signal(|| "09:00".to_string());
    let mut end_time = use_signal(|| "10:00".to_string());
    let mut is_loading = use_signal(|| false);
    let mut error_message = use_signal(|| None::<String>);
    let mut is_expanded = use_signal(|| false);

    // Initialize date to today on mount
    use_effect(move || {
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        date.set(today);
    });

    let handle_submit = move |evt: FormEvent| {
        evt.prevent_default();
        let category = selected_category();
        let date_val = date();
        let start_val = start_time();
        let end_val = end_time();

        spawn(async move {
            is_loading.set(true);
            error_message.set(None);

            match create_manual_entry(category, date_val, start_val, end_val).await {
                Ok(_) => {
                    on_entry_created.call(());
                    // Reset form
                    start_time.set("09:00".to_string());
                    end_time.set("10:00".to_string());
                    is_expanded.set(false);
                }
                Err(e) => {
                    error_message.set(Some(e.to_string()));
                }
            }
            is_loading.set(false);
        });
    };

    let get_category_styles = |category: Category, is_selected: bool| -> (&'static str, &'static str) {
        match category {
            Category::Sales => {
                if is_selected {
                    ("bg-blue-600 border-blue-600", "text-white")
                } else {
                    ("bg-white border-gray-200 hover:bg-blue-50", "text-gray-700")
                }
            }
            Category::Marketing => {
                if is_selected {
                    ("bg-purple-600 border-purple-600", "text-white")
                } else {
                    ("bg-white border-gray-200 hover:bg-purple-50", "text-gray-700")
                }
            }
            Category::Engineering => {
                if is_selected {
                    ("bg-green-600 border-green-600", "text-white")
                } else {
                    ("bg-white border-gray-200 hover:bg-green-50", "text-gray-700")
                }
            }
            Category::Product => {
                if is_selected {
                    ("bg-orange-500 border-orange-500", "text-white")
                } else {
                    ("bg-white border-gray-200 hover:bg-orange-50", "text-gray-700")
                }
            }
        }
    };

    rsx! {
        div { class: "bg-white border border-gray-200 rounded-lg shadow-sm overflow-hidden",
            // Header with toggle
            button {
                r#type: "button",
                class: "w-full px-6 py-4 flex items-center justify-between text-left hover:bg-gray-50 transition-colors",
                onclick: move |_| is_expanded.set(!is_expanded()),
                div { class: "flex items-center gap-3",
                    svg { class: "w-5 h-5 text-gray-500",
                        xmlns: "http://www.w3.org/2000/svg",
                        fill: "none",
                        view_box: "0 0 24 24",
                        stroke_width: "2",
                        stroke: "currentColor",
                        path {
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            d: "M12 4.5v15m7.5-7.5h-15"
                        }
                    }
                    h3 { class: "text-lg font-semibold text-gray-900",
                        "Add Manual Entry"
                    }
                }
                svg {
                    class: "w-5 h-5 text-gray-400 transition-transform",
                    class: if is_expanded() { "rotate-180" } else { "" },
                    xmlns: "http://www.w3.org/2000/svg",
                    fill: "none",
                    view_box: "0 0 24 24",
                    stroke_width: "2",
                    stroke: "currentColor",
                    path {
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        d: "m19.5 8.25-7.5 7.5-7.5-7.5"
                    }
                }
            }

            // Expandable form
            if is_expanded() {
                form {
                    class: "px-6 pb-6 border-t border-gray-100 pt-4",
                    onsubmit: handle_submit,

                    // Error message
                    if let Some(ref err) = error_message() {
                        div { class: "mb-4 p-3 bg-red-50 border border-red-200 rounded-lg text-sm text-red-700",
                            "{err}"
                        }
                    }

                    // Category selector
                    div { class: "mb-4",
                        label { class: "block text-sm font-medium text-gray-700 mb-2",
                            "Category"
                        }
                        div { class: "inline-flex rounded-lg shadow-sm",
                            for (idx, category) in Category::all().iter().enumerate() {
                                {
                                    let category = *category;
                                    let is_selected = selected_category() == category;
                                    let is_first = idx == 0;
                                    let is_last = idx == 3;

                                    let rounded = if is_first {
                                        "rounded-s-lg"
                                    } else if is_last {
                                        "rounded-e-lg"
                                    } else {
                                        ""
                                    };

                                    let (bg_class, text_class) = get_category_styles(category, is_selected);

                                    rsx! {
                                        button {
                                            r#type: "button",
                                            class: "px-3 py-2 text-sm font-medium border -ms-px first:ms-0 {rounded} {bg_class} {text_class}",
                                            onclick: move |_| selected_category.set(category),
                                            "{category.as_str()}"
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Date and time inputs
                    div { class: "grid grid-cols-3 gap-4 mb-4",
                        // Date
                        div {
                            label { class: "block text-sm font-medium text-gray-700 mb-1",
                                "Date"
                            }
                            input {
                                r#type: "date",
                                class: "w-full px-3 py-2 border border-gray-300 rounded-lg text-sm focus:ring-2 focus:ring-blue-500 focus:border-blue-500",
                                value: "{date()}",
                                oninput: move |evt| date.set(evt.value())
                            }
                        }

                        // Start time
                        div {
                            label { class: "block text-sm font-medium text-gray-700 mb-1",
                                "Start"
                            }
                            input {
                                r#type: "time",
                                class: "w-full px-3 py-2 border border-gray-300 rounded-lg text-sm focus:ring-2 focus:ring-blue-500 focus:border-blue-500",
                                value: "{start_time()}",
                                oninput: move |evt| start_time.set(evt.value())
                            }
                        }

                        // End time
                        div {
                            label { class: "block text-sm font-medium text-gray-700 mb-1",
                                "End"
                            }
                            input {
                                r#type: "time",
                                class: "w-full px-3 py-2 border border-gray-300 rounded-lg text-sm focus:ring-2 focus:ring-blue-500 focus:border-blue-500",
                                value: "{end_time()}",
                                oninput: move |evt| end_time.set(evt.value())
                            }
                        }
                    }

                    // Submit button
                    button {
                        r#type: "submit",
                        class: "w-full px-4 py-2.5 text-sm font-medium text-white bg-blue-600 hover:bg-blue-700 focus:ring-4 focus:ring-blue-300 rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed",
                        disabled: is_loading(),
                        if is_loading() { "Adding..." } else { "Add Entry" }
                    }
                }
            }
        }
    }
}

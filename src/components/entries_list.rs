use crate::models::{format_duration, Category, TimeEntry};
use crate::server::{delete_entry, get_entries};
use chrono_tz::Europe::Copenhagen;
use dioxus::prelude::*;

#[component]
pub fn EntriesList(refresh_trigger: i32) -> Element {
    let mut entries = use_signal(Vec::<TimeEntry>::new);
    let mut is_loading = use_signal(|| true);

    // Load entries on mount and when refresh_trigger changes
    use_effect(move || {
        let _ = refresh_trigger;
        spawn(async move {
            is_loading.set(true);
            if let Ok(data) = get_entries().await {
                entries.set(data);
            }
            is_loading.set(false);
        });
    });

    let handle_delete = move |id: i64| {
        spawn(async move {
            if let Ok(_) = delete_entry(id).await {
                // Refresh list
                if let Ok(data) = get_entries().await {
                    entries.set(data);
                }
            }
        });
    };

    let format_date = |iso: &str| -> String {
        if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(iso) {
            dt.with_timezone(&Copenhagen).format("%b %d, %Y").to_string()
        } else {
            iso.to_string()
        }
    };

    let format_time_only = |iso: &str| -> String {
        if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(iso) {
            dt.with_timezone(&Copenhagen).format("%H:%M").to_string()
        } else {
            iso.to_string()
        }
    };

    let get_category_badge = |category: Category| -> (&'static str, &'static str) {
        match category {
            Category::Sales => ("bg-blue-100", "text-blue-800"),
            Category::Marketing => ("bg-purple-100", "text-purple-800"),
            Category::Engineering => ("bg-green-100", "text-green-800"),
            Category::Product => ("bg-orange-100", "text-orange-800"),
        }
    };

    rsx! {
        div { class: "bg-white border border-gray-200 rounded-lg shadow-sm overflow-hidden",
            // Header
            div { class: "px-6 py-4 border-b border-gray-200 bg-gray-50",
                h3 { class: "text-lg font-semibold text-gray-900",
                    "Recent Entries"
                }
            }

            if is_loading() {
                div { class: "flex items-center justify-center py-12",
                    svg { class: "animate-spin h-8 w-8 text-blue-600",
                        xmlns: "http://www.w3.org/2000/svg",
                        fill: "none",
                        view_box: "0 0 24 24",
                        circle {
                            class: "opacity-25",
                            cx: "12",
                            cy: "12",
                            r: "10",
                            stroke: "currentColor",
                            stroke_width: "4"
                        }
                        path {
                            class: "opacity-75",
                            fill: "currentColor",
                            d: "M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"
                        }
                    }
                }
            } else if entries().is_empty() {
                div { class: "text-center py-12",
                    svg { class: "mx-auto h-12 w-12 text-gray-300",
                        xmlns: "http://www.w3.org/2000/svg",
                        fill: "none",
                        view_box: "0 0 24 24",
                        stroke_width: "1.5",
                        stroke: "currentColor",
                        path {
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            d: "M19.5 14.25v-2.625a3.375 3.375 0 0 0-3.375-3.375h-1.5A1.125 1.125 0 0 1 13.5 7.125v-1.5a3.375 3.375 0 0 0-3.375-3.375H8.25m0 12.75h7.5m-7.5 3H12M10.5 2.25H5.625c-.621 0-1.125.504-1.125 1.125v17.25c0 .621.504 1.125 1.125 1.125h12.75c.621 0 1.125-.504 1.125-1.125V11.25a9 9 0 0 0-9-9Z"
                        }
                    }
                    p { class: "mt-2 text-sm text-gray-500",
                        "No time entries yet"
                    }
                    p { class: "text-xs text-gray-400",
                        "Start tracking to see your entries here"
                    }
                }
            } else {
                div { class: "overflow-x-auto",
                    table { class: "w-full text-sm text-left text-gray-500",
                        thead { class: "text-xs text-gray-700 uppercase bg-gray-50 border-b border-gray-200",
                            tr {
                                th { class: "px-6 py-3 font-medium", "Date" }
                                th { class: "px-6 py-3 font-medium", "Category" }
                                th { class: "px-6 py-3 font-medium", "Time" }
                                th { class: "px-6 py-3 font-medium", "Duration" }
                                th { class: "px-6 py-3 font-medium", "" }
                            }
                        }
                        tbody {
                            for entry in entries() {
                                {
                                    let (bg, text) = get_category_badge(entry.category);
                                    rsx! {
                                        tr {
                                            key: "{entry.id}",
                                            class: "bg-white border-b border-gray-200 hover:bg-gray-50 transition-colors",
                                            td { class: "px-6 py-4 font-medium text-gray-900 whitespace-nowrap",
                                                "{format_date(&entry.start_time)}"
                                            }
                                            td { class: "px-6 py-4",
                                                span { class: "{bg} {text} text-xs font-medium px-2.5 py-0.5 rounded",
                                                    "{entry.category.as_str()}"
                                                }
                                            }
                                            td { class: "px-6 py-4 text-gray-600",
                                                "{format_time_only(&entry.start_time)}"
                                                if let Some(ref end) = entry.end_time {
                                                    span { class: "text-gray-400", " - " }
                                                    "{format_time_only(end)}"
                                                }
                                            }
                                            td { class: "px-6 py-4 font-medium text-gray-900",
                                                if let Some(seconds) = entry.duration_seconds {
                                                    "{format_duration(seconds)}"
                                                }
                                            }
                                            td { class: "px-6 py-4 text-right",
                                                button {
                                                    r#type: "button",
                                                    class: "text-red-600 hover:text-red-800 hover:underline text-xs font-medium transition-colors",
                                                    onclick: move |_| handle_delete(entry.id),
                                                    "Delete"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

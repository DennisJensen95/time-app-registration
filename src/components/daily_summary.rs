use crate::models::{Category, DailySummary};
use crate::server::get_today_summary;
use dioxus::prelude::*;

#[component]
pub fn DailySummaryView(refresh_trigger: i32) -> Element {
    let mut summary = use_signal(|| None::<DailySummary>);
    let mut is_loading = use_signal(|| true);

    // Load summary on mount and when refresh_trigger changes
    use_effect(move || {
        let _ = refresh_trigger;
        spawn(async move {
            is_loading.set(true);
            if let Ok(data) = get_today_summary().await {
                summary.set(Some(data));
            }
            is_loading.set(false);
        });
    });

    let get_bar_color = |category: Category| -> &'static str {
        match category {
            Category::Sales => "bg-blue-600",
            Category::Marketing => "bg-purple-600",
            Category::Engineering => "bg-green-600",
            Category::Product => "bg-orange-500",
        }
    };

    let get_bg_color = |category: Category| -> &'static str {
        match category {
            Category::Sales => "bg-blue-100",
            Category::Marketing => "bg-purple-100",
            Category::Engineering => "bg-green-100",
            Category::Product => "bg-orange-100",
        }
    };

    let get_text_color = |category: Category| -> &'static str {
        match category {
            Category::Sales => "text-blue-700",
            Category::Marketing => "text-purple-700",
            Category::Engineering => "text-green-700",
            Category::Product => "text-orange-700",
        }
    };

    rsx! {
        div { class: "bg-white border border-gray-200 rounded-lg shadow-sm",
            // Header
            div { class: "px-6 py-4 border-b border-gray-200",
                h3 { class: "text-lg font-semibold text-gray-900",
                    "Today's Summary"
                }
            }

            // Content
            div { class: "p-6",
                if is_loading() {
                    div { class: "flex items-center justify-center py-8",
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
                } else if let Some(s) = summary() {
                    if s.total_seconds == 0 {
                        div { class: "text-center py-8",
                            svg { class: "mx-auto h-12 w-12 text-gray-300",
                                xmlns: "http://www.w3.org/2000/svg",
                                fill: "none",
                                view_box: "0 0 24 24",
                                stroke_width: "1.5",
                                stroke: "currentColor",
                                path {
                                    stroke_linecap: "round",
                                    stroke_linejoin: "round",
                                    d: "M12 6v6h4.5m4.5 0a9 9 0 1 1-18 0 9 9 0 0 1 18 0Z"
                                }
                            }
                            p { class: "mt-2 text-sm text-gray-500",
                                "No time tracked today yet"
                            }
                        }
                    } else {
                        div { class: "space-y-4",
                            for category in Category::all() {
                                {
                                    let percentage = s.percentage(category);
                                    let duration = s.formatted_duration(category);
                                    let bar_color = get_bar_color(category);
                                    let bg_color = get_bg_color(category);
                                    let text_color = get_text_color(category);

                                    rsx! {
                                        div {
                                            div { class: "flex items-center justify-between mb-1.5",
                                                div { class: "flex items-center gap-2",
                                                    span { class: "w-3 h-3 rounded-full {bar_color}" }
                                                    span { class: "text-sm font-medium text-gray-700",
                                                        "{category.as_str()}"
                                                    }
                                                }
                                                span { class: "text-sm font-medium {text_color}",
                                                    "{duration}"
                                                }
                                            }
                                            div { class: "w-full {bg_color} rounded-full h-2.5",
                                                div {
                                                    class: "{bar_color} h-2.5 rounded-full transition-all duration-500 ease-out",
                                                    style: "width: {percentage}%",
                                                }
                                            }
                                            div { class: "text-right mt-1",
                                                span { class: "text-xs text-gray-500",
                                                    "{percentage:.1}%"
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            // Total time
                            div { class: "pt-4 mt-4 border-t border-gray-200",
                                div { class: "flex items-center justify-between",
                                    span { class: "text-base font-semibold text-gray-900",
                                        "Total Today"
                                    }
                                    span { class: "text-base font-semibold text-gray-900",
                                        {
                                            let hours = s.total_seconds / 3600;
                                            let minutes = (s.total_seconds % 3600) / 60;
                                            format!("{}h {}m", hours, minutes)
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

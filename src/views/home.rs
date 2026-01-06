use crate::components::{DailySummaryView, EntriesList, ManualEntryForm, TimeTracker};
use dioxus::prelude::*;

#[component]
pub fn Home() -> Element {
    let mut refresh_trigger = use_signal(|| 0);

    let handle_refresh = move |_| {
        refresh_trigger.set(refresh_trigger() + 1);
    };

    rsx! {
        div { class: "max-w-4xl mx-auto px-4 py-8",
            // Timer component - full width, prominent
            TimeTracker { on_timer_stop: handle_refresh }

            // Manual entry form
            div { class: "mt-6",
                ManualEntryForm { on_entry_created: handle_refresh }
            }

            // Two column layout for summary and entries on larger screens
            div { class: "grid grid-cols-1 lg:grid-cols-2 gap-6 mt-6",
                // Daily summary
                DailySummaryView { refresh_trigger: refresh_trigger() }

                // Quick stats card
                div { class: "bg-white border border-gray-200 rounded-lg shadow-sm p-6",
                    h3 { class: "text-lg font-semibold text-gray-900 mb-4",
                        "Quick Tips"
                    }
                    ul { class: "space-y-3 text-sm text-gray-600",
                        li { class: "flex items-start gap-2",
                            svg { class: "w-5 h-5 text-blue-500 mt-0.5 flex-shrink-0",
                                xmlns: "http://www.w3.org/2000/svg",
                                fill: "none",
                                view_box: "0 0 24 24",
                                stroke_width: "2",
                                stroke: "currentColor",
                                path {
                                    stroke_linecap: "round",
                                    stroke_linejoin: "round",
                                    d: "M9 12.75 11.25 15 15 9.75M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0Z"
                                }
                            }
                            "Select a category before starting"
                        }
                        li { class: "flex items-start gap-2",
                            svg { class: "w-5 h-5 text-green-500 mt-0.5 flex-shrink-0",
                                xmlns: "http://www.w3.org/2000/svg",
                                fill: "none",
                                view_box: "0 0 24 24",
                                stroke_width: "2",
                                stroke: "currentColor",
                                path {
                                    stroke_linecap: "round",
                                    stroke_linejoin: "round",
                                    d: "M9 12.75 11.25 15 15 9.75M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0Z"
                                }
                            }
                            "Timer auto-saves when stopped"
                        }
                        li { class: "flex items-start gap-2",
                            svg { class: "w-5 h-5 text-purple-500 mt-0.5 flex-shrink-0",
                                xmlns: "http://www.w3.org/2000/svg",
                                fill: "none",
                                view_box: "0 0 24 24",
                                stroke_width: "2",
                                stroke: "currentColor",
                                path {
                                    stroke_linecap: "round",
                                    stroke_linejoin: "round",
                                    d: "M9 12.75 11.25 15 15 9.75M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0Z"
                                }
                            }
                            "View daily breakdown below"
                        }
                    }
                }
            }

            // Entries list - full width below
            div { class: "mt-6",
                EntriesList { refresh_trigger: refresh_trigger() }
            }
        }
    }
}

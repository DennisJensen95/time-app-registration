use crate::models::{Category, TimeEntry};
use crate::server::{get_active_timer, start_timer, stop_timer};
use dioxus::prelude::*;

#[component]
pub fn TimeTracker(on_timer_stop: EventHandler<()>) -> Element {
    let mut active_entry = use_signal(|| None::<TimeEntry>);
    let mut selected_category = use_signal(|| Category::Engineering);
    let mut elapsed_seconds = use_signal(|| 0i64);
    let mut is_loading = use_signal(|| false);
    let mut tick = use_signal(|| 0u32);

    // Load active timer on mount
    use_effect(move || {
        spawn(async move {
            if let Ok(entry) = get_active_timer().await {
                if let Some(ref e) = entry {
                    selected_category.set(e.category);
                }
                active_entry.set(entry);
            }
        });
    });

    // Update elapsed time based on start_time
    use_effect(move || {
        let _ = tick();
        if let Some(ref entry) = active_entry() {
            if let Ok(start) = chrono::DateTime::parse_from_rfc3339(&entry.start_time) {
                let now = chrono::Utc::now();
                let elapsed = (now - start.with_timezone(&chrono::Utc)).num_seconds();
                elapsed_seconds.set(elapsed);
            }
        }
    });

    // Timer interval using spawn
    use_effect(move || {
        spawn(async move {
            loop {
                #[cfg(target_arch = "wasm32")]
                gloo_timers::future::TimeoutFuture::new(1000).await;
                #[cfg(not(target_arch = "wasm32"))]
                std::thread::sleep(std::time::Duration::from_secs(1));

                tick.set(tick() + 1);
            }
        });
    });

    let handle_start = move |_| {
        let category = selected_category();
        spawn(async move {
            is_loading.set(true);
            if let Ok(entry) = start_timer(category).await {
                active_entry.set(Some(entry));
                elapsed_seconds.set(0);
            }
            is_loading.set(false);
        });
    };

    let handle_stop = move |_| {
        if let Some(entry) = active_entry() {
            spawn(async move {
                is_loading.set(true);
                if let Ok(_) = stop_timer(entry.id, entry.start_time).await {
                    active_entry.set(None);
                    elapsed_seconds.set(0);
                    on_timer_stop.call(());
                }
                is_loading.set(false);
            });
        }
    };

    let format_time = |seconds: i64| {
        let h = seconds / 3600;
        let m = (seconds % 3600) / 60;
        let s = seconds % 60;
        format!("{:02}:{:02}:{:02}", h, m, s)
    };

    let is_active = active_entry().is_some();

    rsx! {
        div { class: "bg-white border border-gray-200 rounded-lg shadow-sm",
            // Header
            div { class: "px-6 py-4 border-b border-gray-200",
                div { class: "flex items-center justify-between",
                    h2 { class: "text-lg font-semibold text-gray-900",
                        "Time Tracker"
                    }
                    if is_active {
                        span { class: "inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full text-xs font-medium bg-green-100 text-green-800",
                            span { class: "w-2 h-2 bg-green-500 rounded-full animate-pulse" }
                            "Recording"
                        }
                    } else {
                        span { class: "inline-flex items-center px-3 py-1.5 rounded-full text-xs font-medium bg-gray-100 text-gray-600",
                            "Ready"
                        }
                    }
                }
            }

            // Timer display
            div { class: "px-6 py-8 text-center",
                div { class: "text-7xl font-mono font-bold tracking-tight",
                    class: if is_active { "text-green-600" } else { "text-gray-900" },
                    "{format_time(elapsed_seconds())}"
                }
                if is_active {
                    p { class: "mt-3 text-sm text-gray-500",
                        "Working on "
                        span { class: "font-medium text-gray-700",
                            "{selected_category().as_str()}"
                        }
                    }
                }
            }

            // Category selector
            div { class: "px-6 pb-6",
                p { class: "text-sm font-medium text-gray-700 mb-3",
                    "Select category:"
                }
                div { class: "inline-flex rounded-lg shadow-sm",
                    for (idx, category) in Category::all().iter().enumerate() {
                        {
                            let category = *category;
                            let is_selected = selected_category() == category;
                            let is_disabled = is_active && selected_category() != category;
                            let is_first = idx == 0;
                            let is_last = idx == 3;

                            let rounded = if is_first {
                                "rounded-s-lg"
                            } else if is_last {
                                "rounded-e-lg"
                            } else {
                                ""
                            };

                            let (bg_class, text_class) = match category {
                                Category::Sales => {
                                    if is_selected {
                                        ("bg-blue-600 border-blue-600", "text-white")
                                    } else {
                                        ("bg-white border-gray-200 hover:bg-blue-50", "text-gray-700 hover:text-blue-700")
                                    }
                                }
                                Category::Marketing => {
                                    if is_selected {
                                        ("bg-purple-600 border-purple-600", "text-white")
                                    } else {
                                        ("bg-white border-gray-200 hover:bg-purple-50", "text-gray-700 hover:text-purple-700")
                                    }
                                }
                                Category::Engineering => {
                                    if is_selected {
                                        ("bg-green-600 border-green-600", "text-white")
                                    } else {
                                        ("bg-white border-gray-200 hover:bg-green-50", "text-gray-700 hover:text-green-700")
                                    }
                                }
                                Category::Product => {
                                    if is_selected {
                                        ("bg-orange-500 border-orange-500", "text-white")
                                    } else {
                                        ("bg-white border-gray-200 hover:bg-orange-50", "text-gray-700 hover:text-orange-700")
                                    }
                                }
                            };

                            let opacity = if is_disabled { "opacity-40 cursor-not-allowed" } else { "cursor-pointer" };

                            rsx! {
                                button {
                                    r#type: "button",
                                    class: "px-4 py-2.5 text-sm font-medium border -ms-px first:ms-0 focus:z-10 focus:outline-none {rounded} {bg_class} {text_class} {opacity}",
                                    disabled: is_disabled,
                                    onclick: move |_| {
                                        if !is_active {
                                            selected_category.set(category);
                                        }
                                    },
                                    "{category.as_str()}"
                                }
                            }
                        }
                    }
                }
            }

            // Action button
            div { class: "px-6 pb-6",
                if is_active {
                    button {
                        r#type: "button",
                        class: "w-full px-5 py-3 text-base font-medium text-white bg-red-600 hover:bg-red-700 focus:ring-4 focus:ring-red-300 rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed",
                        disabled: is_loading(),
                        onclick: handle_stop,
                        div { class: "flex items-center justify-center gap-2",
                            svg { class: "w-5 h-5",
                                xmlns: "http://www.w3.org/2000/svg",
                                fill: "currentColor",
                                view_box: "0 0 24 24",
                                path {
                                    d: "M6 6h12v12H6z"
                                }
                            }
                            if is_loading() { "Stopping..." } else { "Stop Timer" }
                        }
                    }
                } else {
                    button {
                        r#type: "button",
                        class: "w-full px-5 py-3 text-base font-medium text-white bg-blue-600 hover:bg-blue-700 focus:ring-4 focus:ring-blue-300 rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed",
                        disabled: is_loading(),
                        onclick: handle_start,
                        div { class: "flex items-center justify-center gap-2",
                            svg { class: "w-5 h-5",
                                xmlns: "http://www.w3.org/2000/svg",
                                fill: "currentColor",
                                view_box: "0 0 24 24",
                                path {
                                    d: "M8 5v14l11-7z"
                                }
                            }
                            if is_loading() { "Starting..." } else { "Start Timer" }
                        }
                    }
                }
            }
        }
    }
}

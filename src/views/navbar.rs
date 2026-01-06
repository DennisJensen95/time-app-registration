use dioxus::prelude::*;
use crate::Route;

#[component]
pub fn Navbar() -> Element {
    rsx! {
        nav { class: "bg-white fixed w-full z-20 top-0 start-0 border-b border-gray-200",
            div { class: "max-w-screen-xl flex flex-wrap items-center justify-between mx-auto p-4",
                Link {
                    to: Route::Home {},
                    class: "flex items-center space-x-3",
                    // Clock icon
                    svg {
                        class: "w-8 h-8 text-blue-600",
                        xmlns: "http://www.w3.org/2000/svg",
                        fill: "none",
                        view_box: "0 0 24 24",
                        stroke_width: "2",
                        stroke: "currentColor",
                        path {
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            d: "M12 6v6h4.5m4.5 0a9 9 0 1 1-18 0 9 9 0 0 1 18 0Z"
                        }
                    }
                    span { class: "self-center text-2xl font-semibold whitespace-nowrap text-gray-900",
                        "TimeTracker"
                    }
                }
                div { class: "flex items-center space-x-3",
                    span { class: "text-sm text-gray-500",
                        "Track your daily work"
                    }
                }
            }
        }

        // Main content area with top padding for fixed navbar
        div { class: "bg-gray-50 min-h-screen pt-20",
            Outlet::<Route> {}
        }
    }
}

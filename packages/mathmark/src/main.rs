use dioxus::prelude::*;

#[path = "echo.rs"]
mod echo;
#[path = "hero.rs"]
mod hero;
#[path = "navbar.rs"]
mod navbar;
#[path = "views/mod.rs"]
pub mod views;

pub use echo::Echo;
pub use hero::Hero;
pub use navbar::Navbar;
use views::{Blog, Home};

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(AppNavbar)]
    #[route("/")]
    Home {},
    #[route("/blog/:id")]
    Blog { id: i32 },
}

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");

#[component]
pub fn App() -> Element {
    rsx! {
        // Global app resources
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }

        Router::<Route> {}
    }
}

/// A shared Router around the `Navbar` component.
#[component]
fn AppNavbar() -> Element {
    rsx! {
        Navbar {
            Link {
                to: Route::Home {},
                "Home"
            }
            Link {
                to: Route::Blog { id: 1 },
                "Blog"
            }
        }

        Outlet::<Route> {}
    }
}

#[allow(dead_code)]
fn main() {
    dioxus::launch(App);
}

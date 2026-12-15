use dioxus::prelude::*;

mod content;
mod icons;
mod pages;

use pages::{About, Cv, Home, NotFound, ProjectPage, Projects, Publications, Timeline};

pub const NAME: &str = "Ayush Chakraborty";
pub const FIELD: &str = "Assistive Technology";
/// One-line research headline shown under the name on the home page.
pub const ROLE: &str = "I build assistive technology that expands what people can do.";
pub const TAGLINE: &str = "Currently at Figure AI, previously Tesla. At Olin College of Engineering, I researched indoor navigation for people who are blind or visually impaired and real-time gesture recognition for augmented reality.";
pub const PHOTO: &str = "https://i.imgur.com/SknwsKO.jpg";
pub const EMAIL: &str = "achakraborty@alumni.olin.edu";
pub const GITHUB: &str = "https://github.com/ayushchakra";
pub const LINKEDIN: &str = "https://www.linkedin.com/in/ayushchakraborty/";
/// The CV embedded on /cv: the PDF built from `cv/main.tex` (LaTeX Workshop /
/// Tectonic). Rebuild and commit `cv/main.pdf` to update the site.
pub const CV_PDF: Asset = asset!("/cv/main.pdf");

const STYLE: Asset = asset!("/assets/main.css");

#[derive(Routable, Clone, PartialEq, Debug)]
#[rustfmt::skip]
pub enum Route {
    #[layout(Shell)]
        #[route("/")]
        Home {},
        #[route("/about")]
        About {},
        #[route("/timeline")]
        Timeline {},
        #[route("/publications")]
        Publications {},
        #[route("/projects")]
        Projects {},
        #[route("/projects/:slug")]
        ProjectPage { slug: String },
        #[route("/cv")]
        Cv {},
        #[route("/:..segments")]
        NotFound { segments: Vec<String> },
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "preconnect", href: "https://fonts.googleapis.com" }
        document::Link { rel: "preconnect", href: "https://fonts.gstatic.com", crossorigin: "anonymous" }
        document::Stylesheet {
            href: "https://fonts.googleapis.com/css2?family=DM+Sans:ital,opsz,wght@0,9..40,400;0,9..40,500;0,9..40,600;1,9..40,400&family=DM+Serif+Display:ital@0;1&display=swap",
        }
        document::Stylesheet { href: STYLE }
        Router::<Route> {}
    }
}

#[component]
fn Shell() -> Element {
    let route = use_route::<Route>();
    let mut menu_open = use_signal(|| false);

    // A new page should start at the top with the mobile menu closed,
    // like a normal page load would.
    use_effect(use_reactive((&route,), move |(_,)| {
        menu_open.set(false);
        document::eval("window.scrollTo(0, 0)");
    }));

    let nav_items = [
        (Route::Home {}, "Home"),
        (Route::About {}, "About me"),
        (Route::Timeline {}, "Timeline"),
        (Route::Publications {}, "Publications"),
        (Route::Projects {}, "Projects"),
    ];
    let nav_class = |target: &Route| {
        let active = match (target, &route) {
            (Route::Projects {}, Route::ProjectPage { .. }) => true,
            _ => *target == route,
        };
        if active { "nav-link active" } else { "nav-link" }
    };

    rsx! {
        header { class: "site-header",
            div { class: "container header-inner",
                Link { to: Route::Home {}, class: "brand", "{NAME}" }
                button {
                    class: if menu_open() { "menu-toggle open" } else { "menu-toggle" },
                    aria_label: "Toggle navigation",
                    aria_expanded: "{menu_open}",
                    onclick: move |_| menu_open.toggle(),
                    span {}
                }
                nav { class: if menu_open() { "nav open" } else { "nav" },
                    for (target, label) in nav_items {
                        Link { key: "{label}", class: nav_class(&target), to: target.clone(), "{label}" }
                    }
                }
            }
        }
        main { class: "site-main", Outlet::<Route> {} }
        footer { class: "site-footer",
            div { class: "container footer-inner",
                span { "© {NAME}" }
                div { class: "footer-links",
                    icons::SocialIcons { class: "footer-icon" }
                    Link { to: Route::Cv {}, "CV" }
                }
                span { class: "built-with",
                    "Built with "
                    a { href: "https://dioxuslabs.com", target: "_blank", rel: "noopener", "Dioxus" }
                }
            }
        }
    }
}

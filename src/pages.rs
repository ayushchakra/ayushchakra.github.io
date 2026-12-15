use dioxus::prelude::*;

use crate::content::{self, ABOUT_HTML, PUBLICATIONS_HTML, Project, TIMELINE};
use crate::icons::SocialIcons;
use crate::{CV_PDF, EMAIL, FIELD, NAME, PHOTO, ROLE, Route, TAGLINE};

#[component]
pub fn Home() -> Element {
    rsx! {
        document::Title { "{NAME}" }
        section { class: "hero home-hero container",
            div { class: "hero-text",
                p { class: "eyebrow", "{FIELD}" }
                h1 { class: "hero-title", "{NAME}" }
                p { class: "hero-role", "{ROLE}" }
                p { class: "hero-lede", "{TAGLINE}" }
                div { class: "hero-actions",
                    Link { to: Route::Cv {}, class: "button primary", "CV" }
                    SocialIcons { class: "button icon-button" }
                }
            }
            div { class: "hero-photo",
                img { src: PHOTO, alt: "Portrait of {NAME}", referrerpolicy: "no-referrer" }
            }
        }
    }
}

#[component]
pub fn Timeline() -> Element {
    rsx! {
        document::Title { "Timeline · {NAME}" }
        section { class: "container page-head",
            p { class: "eyebrow", "Experience" }
            h1 { "Timeline" }
            p { class: "page-lede",
                "Where I've studied, researched, and worked, most recent first."
            }
        }
        section { class: "container section",
            ol { class: "timeline",
                for entry in TIMELINE.iter() {
                    li { key: "{entry.title}", class: "tl-item",
                        div { class: "tl-text",
                            if !entry.period.is_empty() {
                                p { class: "eyebrow tl-period", "{entry.period}" }
                            }
                            h2 { "{entry.title}" }
                            if !entry.org.is_empty() {
                                p { class: "tl-org", "{entry.org}" }
                            }
                            div { class: "prose", dangerous_inner_html: entry.body_html }
                            if let Some(link) = entry.link {
                                if link.starts_with('/') {
                                    a { class: "more-link", href: link, "Read more →" }
                                } else {
                                    a { class: "more-link", href: link, target: "_blank", rel: "noopener", "Read more →" }
                                }
                            }
                        }
                        if let Some(src) = entry.image {
                            img { class: "tl-image", src, alt: "", loading: "lazy", referrerpolicy: "no-referrer" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Publications() -> Element {
    rsx! {
        document::Title { "Publications · {NAME}" }
        section { class: "container page-head",
            p { class: "eyebrow", "Research" }
            h1 { "Publications" }
            if PUBLICATIONS_HTML.is_empty() {
                p { class: "page-lede", "Publications and presentations are coming soon." }
            }
        }
        if !PUBLICATIONS_HTML.is_empty() {
            section { class: "container section",
                div { class: "prose publications", dangerous_inner_html: PUBLICATIONS_HTML }
            }
        }
    }
}

#[component]
pub fn Projects() -> Element {
    let groups = content::grouped();
    let count: usize = groups.iter().map(|(_, items)| items.len()).sum();
    rsx! {
        document::Title { "Projects · {NAME}" }
        section { class: "container page-head",
            p { class: "eyebrow", "{count} projects" }
            h1 { "Projects" }
            p { class: "page-lede",
                "Research, coursework, and team projects, grouped by area and sorted newest first."
            }
            nav { class: "domain-index",
                for (domain, items) in groups.iter() {
                    a { key: "{domain}", href: "#{anchor(domain)}",
                        "{domain}"
                        span { class: "domain-count", "{items.len()}" }
                    }
                }
            }
        }
        for (domain, items) in groups {
            section { key: "{domain}", id: anchor(domain), class: "container section domain-section",
                div { class: "section-head",
                    h2 { "{domain}" }
                }
                div { class: "project-grid",
                    for p in items {
                        ProjectCard { key: "{p.slug}", project: p }
                    }
                }
            }
        }
    }
}

/// URL fragment for a domain heading, e.g. "Assistive Technology" → "assistive-technology".
fn anchor(domain: &str) -> String {
    let mut out = String::new();
    for c in domain.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

#[component]
fn ProjectCard(project: &'static Project) -> Element {
    let p = project;
    rsx! {
        Link { to: Route::ProjectPage { slug: p.slug.to_string() }, class: "card",
            div { class: "card-media",
                if let Some(src) = p.image {
                    img { src, alt: "", loading: "lazy", referrerpolicy: "no-referrer" }
                } else {
                    span { class: "card-number", "{p.year}" }
                }
            }
            div { class: "card-body",
                if p.image.is_some() && !p.year.is_empty() {
                    p { class: "card-year", "{p.year}" }
                }
                h3 { "{p.name}" }
                p { "{p.description}" }
                Tools { tools: p.tools }
            }
        }
    }
}

#[component]
fn Tools(tools: &'static [&'static str]) -> Element {
    rsx! {
        if !tools.is_empty() {
            ul { class: "tools",
                for t in tools.iter() {
                    li { key: "{t}", "{t}" }
                }
            }
        }
    }
}

#[component]
pub fn ProjectPage(slug: String) -> Element {
    let Some(p) = content::find(&slug) else {
        return rsx! { Missing {} };
    };

    let listed = content::listed();
    let index = listed.iter().position(|q| q.slug == p.slug);
    let prev = index
        .and_then(|i| i.checked_sub(1))
        .and_then(|i| listed.get(i).copied());
    let next = index.and_then(|i| listed.get(i + 1).copied());

    rsx! {
        document::Title { "{p.name} · {NAME}" }
        article { class: "container article",
            Link { to: Route::Projects {}, class: "back-link", "← All projects" }
            header { class: "article-head",
                p { class: "eyebrow",
                    "{p.domain}"
                    if !p.year.is_empty() {
                        " · {p.year}"
                    }
                }
                h1 { "{p.name}" }
                if !p.description.is_empty() {
                    p { class: "page-lede", "{p.description}" }
                }
                Tools { tools: p.tools }
            }
            if let Some(src) = p.image {
                img { class: "article-cover", src, alt: "{p.name}", referrerpolicy: "no-referrer" }
            }
            div { class: "prose", dangerous_inner_html: p.body_html }
            if prev.is_some() || next.is_some() {
                nav { class: "pager",
                    if let Some(q) = prev {
                        Link { to: Route::ProjectPage { slug: q.slug.to_string() }, class: "pager-link",
                            span { class: "pager-label", "← Previous" }
                            span { "{q.name}" }
                        }
                    } else {
                        span {}
                    }
                    if let Some(q) = next {
                        Link { to: Route::ProjectPage { slug: q.slug.to_string() }, class: "pager-link next",
                            span { class: "pager-label", "Next →" }
                            span { "{q.name}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn About() -> Element {
    rsx! {
        document::Title { "About · {NAME}" }
        section { class: "container about",
            div { class: "about-photo",
                img { src: PHOTO, alt: "Portrait of {NAME}", referrerpolicy: "no-referrer" }
            }
            div {
                p { class: "eyebrow", "About" }
                h1 { "About me" }
                div { class: "prose", dangerous_inner_html: ABOUT_HTML }
                div { class: "hero-actions",
                    Link { to: Route::Cv {}, class: "button primary", "CV" }
                    a { class: "button ghost", href: "mailto:{EMAIL}", "{EMAIL}" }
                }
            }
        }
    }
}

#[component]
pub fn Cv() -> Element {
    rsx! {
        document::Title { "CV · {NAME}" }
        section { class: "container page-head",
            p { class: "eyebrow", "Curriculum Vitae" }
            h1 { "CV" }
            div { class: "hero-actions",
                a {
                    class: "button primary",
                    href: CV_PDF,
                    download: "Ayush_Chakraborty_CV.pdf",
                    "Download PDF"
                }
                a { class: "button ghost", href: CV_PDF, target: "_blank", rel: "noopener", "Open in new tab" }
            }
        }
        section { class: "container section cv-section",
            iframe { class: "cv-frame", src: "{CV_PDF}#view=FitH&navpanes=0", title: "CV of {NAME}" }
        }
    }
}

#[component]
pub fn NotFound(segments: Vec<String>) -> Element {
    rsx! { Missing {} }
}

#[component]
fn Missing() -> Element {
    rsx! {
        document::Title { "Not found · {NAME}" }
        section { class: "container page-head not-found",
            p { class: "eyebrow", "404" }
            h1 { "This page doesn't exist." }
            p { class: "page-lede", "It may have moved when the site was rebuilt." }
            div { class: "hero-actions",
                Link { to: Route::Home {}, class: "button primary", "Go home" }
                Link { to: Route::Projects {}, class: "button", "Browse projects" }
            }
        }
    }
}

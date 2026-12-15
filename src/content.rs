//! Site content, generated from `content/` by `build.rs`.

#[derive(PartialEq)]
pub struct Project {
    pub slug: &'static str,
    /// The `(N)` prefix from the file name; controls ordering.
    pub number: u32,
    pub name: &'static str,
    /// Which group the project appears under on the Projects page.
    pub domain: &'static str,
    /// Display label, e.g. "2022" or "2021–2024".
    pub year: &'static str,
    /// Latest year in `year`; projects are sorted newest first within a domain.
    pub year_key: u32,
    pub description: &'static str,
    pub image: Option<&'static str>,
    pub tools: &'static [&'static str],
    /// Shown in the project grid (has a description and isn't a draft).
    pub listed: bool,
    pub body_html: &'static str,
}


/// Order of domain groups on the Projects page. Domains not listed here
/// come after these, alphabetically.
pub const DOMAINS: &[&str] = &[
    "Assistive Technology",
    "Human–Computer Interaction",
    "Robotics & Embedded Systems",
    "Software",
];

/// Listed projects grouped by domain, each group sorted newest first.
pub fn grouped() -> Vec<(&'static str, Vec<&'static Project>)> {
    let mut domains: Vec<&'static str> = Vec::new();
    for p in PROJECTS.iter().filter(|p| p.listed) {
        if !domains.contains(&p.domain) {
            domains.push(p.domain);
        }
    }
    let rank = |d: &str| DOMAINS.iter().position(|x| *x == d).unwrap_or(usize::MAX);
    domains.sort_by(|a, b| rank(a).cmp(&rank(b)).then_with(|| a.cmp(b)));

    domains
        .into_iter()
        .map(|domain| {
            let mut items: Vec<_> = PROJECTS
                .iter()
                .filter(|p| p.listed && p.domain == domain)
                .collect();
            items.sort_by(|a, b| b.year_key.cmp(&a.year_key).then_with(|| a.name.cmp(b.name)));
            (domain, items)
        })
        .collect()
}

/// Listed projects in the order they appear on the Projects page.
pub fn listed() -> Vec<&'static Project> {
    grouped().into_iter().flat_map(|(_, items)| items).collect()
}

pub fn find(slug: &str) -> Option<&'static Project> {
    PROJECTS.iter().find(|p| p.slug == slug)
}

pub struct TimelineEntry {
    /// Free-form label, e.g. "Summer 2022" or "2021 – Present".
    pub period: &'static str,
    pub title: &'static str,
    /// Organization / role line shown under the title.
    pub org: &'static str,
    pub image: Option<&'static str>,
    /// Optional "Read more" link (internal path or URL).
    pub link: Option<&'static str>,
    pub body_html: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/content.rs"));

//! Compiles everything in `content/` into Rust data at build time.
//!
//! * `content/projects/(N) Title.md` — one file per project. `N` controls
//!   ordering and the URL slug is derived from the file name exactly like the old
//!   Jekyll site did (`/projects/1-invisible-map-benchmarking`).
//!   Front matter: `name`, `domain`, `year` (e.g. `2022` or `2021–2024`),
//!   `description`, `image`, `tools: [A, B]`, `draft: true`.
//!   Projects with an empty `description` (or `draft: true`) still get a page but
//!   are hidden from the project grid.
//! * `content/timeline/(N) Title.md` — one file per timeline entry. Number them
//!   chronologically (oldest = 1); the page shows the highest `N` (most recent) first. Front matter: `period`, `title`, `org`, `image`, `link`, `draft: true`.
//! * `content/about.md`, `content/publications.md` — page bodies.
//!
//! Files without front matter are ignored.

use std::{collections::HashMap, env, fmt::Write as _, fs, path::Path};

use pulldown_cmark::{Options, Parser, html};

/// One markdown file with front matter.
struct Doc {
    stem: String,
    order: u32,
    meta: HashMap<String, String>,
    body_html: String,
}

impl Doc {
    fn get(&self, key: &str) -> &str {
        self.meta.get(key).map_or("", String::as_str)
    }

    fn opt(&self, key: &str) -> Option<&str> {
        Some(self.get(key)).filter(|v| !v.is_empty())
    }

    fn is_draft(&self) -> bool {
        self.get("draft") == "true"
    }
}

fn main() {
    println!("cargo:rerun-if-changed=content");
    let mut out = String::new();

    out.push_str("pub static PROJECTS: &[Project] = &[\n");
    for d in load_dir("content/projects") {
        let tools: Vec<&str> = d
            .get("tools")
            .trim_start_matches('[')
            .trim_end_matches(']')
            .split(',')
            .map(|t| unquote(t.trim()))
            .filter(|t| !t.is_empty())
            .collect();
        let description = d.get("description");
        writeln!(
            out,
            "    Project {{ slug: {:?}, number: {}, name: {:?}, domain: {:?}, year: {:?}, year_key: {}, description: {:?}, image: {:?}, tools: &{:?}, listed: {}, body_html: {:?} }},",
            slugify(&d.stem),
            d.order,
            d.opt("name").unwrap_or(&d.stem),
            d.opt("domain").unwrap_or("Other"),
            d.get("year"),
            latest_year(d.get("year")),
            description,
            d.opt("image"),
            tools,
            !description.is_empty() && !d.is_draft(),
            d.body_html,
        )
        .unwrap();
    }
    out.push_str("];\n");

    out.push_str("pub static TIMELINE: &[TimelineEntry] = &[\n");
    // Most recent (highest N) first.
    for d in load_dir("content/timeline").iter().rev().filter(|d| !d.is_draft()) {
        writeln!(
            out,
            "    TimelineEntry {{ period: {:?}, title: {:?}, org: {:?}, image: {:?}, link: {:?}, body_html: {:?} }},",
            d.get("period"),
            d.opt("title").unwrap_or(&d.stem),
            d.get("org"),
            d.opt("image"),
            d.opt("link"),
            d.body_html,
        )
        .unwrap();
    }
    out.push_str("];\n");

    for (name, file) in [
        ("ABOUT_HTML", "content/about.md"),
        ("PUBLICATIONS_HTML", "content/publications.md"),
    ] {
        let src = fs::read_to_string(file).unwrap_or_default();
        writeln!(out, "pub static {name}: &str = {:?};", render_markdown(&src)).unwrap();
    }

    let dest = Path::new(&env::var("OUT_DIR").unwrap()).join("content.rs");
    fs::write(dest, out).unwrap();
}

fn load_dir(dir: &str) -> Vec<Doc> {
    let Ok(read) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut docs: Vec<Doc> = read
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "md"))
        .filter_map(|path| {
            let raw = fs::read_to_string(&path).ok()?;
            let (front, body) = split_front_matter(&raw)?;
            let stem = path.file_stem()?.to_string_lossy().into_owned();
            let meta = front
                .lines()
                .filter_map(|line| line.split_once(':'))
                .map(|(k, v)| (k.trim().to_string(), unquote(v.trim()).to_string()))
                .collect();
            Some(Doc {
                order: leading_number(&stem).unwrap_or(u32::MAX),
                stem,
                meta,
                body_html: render_markdown(strip_leading_h1(body)),
            })
        })
        .collect();
    docs.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.stem.cmp(&b.stem)));
    docs
}

/// Returns `(front_matter, body)` if the file starts with a `---` block.
fn split_front_matter(raw: &str) -> Option<(&str, &str)> {
    let rest = raw.strip_prefix("---")?.trim_start_matches(['\r', '\n']);
    let end = rest.find("\n---")?;
    let body = rest[end + 4..]
        .trim_start_matches(|c| c != '\n')
        .trim_start_matches(['\r', '\n']);
    Some((&rest[..end], body))
}

/// The page header already shows the title, so drop a duplicate `# Title`.
fn strip_leading_h1(body: &str) -> &str {
    let trimmed = body.trim_start();
    if trimmed.starts_with("# ") {
        trimmed.split_once('\n').map_or("", |(_, rest)| rest)
    } else {
        body
    }
}

/// Renders markdown; returns an empty string if there's nothing visible
/// (e.g. a file that only holds HTML comments).
fn render_markdown(src: &str) -> String {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_FOOTNOTES);
    opts.insert(Options::ENABLE_SMART_PUNCTUATION);
    let mut html_out = String::new();
    html::push_html(&mut html_out, Parser::new_ext(src, opts));
    if strip_comments(&html_out).trim().is_empty() {
        return String::new();
    }
    html_out
        .replace(
            "<a href=\"http",
            "<a target=\"_blank\" rel=\"noopener\" href=\"http",
        )
        .replace(
            "<img src=",
            "<img loading=\"lazy\" referrerpolicy=\"no-referrer\" src=",
        )
}

fn strip_comments(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        rest = rest[start..]
            .find("-->")
            .map_or("", |end| &rest[start + end + 3..]);
    }
    out.push_str(rest);
    out
}

/// Mirrors Jekyll's default `slugify`.
fn slugify(s: &str) -> String {
    let mut slug = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
        } else if !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.trim_matches('-').to_string()
}

fn leading_number(s: &str) -> Option<u32> {
    let digits: String = s
        .trim_start_matches('(')
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().ok()
}

/// Sort key for a year label: the latest four-digit year in it (0 if none).
fn latest_year(label: &str) -> u32 {
    label
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| s.len() == 4)
        .filter_map(|s| s.parse().ok())
        .max()
        .unwrap_or(0)
}

fn unquote(s: &str) -> &str {
    s.trim_matches(|c| c == '"' || c == '\'')
}

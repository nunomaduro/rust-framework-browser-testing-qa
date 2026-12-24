//! The articles of every version of the docs, and the search over them.

use serde::Serialize;

/// The versions the docs cover, newest first.
pub const VERSIONS: [&str; 2] = ["2.1", "1.4"];

#[derive(Debug, Clone, Serialize)]
pub struct Article {
    pub version: &'static str,
    pub slug: &'static str,
    /// What the site's navigation calls the article, which can be shorter than its title.
    pub label: String,
    pub title: String,
    pub summary: String,
    /// Trusted HTML, written by hand or built from data.
    #[serde(skip)]
    pub body: String,
}

impl Article {
    /// The id and the HTML of each `<h2 id="...">` in the body, for the table of contents.
    pub fn sections(&self) -> Vec<(&str, &str)> {
        let mut sections = Vec::new();
        let mut rest = self.body.as_str();
        while let Some(start) = rest.find("<h2 id=\"") {
            rest = &rest[start + 8..];
            let Some((id, after)) = rest.split_once("\">") else {
                break;
            };
            let Some((heading, after)) = after.split_once("</h2>") else {
                break;
            };
            sections.push((id, heading));
            rest = after;
        }

        sections
    }

    /// The words of the body, as the search reads them.
    pub fn text(&self) -> String {
        text_of(&self.body)
    }
}

/// One article that a search found, with the matches marked.
#[derive(Debug)]
pub struct Hit<'a> {
    pub article: &'a Article,
    pub title: String,
    pub excerpt: String,
}

#[derive(Debug)]
pub struct Library(Vec<Article>);

impl Library {
    pub fn new(articles: Vec<Article>) -> Self {
        Self(articles)
    }

    pub fn of(&self, version: &str) -> impl Iterator<Item = &Article> {
        self.0.iter().filter(move |article| article.version == version)
    }

    pub fn find(&self, version: &str, slug: &str) -> Option<&Article> {
        self.of(version).find(|article| article.slug == slug)
    }

    /// The articles of a version whose title or text contains the query, titles first.
    pub fn search(&self, version: &str, query: &str) -> Vec<Hit<'_>> {
        let needle = fold(query);
        let mut hits: Vec<_> = self
            .of(version)
            .filter_map(|article| {
                let text = article.text();
                let in_title = position(&fold(&article.title), &needle);
                let in_text = position(&fold(&text), &needle);
                if in_title.is_none() && in_text.is_none() {
                    return None;
                }

                let excerpt = match in_text {
                    Some(at) => excerpt(&text, at, needle.len()),
                    None => article.summary.clone(),
                };

                Some((
                    in_title.is_none(),
                    Hit {
                        article,
                        title: highlight(&article.title, query),
                        excerpt: highlight(&excerpt, query),
                    },
                ))
            })
            .collect();
        hits.sort_by_key(|(without_title, _)| *without_title);

        hits.into_iter().map(|(_, hit)| hit).collect()
    }
}

/// Escape text for HTML that Rust builds.
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Escape the text, and wrap each match of the query in `<mark>`.
pub fn highlight(text: &str, query: &str) -> String {
    let characters: Vec<char> = text.chars().collect();
    let folded = fold(text);
    let needle = fold(query);
    let mut html = String::new();
    let mut from = 0;
    while let Some(at) = position(&folded[from..], &needle).map(|at| at + from) {
        html.push_str(&escape(&characters[from..at].iter().collect::<String>()));
        html.push_str("<mark>");
        html.push_str(&escape(&characters[at..at + needle.len()].iter().collect::<String>()));
        html.push_str("</mark>");
        from = at + needle.len();
    }
    html.push_str(&escape(&characters[from..].iter().collect::<String>()));

    html
}

/// One character for each of the text's, so that a position in the folded text is one in the text.
fn fold(text: &str) -> Vec<char> {
    text.chars()
        .map(|character| character.to_lowercase().next().unwrap_or(character))
        .collect()
}

fn position(haystack: &[char], needle: &[char]) -> Option<usize> {
    if needle.is_empty() {
        return None;
    }

    haystack.windows(needle.len()).position(|window| window == needle)
}

fn excerpt(text: &str, at: usize, length: usize) -> String {
    let characters: Vec<char> = text.chars().collect();
    let from = at.saturating_sub(40);
    let to = (at + length + 60).min(characters.len());
    let mut excerpt: String = characters[from..to].iter().collect();
    if from > 0 {
        excerpt.insert(0, '…');
    }
    if to < characters.len() {
        excerpt.push('…');
    }

    excerpt
}

/// Tags that sit inside a word or a sentence, so the text around them isn't split.
const INLINE: [&str; 16] = [
    "a", "abbr", "b", "code", "del", "dfn", "em", "i", "ins", "kbd", "mark", "q", "span", "strong", "sup", "wbr",
];

/// The text of some HTML: without tags, scripts, and styles, and with a space where a block ends.
fn text_of(html: &str) -> String {
    let mut text = String::new();
    let mut rest = html;
    while let Some(start) = rest.find('<') {
        text.push_str(&rest[..start]);
        let Some(end) = rest[start..].find('>') else { break };
        let tag = &rest[start + 1..start + end];
        rest = &rest[start + end + 1..];

        let name = tag
            .split(|character: char| !character.is_ascii_alphanumeric())
            .find(|part| !part.is_empty())
            .unwrap_or_default();
        if ["script", "style", "template"].contains(&name) && !tag.starts_with('/') {
            rest = rest.split_once(&format!("</{name}>")).map_or("", |(_, after)| after);
        }
        if !INLINE.contains(&name) {
            text.push(' ');
        }
    }
    text.push_str(rest);

    decode(&text).split_whitespace().collect::<Vec<_>>().join(" ")
}

fn decode(text: &str) -> String {
    let mut decoded = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        decoded.push_str(&rest[..start]);
        rest = &rest[start..];
        let Some(end) = rest.find(';').filter(|end| *end <= 20) else {
            decoded.push('&');
            rest = &rest[1..];
            continue;
        };
        let entity = &rest[1..end];
        let character = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "nbsp" | "thinsp" => Some(' '),
            "copy" => Some('©'),
            // Hints for the browser about where a line may break, which aren't part of a word.
            "shy" | "ZeroWidthSpace" | "lrm" | "rlm" => None,
            _ => match entity.strip_prefix("#x") {
                Some(hex) => u32::from_str_radix(hex, 16).ok().and_then(char::from_u32),
                None => entity
                    .strip_prefix('#')
                    .and_then(|number| number.parse().ok())
                    .and_then(char::from_u32),
            },
        };
        decoded.extend(character);
        rest = &rest[end + 1..];
    }
    decoded.push_str(rest);

    decoded
}

//! Extracts what we need from adventofcode.com pages.

use anyhow::Result;

/// The parts of a puzzle page we keep.
#[derive(Debug, PartialEq, Eq)]
pub struct Puzzle {
    /// `Title` from `--- Day 3: Title ---`.
    pub title: Option<String>,
    /// Text of the unlocked parts, as Markdown.
    pub markdown: String,
    /// Accepted answers shown on the page, in part order.
    pub answers: Vec<String>,
    /// The first code block of part 1, which is usually the example input.
    pub example: Option<String>,
}

impl Puzzle {
    pub fn parse(html: &str) -> Result<Self> {
        let articles: Vec<&str> =
            sections(html, "<article class=\"day-desc\">", "</article>").collect();
        let markdown = articles
            .iter()
            .map(|article| htmd::convert(*article))
            .collect::<Result<Vec<_>, _>>()?
            .join("\n\n");
        let title = sections(html, "<h2>--- Day ", " ---</h2>")
            .next()
            .and_then(|heading| heading.split_once(": "))
            .map(|(_, title)| decode_entities(title));
        let answers = sections(html, "Your puzzle answer was <code>", "</code>")
            .map(decode_entities)
            .collect();
        let example = articles
            .first()
            .and_then(|article| sections(article, "<pre><code>", "</code></pre>").next())
            .map(|code| decode_entities(&strip_tags(code)));
        Ok(Self {
            title,
            markdown,
            answers,
            example,
        })
    }
}

/// The plain text of a page's first `<article>`, which holds the server's reply.
pub fn message(html: &str) -> String {
    let article = sections(html, "<article>", "</article>")
        .next()
        .unwrap_or(html);
    let text = decode_entities(&strip_tags(article));
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The text between each `start` and the `end` that follows it.
fn sections<'a>(text: &'a str, start: &'a str, end: &'a str) -> impl Iterator<Item = &'a str> {
    text.split(start)
        .skip(1)
        .filter_map(move |rest| rest.split_once(end).map(|(inside, _)| inside))
}

fn strip_tags(html: &str) -> String {
    let mut text = String::with_capacity(html.len());
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => text.push(c),
            _ => {}
        }
    }
    text
}

fn decode_entities(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"<main>
<article class="day-desc"><h2>--- Day 3: Snow &amp; Ice ---</h2>
<p>For example:</p>
<pre><code>12&lt;3
<em>45</em>6
</code></pre>
<p>More text.</p><pre><code>not the example</code></pre>
</article>
<p>Your puzzle answer was <code>111</code>.</p>
<article class="day-desc"><h2 id="part2">--- Part Two ---</h2><p>Again.</p></article>
<p>Your puzzle answer was <code>222</code>.</p>
</main>"#;

    #[test]
    fn parses_puzzle_page() {
        let puzzle = Puzzle::parse(PAGE).unwrap();
        assert_eq!(puzzle.title.as_deref(), Some("Snow & Ice"));
        assert_eq!(puzzle.answers, ["111", "222"]);
        assert_eq!(puzzle.example.as_deref(), Some("12<3\n456\n"));
        assert!(puzzle.markdown.contains("--- Part Two ---"));
    }

    #[test]
    fn handles_locked_part_two() {
        let html = PAGE.split("<p>Your puzzle answer").next().unwrap();
        let puzzle = Puzzle::parse(html).unwrap();
        assert_eq!(puzzle.answers, Vec::<String>::new());
        assert!(!puzzle.markdown.contains("Part Two"));
    }

    #[test]
    fn extracts_message() {
        let html = "<main><article><p>That's <em>not</em> it.\n  Try again.</p></article></main>";
        assert_eq!(message(html), "That's not it. Try again.");
    }
}

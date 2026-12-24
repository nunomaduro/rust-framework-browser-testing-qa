//! The articles that ship with the docs. Some are HTML files written by hand, with the whitespace
//! an editor leaves between tags. The others are built here from data, with none.

use std::fmt::Write as _;

use crate::library::{Article, Library, escape};

pub fn shipped() -> Library {
    Library::new(vec![
        article(
            "2.1",
            "install",
            "Getting started",
            "Install the CLI, configure your project, and check your first flag in five minutes. You need Node 20, a Lantern account, and an API key that can read flags.",
            include_str!("../resources/articles/install.html").to_owned(),
        ),
        article(
            "2.1",
            "dashboards",
            "Dashboards & reports",
            "Charts of every rollout, your usage against your quota, and a weekly report.",
            include_str!("../resources/articles/dashboards.html").to_owned(),
        ),
        article(
            "2.1",
            "writing",
            "Writing style",
            "How we write these docs: spaces, line breaks, quotes, and callouts.",
            include_str!("../resources/articles/writing.html").to_owned(),
        ),
        article(
            "2.1",
            "localization",
            "Localization",
            "Names in any language, text that runs right to left, and emoji.",
            include_str!("../resources/articles/localization.html").to_owned(),
        ),
        article(
            "2.1",
            "glossary",
            "Glossary",
            "The words these docs use, from flag to kill switch.",
            glossary(),
        ),
        article(
            "2.1",
            "contact",
            "Support & contact",
            "Where our offices are, who answers, and how fast.",
            contact(),
        ),
        Article {
            label: "What's new?".to_owned(),
            ..article(
                "2.1",
                "whats-new",
                "What's new? 🎉",
                "Everything that changed in Lantern 2.1.",
                whats_new(),
            )
        },
        article(
            "2.1",
            "upgrading",
            "Upgrading to Lantern\u{a0}2.1",
            "Move a project from 1.4 without downtime.",
            upgrading(),
        ),
        article(
            "2.1",
            "changelog",
            "Changelog",
            "Every release since 1.0.",
            changelog(&[("2.1", 60), ("2.0", 90), ("1.4", 80), ("1.3", 70), ("1.0", 60)]),
        ),
        article(
            "1.4",
            "install",
            "Getting started",
            "Install the CLI and set up your project in ten minutes.",
            include_str!("../resources/articles/install-1.4.html").to_owned(),
        ),
        article(
            "1.4",
            "contact",
            "Support & contact",
            "Where our offices are, who answers, and how fast.",
            contact(),
        ),
        article(
            "1.4",
            "changelog",
            "Changelog",
            "Every release since 1.0.",
            changelog(&[("1.4", 80), ("1.3", 70), ("1.0", 60)]),
        ),
    ])
}

pub fn article(version: &'static str, slug: &'static str, title: &str, summary: &str, body: String) -> Article {
    Article {
        version,
        slug,
        label: title.to_owned(),
        title: title.to_owned(),
        summary: summary.to_owned(),
        body,
    }
}

const PEOPLE: [(&str, &str, &str, &str); 3] = [
    ("ada", "Ada Okafor", "Support lead", "ada@lantern.example"),
    ("lin", "Lin Zhao", "Billing", "lin@lantern.example"),
    ("tom", "Tomás Núñez", "Security", "tomas@lantern.example"),
];

/// The headquarters come from a template that an editor formatted. The rest is built without
/// whitespace, as the CMS stores it.
fn contact() -> String {
    let mut html = String::from(
        r#"<h2 id="offices">Offices</h2>
<address id="hq">
    Lantern Labs, Inc.<br>
    548 Market Street, Suite 21<br>
    San Francisco, CA 94104
</address>
"#,
    );
    html.push_str(r#"<address id="eu">Lantern Labs GmbH<br>Torstraße 49<br>10119 Berlin</address>"#);
    html.push_str(r#"<h2 id="people">People</h2><table id="team"><thead><tr><th>Name</th><th>Role</th><th>Email</th></tr></thead><tbody>"#);
    for (id, name, role, email) in PEOPLE {
        write!(html, r#"<tr data-test="person-{id}"><td>{name}</td><td>{role}</td><td><a href="mailto:{email}">{email}</a></td></tr>"#).expect("a string takes any text");
    }
    html.push_str("</tbody></table>");
    html.push_str(
        r#"<h2 id="hours">Hours</h2><ul id="opening"><li>Monday to Friday</li><li>09:00 to 18:00 CET</li></ul>"#,
    );
    html.push_str(r#"<div id="sla" class="cards"><div class="card"><div class="name">First answer</div><div class="value">4 hours</div></div><div class="card"><div class="name">Fix for an outage</div><div class="value">1 day</div></div></div>"#);
    html.push_str(
        r#"<h2 id="status-heading">Status</h2>
<div id="status" class="status loading"><span class="checking">Checking the API…</span><span class="result">All systems work.</span></div>
<p><button type="button" id="check-status">Check now</button></p>
<h2 id="write">Write to us</h2>
<form id="message-form" onsubmit="return false">
    <label>Your message <textarea id="message" name="message" rows="3" cols="40">Hello, I need help with</textarea></label>
    <label>Topic <select id="topic" name="topic"><option value="billing">Billing question</option><option value="outage" selected>Report an outage</option><option value="other">Something else</option></select></label>
    <label>Order of urgency <select id="urgency" name="urgency" size="3"><option>Whenever</option><option selected>This week</option><option>Right now</option></select></label>
    <label>Reply to <input id="reply-to" name="reply_to" type="email" value="you@company.example"></label>
    <input type="button" id="send" value="Send message">
</form>
"#,
    );

    html
}

const TERMS: [(&str, &str, &str); 4] = [
    ("flag", "Flag", "A named switch that turns a feature on or off."),
    ("segment", "Segment", "A group of users who share a trait."),
    ("rollout", "Rollout", "The share of users who get a flag."),
    (
        "kill-switch",
        "Kill switch",
        "A flag that turns a feature off for everyone at once.",
    ),
];

fn glossary() -> String {
    let mut html = String::from(
        r#"<p id="intro">A <span class="term" tabindex="0" data-test="tip-segment">segment<span role="tooltip">A group of users who share a trait.</span></span> gets a flag by its <span class="hint" data-test="hint-rollout" data-tip="The share of users who get a flag.">rollout</span>, and a <button type="button" class="link" popovertarget="definition" data-test="open-definition">kill switch</button> stops it. See the <abbr title="Software development kit">SDK</abbr> reference for more.</p>
<div popover id="definition">A flag that turns a feature off for everyone at once.</div>
<h2 id="terms">Terms</h2>
"#,
    );
    html.push_str(r#"<dl id="term-list">"#);
    for (id, term, meaning) in TERMS {
        write!(
            html,
            r#"<div class="entry" data-test="term-{id}"><dt><dfn>{term}</dfn></dt><dd>{meaning}</dd></div>"#
        )
        .expect("a string takes any text");
    }
    html.push_str("</dl>");
    html.push_str(r#"<template id="term-template"><div class="entry"><dt><dfn>New term</dfn></dt><dd>Its meaning goes here.</dd></div></template>"#);

    html
}

/// The headings are what the product team wrote, punctuation and all.
pub const HIGHLIGHTS: [(&str, &str, &str); 11] = [
    ("v2-1", "v2.1", "Lantern 2.1 is out today."),
    ("faster", "50% faster", "A flag check now takes half the time."),
    ("cpp-sdk", "C++ SDK", "Check flags from C++17 and newer."),
    ("ab-testing", "a/b testing", "Split a segment in two and compare."),
    ("faq", "FAQ (new)", "Twenty answers, in one place."),
    ("questions", "Q&A", "Ask the team anything, every Thursday."),
    ("tags", "#hashtag", "Tag a flag, and find it by its tag."),
    ("domains", "example.com", "Serve the snippet from your own domain."),
    ("intro", "Docs: Intro", "The docs have a new introduction."),
    ("next", "What's next?", "Scheduled rollouts, later this year."),
    ("install", "Step 1. Upgrade", "Run the upgrade command."),
];

fn whats_new() -> String {
    let mut html = String::new();
    for (id, heading, text) in HIGHLIGHTS {
        write!(
            html,
            r#"<h2 id="{id}">{}</h2><p data-test="about-{id}">{text}</p>"#,
            escape(heading)
        )
        .expect("a string takes any text");
    }

    html
}

fn upgrading() -> String {
    String::from(
        r#"<h2 id="before">Before you start</h2>
<p id="backup">Export your flags first. The export keeps every rule.</p>
<p id="window">The upgrade takes about a minute.</p>
<h2 id="after">Afterwards</h2>
<div id="notes"> <!-- No notes yet. --> </div>
<div id="warnings"><p hidden>The upgrade failed. Restore your export.</p></div>
<div id="summary-data"><script type="application/json">{"flags": 12, "segments": 3}</script></div>
<div id="pending"><span></span></div>
<div id="blank">&nbsp;&ZeroWidthSpace; </div>
<p class="tip" id="tip-only"></p>
<p id="done" class="steps-left"><span class="step">Export</span><span class="step">Upgrade</span><span class="step" hidden>Roll back</span></p>
"#,
    )
}

/// A long page: each minor version is a section, and each patch release a block in it.
fn changelog(minors: &[(&str, u32)]) -> String {
    const CHANGES: [&str; 6] = [
        "Fixed a rule that matched a segment twice when two of its traits were equal",
        "The CLI prints the reason when a key is rejected, and exits with the code 3",
        "Cut the memory that the rule cache takes for projects with many flags",
        "The dashboard keeps the filter you chose when you go back to the list of flags",
        "An export now holds the history of every flag, with who changed it and when",
        "Requests to the API retry with a longer pause after the third failure in a row",
    ];

    let mut html = String::new();
    for (minor, patches) in minors {
        write!(html, r#"<h2 id="v{}">Lantern {minor}</h2>"#, minor.replace('.', "-")).expect("a string takes any text");
        for patch in (0..*patches).rev() {
            write!(
                html,
                r#"<section class="release" data-test="release-{minor}.{patch}"><h3>{minor}.{patch}</h3><ul>"#
            )
            .expect("a string takes any text");
            for line in 0..4 {
                let change = CHANGES[((patch + line * 5) % 6) as usize];
                write!(
                    html,
                    "<li>{change} <span class=\"ref\">(#{})</span>.</li>",
                    1000 + patch * 7 + line
                )
                .expect("a string takes any text");
            }
            html.push_str("</ul></section>");
        }
    }
    html.push_str(r#"<p id="first-release">The first public release, on 4 March 2019.</p>"#);

    html
}

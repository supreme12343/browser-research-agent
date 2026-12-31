//! Research-task planner: std-only, offline, deterministic.
//! IMPORTANT: this does NO actual browsing and fetches nothing. It plans the
//! research — sub-questions, search queries, a source-evaluation rubric for
//! URLs/titles you supply, and a synthesis outline to fill in yourself.
//!
//! Usage: browser-research-agent "your question" ["Title | https://url" ...]

use std::env;

const STOPWORDS: &[&str] = &["the", "a", "an", "is", "are", "what", "how", "why", "when",
    "which", "does", "do", "of", "to", "in", "on", "for", "and", "or", "best", "should"];

fn keywords(question: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in question.to_lowercase().split(|c: char| !c.is_alphanumeric()) {
        if word.len() > 2 && !STOPWORDS.contains(&word) && !out.contains(&word.to_string()) {
            out.push(word.to_string());
        }
    }
    out
}

/// Decompose into standard research angles, specialised with the keywords.
fn decompose(question: &str) -> Vec<String> {
    let kw = keywords(question);
    let topic = if kw.is_empty() { question.to_string() } else { kw.join(" ") };
    vec![
        format!("Definitions & scope: what exactly does '{topic}' mean, and what is out of scope?"),
        format!("Current state: what is the latest evidence/data on {topic}?"),
        format!("Causes & mechanisms: why does {topic} behave this way?"),
        format!("Comparison: what are the main alternatives or opposing views on {topic}?"),
        format!("Costs, risks & limits: what can go wrong with {topic}?"),
        format!("Practical next step: what would a decision/action on {topic} require?"),
    ]
}

fn search_queries(question: &str) -> Vec<String> {
    let kw = keywords(question);
    let topic = kw.join(" ");
    let mut queries = vec![
        format!("{topic} overview"),
        format!("{topic} evidence study data"),
        format!("{topic} vs alternatives comparison"),
        format!("{topic} risks limitations criticism"),
        format!("{topic} site:gov OR site:edu"),
        format!("\"{topic}\" 2025 OR 2026"),
    ];
    if kw.len() >= 2 {
        queries.push(format!("{} {} explained", kw[0], kw[1]));
    }
    queries.dedup();
    queries
}

#[derive(Debug)]
struct SourceScore { title: String, url: String, score: i32, notes: Vec<String> }

/// Rubric (max ~100): domain authority, https, recency cue in title,
/// primary-source cues, and penalties for clickbait/unknown domains.
/// Purely heuristic on the strings supplied — nothing is fetched.
fn evaluate(title: &str, url: &str) -> SourceScore {
    let lower_url = url.to_lowercase();
    let lower_title = title.to_lowercase();
    let mut score = 40;
    let mut notes = Vec::new();

    let authority: &[(&str, i32, &str)] = &[
        (".gov", 25, "government domain"), (".edu", 22, "academic domain"),
        ("wikipedia.org", 12, "encyclopaedia: good start, check references"),
        ("arxiv.org", 20, "preprint server: primary but not peer-reviewed"),
        ("nature.com", 20, "peer-reviewed journal"), ("science.org", 20, "peer-reviewed journal"),
        ("github.com", 8, "code/docs: primary for software, check activity"),
        ("medium.com", -5, "self-published blog platform"),
        ("reddit.com", -10, "forum: anecdotal, verify elsewhere"),
        ("youtube.com", -8, "video: hard to verify/cite precisely"),
    ];
    let mut matched = false;
    for (needle, pts, note) in authority {
        if lower_url.contains(needle) { score += pts; notes.push(format!("{note} ({pts:+})")); matched = true; }
    }
    if !matched { notes.push("unrecognised domain: verify publisher yourself (+0)".into()); }

    if lower_url.starts_with("https://") { score += 5; notes.push("https (+5)".into()); }
    else { score -= 10; notes.push("not https (-10)".into()); }

    for year in ["2024", "2025", "2026"] {
        if lower_title.contains(year) || lower_url.contains(year) {
            score += 8; notes.push(format!("recent year cue {year} (+8)")); break;
        }
    }
    for cue in ["study", "report", "data", "documentation", "official", "review"] {
        if lower_title.contains(cue) {
            score += 5; notes.push(format!("primary/evidence cue '{cue}' (+5)")); break;
        }
    }
    for bait in ["shocking", "you won't believe", "secret", "!!!", "miracle", "guaranteed"] {
        if lower_title.contains(bait) {
            score -= 15; notes.push(format!("clickbait cue '{bait}' (-15)")); break;
        }
    }
    if title.trim().len() < 12 { score -= 5; notes.push("very short/vague title (-5)".into()); }
    SourceScore { title: title.to_string(), url: url.to_string(),
                  score: score.clamp(0, 100), notes }
}

fn grade(score: i32) -> &'static str {
    match score { 80..=100 => "A (trust, still cross-check)", 65..=79 => "B (usable)",
                  50..=64 => "C (use with corroboration)", _ => "D (weak: find better)" }
}

fn synthesis_outline(question: &str, sub_questions: &[String]) -> Vec<String> {
    let mut lines = vec![
        format!("Title: Research brief — {question}"),
        "1. Executive answer (3-5 lines, written last)".to_string(),
        "2. What I searched (queries + date) and what I excluded".to_string(),
    ];
    for (i, q) in sub_questions.iter().enumerate() {
        lines.push(format!("{}. {} [evidence: ___] [confidence: low/med/high]", i + 3, q));
    }
    lines.push(format!("{}. Disagreements between sources and how I resolved them",
                       sub_questions.len() + 3));
    lines.push(format!("{}. Recommendation / open questions", sub_questions.len() + 4));
    lines.push("Sources: list each with rubric grade; never cite a D-grade source alone.".into());
    lines
}

/// A concrete work plan: ordered steps with rough time budgets, so the
/// planner output is actionable rather than just a list of questions.
fn work_plan(sub_questions: &[String], source_count: usize) -> Vec<String> {
    let mut steps = vec![
        "Step 1 (5 min): skim one B-grade-or-better overview; note terms you don't know."
            .to_string(),
        format!("Step 2 ({} min): run the queries above; keep 2-3 sources per sub-question.",
                sub_questions.len() * 4),
        format!("Step 3 ({} min): score every candidate source with the rubric; \
                 discard D-grade unless it is the only primary source.",
                source_count.max(1) * 2),
        "Step 4 (15 min): fill the synthesis outline, one evidence bullet per claim."
            .to_string(),
        "Step 5 (10 min): write the executive answer last; list what remains uncertain."
            .to_string(),
        "Stop rule: if two independent A/B sources agree on a sub-question, move on."
            .to_string(),
    ];
    if sub_questions.len() > 6 {
        steps.push("Note: many sub-questions — consider splitting into two briefs.".into());
    }
    steps
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let question = args.first().cloned()
        .unwrap_or_else(|| "How effective are heat pumps in cold climates?".to_string());
    let supplied: Vec<String> = args.iter().skip(1).cloned().collect();
    let sources: Vec<(String, String)> = if supplied.is_empty() {
        vec![
            ("Heat pump performance study 2025".into(), "https://www.energy.gov/heat-pumps".into()),
            ("Shocking secret heat pump trick!!!".into(), "http://random-blog.example/heat".into()),
            ("Heat pump".into(), "https://en.wikipedia.org/wiki/Heat_pump".into()),
        ]
    } else {
        supplied.iter().map(|s| match s.split_once('|') {
            Some((t, u)) => (t.trim().to_string(), u.trim().to_string()),
            None => (s.clone(), String::new()),
        }).collect()
    };

    println!("== Research planner (NO actual browsing — planning only) ==");
    println!("Question: {question}");
    println!("Keywords: {}", keywords(&question).join(", "));

    let subs = decompose(&question);
    println!("\nSub-questions:");
    for (i, q) in subs.iter().enumerate() { println!("  {}. {q}", i + 1); }

    println!("\nSuggested search queries (run these in a real browser yourself):");
    for q in search_queries(&question) { println!("  - {q}"); }

    println!("\nSource evaluation rubric (heuristic, from title/URL strings only):");
    let mut scored: Vec<SourceScore> =
        sources.iter().map(|(t, u)| evaluate(t, u)).collect();
    scored.sort_by(|a, b| b.score.cmp(&a.score));
    for s in &scored {
        println!("  [{:>3}/100 {}] {}", s.score, grade(s.score), s.title);
        println!("        {}", s.url);
        for n in &s.notes { println!("        - {n}"); }
    }

    println!("\nSynthesis outline:");
    for line in synthesis_outline(&question, &subs) { println!("  {line}"); }
    println!("\nWork plan:");
    for step in work_plan(&subs, scored.len()) { println!("  {step}"); }
    println!("\nReminder: nothing was fetched or verified; grades are planning aids only.");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keywords_drop_stopwords() {
        assert_eq!(keywords("What is the best heat pump?"), vec!["heat", "pump"]);
        assert_eq!(decompose("heat pumps").len(), 6);
        assert!(search_queries("heat pumps cold").iter().any(|q| q.contains("site:gov")));
    }
    #[test]
    fn rubric_rewards_authority_penalises_clickbait() {
        let good = evaluate("Official heat pump study 2025", "https://www.energy.gov/x");
        let bad = evaluate("Shocking secret trick!!!", "http://blog.example/x");
        assert!(good.score > bad.score);
        assert!(good.score >= 65);
        assert!(bad.score < 50);
    }
}

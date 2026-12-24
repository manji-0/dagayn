use std::collections::HashMap;
use std::sync::LazyLock;

use dagayn_graph::GraphNode;
use regex::Regex;

static CAMEL_CASE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([a-z])([A-Z])").expect("valid camelCase regex"));
static WORD_SEPARATORS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[_\-.\s]+").expect("valid split regex"));
static NOT_SLUG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[^a-z0-9]+").expect("valid slug regex"));

const COMMON_WORDS: &[&str] = &[
    "get", "set", "self", "init", "new", "create", "update", "delete", "add", "remove", "make",
    "build", "from", "to", "for", "with", "the", "and", "test", "main", "run", "do", "is", "has",
    "on", "of", "in", "at", "by", "my", "this", "that", "all", "none",
];

pub(crate) fn generate_community_name(members: &[&GraphNode]) -> String {
    if members.is_empty() {
        return "empty".to_string();
    }

    let prefix = extract_file_prefix(members);

    let class_names: Vec<&str> = members
        .iter()
        .filter(|node| node.kind == "Class")
        .map(|node| node.name.as_str())
        .collect();
    if !class_names.is_empty() {
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for name in class_names {
            *counts.entry(name).or_default() += 1;
        }
        if let Some((top_class, top_count)) = most_common(counts)
            && top_count > members.len() * 40 / 100
        {
            if prefix.is_empty() {
                return to_slug(top_class);
            }
            return format!("{}-{}", prefix, to_slug(top_class));
        }
    }

    let keywords = extract_keywords(members);
    let keyword = keywords.first().map(String::as_str).unwrap_or("");

    if !prefix.is_empty() && !keyword.is_empty() {
        format!("{prefix}-{keyword}")
    } else if !prefix.is_empty() {
        prefix
    } else if !keyword.is_empty() {
        keyword.to_string()
    } else {
        "cluster".to_string()
    }
}

/// The directory most members are in, or the file stem for files at the root.
fn extract_file_prefix(members: &[&GraphNode]) -> String {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for node in members {
        let mut segments = node.file_path.rsplit(['/', '\\']);
        let file = segments.next().unwrap_or_default();
        let part = segments
            .next()
            .unwrap_or_else(|| file.rsplit_once('.').map_or("", |(stem, _)| stem));
        *counts.entry(part).or_default() += 1;
    }
    most_common(counts)
        .map(|(part, _)| to_slug(part))
        .unwrap_or_default()
}

/// The most common non-empty language, ties going to the smallest name.
pub(crate) fn dominant_language(members: &[&GraphNode]) -> String {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for node in members {
        if !node.language.is_empty() {
            *counts.entry(node.language.as_str()).or_default() += 1;
        }
    }
    most_common(counts)
        .map(|(language, _)| language.to_string())
        .unwrap_or_default()
}

/// The highest count, ties broken by the smallest key: HashMap iteration
/// order would otherwise pick a different name for the same members per run.
fn most_common<K: Ord>(counts: HashMap<K, usize>) -> Option<(K, usize)> {
    counts
        .into_iter()
        .max_by(|left, right| left.1.cmp(&right.1).then_with(|| right.0.cmp(&left.0)))
}

fn extract_keywords(members: &[&GraphNode]) -> Vec<String> {
    let mut word_counts: HashMap<String, usize> = HashMap::new();
    for node in members {
        if matches!(node.kind.as_str(), "Function" | "Class" | "Test" | "Type") {
            for word in split_name(&node.name) {
                let lower = word.to_lowercase();
                if !COMMON_WORDS.contains(&lower.as_str()) && lower.chars().count() > 1 {
                    *word_counts.entry(lower).or_default() += 1;
                }
            }
        }
    }

    let mut ranked: Vec<(String, usize)> = word_counts.into_iter().collect();
    ranked.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    ranked.into_iter().take(5).map(|(word, _)| word).collect()
}

fn split_name(name: &str) -> Vec<String> {
    let camel = CAMEL_CASE.replace_all(name, "${1}_${2}");
    WORD_SEPARATORS
        .split(&camel)
        .filter(|part| !part.is_empty())
        .map(str::to_string)
        .collect()
}

fn to_slug(value: &str) -> String {
    NOT_SLUG
        .replace_all(&value.to_lowercase(), "-")
        .trim_matches('-')
        .chars()
        .take(30)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::split_name;

    #[test]
    fn a_camel_case_name_splits_into_whole_words() {
        assert_eq!(split_name("getUserName"), ["get", "User", "Name"]);
        assert_eq!(
            split_name("parse_file.nowTwice"),
            ["parse", "file", "now", "Twice"]
        );
    }
}

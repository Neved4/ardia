use super::DESCRIBED;

pub(super) fn listed(words: &[String]) -> String {
    match words.split_last() {
        None => String::new(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} or {last}", rest.join(", ")),
    }
}

pub(super) fn described(key: &str) -> &'static str {
    DESCRIBED
        .iter()
        .find(|(k, _)| *k == key)
        .map_or("has the wrong shape", |(_, d)| d)
}

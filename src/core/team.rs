//! Mitarbeiter des Senders (von `team.php` der Webseite) und ihre Sendungen.
use serde::Deserialize;

#[derive(Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct Member {
    pub name: String,
    pub role: String,
    /// Adresse des Profilbilds, leer = keins
    pub image: String,
}

#[derive(Deserialize)]
struct Answer {
    team: Vec<Member>,
}

pub fn parse(json: &[u8]) -> Option<Vec<Member>> {
    let mut team = serde_json::from_slice::<Answer>(json).ok()?.team;
    team.retain(|m| !m.name.trim().is_empty());
    team.truncate(60);
    Some(team)
}

/// „Kim & Alex“ sind zwei Personen.
pub fn names(host: &str) -> Vec<String> {
    host.replace(" und ", "&")
        .split(['&', ',', '/', '+'])
        .map(|n| n.trim().to_string())
        .filter(|n| !n.is_empty())
        .collect()
}

/// Stumm ist eine Sendung erst, wenn alle, die sie moderieren, abgewählt sind.
pub fn wanted(muted: &[String], host: &str) -> bool {
    let names = names(host);
    names.is_empty() || names.iter().any(|n| !muted.iter().any(|m| m.eq_ignore_ascii_case(n)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_team_and_filters_by_person() {
        let team = parse(br#"{"team":[{"name":"Kim","role":"DJ"},{"name":" "}]}"#).unwrap();
        assert_eq!(team.len(), 1);
        let muted = vec!["kim".to_string()];
        assert!(!wanted(&muted, "Kim"));
        assert!(wanted(&muted, "Kim & Alex"));
        assert!(wanted(&muted, ""));
    }
}

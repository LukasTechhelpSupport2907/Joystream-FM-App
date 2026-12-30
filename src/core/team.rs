//! Mitarbeiter des Senders (aus dem Panel) und ihre Sendungen.
use serde::Deserialize;

pub const PANEL: &str = "https://panel.joystream-fm.de";

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Member {
    pub name: String,
    pub role: String,
    pub bio: String,
    /// Adresse des Profilbilds, leer = keins
    pub image: String,
}

#[derive(Deserialize)]
struct List {
    members: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    id: serde_json::Value,
    name: String,
}

#[derive(Deserialize)]
struct Detail {
    member: Fields,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Fields {
    role: Option<String>,
    bio: Option<String>,
    avatar: Option<String>,
}

/// Übersicht: Nummer und Name je Person.
pub fn parse_list(json: &[u8]) -> Option<Vec<(String, String)>> {
    let list = serde_json::from_slice::<List>(json).ok()?.members;
    Some(
        list.into_iter()
            .filter(|e| !e.name.trim().is_empty())
            .take(60)
            .map(|e| {
                let id = e.id.as_str().map(str::to_string).unwrap_or_else(|| e.id.to_string());
                (id.chars().filter(char::is_ascii_alphanumeric).collect(), e.name.trim().to_string())
            })
            .collect(),
    )
}

/// Einzelabfrage; fehlt etwas oder ist sie nicht lesbar, bleibt das Feld leer.
pub fn member(name: String, json: &[u8], base: &str) -> Member {
    let f = serde_json::from_slice::<Detail>(json).map(|d| d.member).unwrap_or_default();
    let text = |v: Option<String>| v.unwrap_or_default().trim().to_string();
    Member { name, role: text(f.role), bio: text(f.bio), image: image_url(base, &text(f.avatar)) }
}

fn image_url(base: &str, path: &str) -> String {
    if path.is_empty() || path.starts_with("//") {
        String::new()
    } else if path.contains("://") {
        if path.starts_with("https://") || (base.starts_with("http://127.") && path.starts_with("http://127.")) { path.to_string() } else { String::new() }
    } else {
        format!("{}/{}", base.trim_end_matches('/'), path.trim_start_matches(['.', '/']))
    }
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
    fn reads_team_from_panel() {
        let list = parse_list(br#"{"ok":true,"members":[{"id":1,"name":"Kim"},{"id":2,"name":" "}]}"#).unwrap();
        assert_eq!(list, vec![("1".to_string(), "Kim".to_string())]);
        let m = member("Kim".into(), br#"{"ok":true,"member":{"role":"DJ","bio":null,"avatar":"../uploads/k.png"}}"#, PANEL);
        assert_eq!((m.role.as_str(), m.image.as_str()), ("DJ", "https://panel.joystream-fm.de/uploads/k.png"));
        assert_eq!(member("A".into(), br#"{"member":{"avatar":"javascript://x"}}"#, PANEL).image, "");
        assert_eq!(member("A".into(), b"kaputt", PANEL), Member { name: "A".into(), ..Default::default() });
    }

    #[test]
    fn filters_by_person() {
        let muted = vec!["kim".to_string()];
        assert!(!wanted(&muted, "Kim"));
        assert!(wanted(&muted, "Kim & Alex"));
        assert!(wanted(&muted, ""));
    }
}

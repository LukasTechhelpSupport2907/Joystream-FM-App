//! Antwort von panel.joystream-fm.de/api/tracklist.php: eine Liste aus Interpret und Titel.
use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    pub artist: String,
    pub title: String,
    pub time: String,
}

fn text(v: &Value, key: &str) -> String {
    let raw = match &v[key] {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    };
    raw.replace("&#39;", "'").replace("&#039;", "'").replace("&quot;", "\"").replace("&amp;", "&").trim().to_string()
}

pub fn tracks(json: &[u8]) -> Option<Vec<Track>> {
    let v: Value = serde_json::from_slice(json).ok()?;
    Some(
        v.as_array()?
            .iter()
            .map(|t| Track { artist: text(t, "artist"), title: text(t, "title"), time: text(t, "time") })
            .filter(|t| !t.title.is_empty())
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_tracklist_without_time() {
        let t = tracks(br#"[{"artist":"Limp Bizkit","title":"Behind Blue Eyes"},{"artist":"x","title":""}]"#).unwrap();
        assert_eq!((t.len(), t[0].artist.as_str(), t[0].time.as_str()), (1, "Limp Bizkit", ""));
        assert!(tracks(b"<html>Fehler</html>").is_none());
    }
}

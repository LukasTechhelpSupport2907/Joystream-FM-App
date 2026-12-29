//! Titelbilder. Der Sender liefert keine, deshalb wird die offene Suche von
//! Apple (iTunes) mit Interpret und Titel gefragt. Abschaltbar in den Optionen.

/// Entfernt Zusätze wie „(Radio Edit)“, die die Suche stören.
pub fn clean(song: &str) -> String {
    let mut out = String::new();
    let mut depth = 0u32;
    for c in song.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out.replace(" - ", " ").split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn search_url(song: &str) -> Option<String> {
    let term = clean(song);
    // Ohne „Interpret - Titel“ (Ansagen, Sendungsnamen) wird nicht gesucht
    if !song.contains(" - ") || term.is_empty() {
        return None;
    }
    let encoded: String = term
        .bytes()
        .map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect();
    Some(format!("https://itunes.apple.com/search?media=music&entity=song&limit=5&country=DE&term={encoded}"))
}

fn letters(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Bildadresse aus der Antwort. Nur wenn auch der Interpret passt, sonst lieber keins.
pub fn pick(json: &[u8], song: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_slice(json).ok()?;
    let wanted = letters(song.split_once(" - ")?.0);
    v["results"].as_array()?.iter().find_map(|r| {
        let artist = letters(r["artistName"].as_str()?);
        if artist.is_empty() || !(wanted.contains(&artist) || artist.contains(&wanted)) {
            return None;
        }
        let url = r["artworkUrl100"].as_str()?.replace("100x100", "600x600");
        url.starts_with("https://").then_some(url)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn searches_artist_and_title_and_checks_the_artist() {
        assert_eq!(clean("A-ha - Take On Me (2017 Remaster) [HD]"), "A-ha Take On Me");
        assert!(search_url("Abendsendung").is_none());
        assert!(search_url("Die Ärzte - Junge").unwrap().ends_with("term=Die%20%C3%84rzte%20Junge"));
        let json = br#"{"results":[
            {"artistName":"Fremd","artworkUrl100":"https://x/f/100x100bb.jpg"},
            {"artistName":"A-ha","artworkUrl100":"https://x/a/100x100bb.jpg"}]}"#;
        assert_eq!(pick(json, "A-ha - Take On Me").unwrap(), "https://x/a/600x600bb.jpg");
        assert!(pick(json, "Queen - Radio Ga Ga").is_none());
        assert!(pick(b"<html>", "A - B").is_none());
    }
}

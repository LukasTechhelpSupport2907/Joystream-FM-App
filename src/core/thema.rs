//! Welches Thema gerade gilt: Anlass vor Jahreszeit (wie `thema.php` auf der Webseite).
use chrono::{Datelike, NaiveDate};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Effekt {
    Schnee,
    Konfetti,
    Blueten,
    Blaetter,
    Herzen,
    Ballons,
    Fledermaeuse,
    Funken,
    Feuerwerk,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thema {
    pub key: &'static str,
    pub titel: &'static str,
    pub text: &'static str,
    pub effekt: Effekt,
    /// Spruch des Senders, passend zum Anlass
    pub spruch: &'static str,
}

const fn t(key: &'static str, titel: &'static str, text: &'static str, effekt: Effekt, spruch: &'static str) -> Thema {
    Thema { key, titel, text, effekt, spruch }
}

pub const THEMEN: [Thema; 11] = [
    t("geburtstag", "Wir haben Geburtstag!", "Den ganzen Juli feiern wir mit euch.", Effekt::Ballons, "Schalt ein, feier mit uns Geburtstag!"),
    t("silvester", "Guten Rutsch!", "Die Musik zum Jahreswechsel läuft bei uns.", Effekt::Feuerwerk, "Schalt ein, bring Joy ins neue Jahr!"),
    t("valentinstag", "Schönen Valentinstag", "Grüß deine Lieblingsmenschen.", Effekt::Herzen, "Schalt ein, bring Joy in dein Herz!"),
    t("karneval", "Alaaf und Helau!", "Die fünfte Jahreszeit auf Joystream FM.", Effekt::Konfetti, "Schalt ein, bring Joy in deine fünfte Jahreszeit!"),
    t("ostern", "Frohe Ostern", "Gute Musik zum Eiersuchen.", Effekt::Blueten, "Schalt ein, bring Joy in dein Osternest!"),
    t("halloween", "Happy Halloween", "Schaurig gute Musik die ganze Nacht.", Effekt::Fledermaeuse, "Schalt ein, bring Joy in deine Gruselnacht!"),
    t("weihnachten", "Frohe Weihnachten", "Die Musik für gemütliche Abende.", Effekt::Schnee, "Schalt ein, bring Joy in deine Weihnacht!"),
    t("winter", "Warm durch den Winter", "Gute Musik gegen die Kälte.", Effekt::Schnee, "Schalt ein, bring Joy in deinen Wintertag!"),
    t("fruehling", "Hallo Frühling", "Frische Musik für helle Tage.", Effekt::Blueten, "Schalt ein, bring Joy in deinen Frühling!"),
    t("sommer", "Sommer mit Joystream", "Der Soundtrack für draußen.", Effekt::Funken, "Schalt ein, bring Joy in deinen Sommer!"),
    t("herbst", "Goldener Herbst", "Die Musik für bunte Tage.", Effekt::Blaetter, "Schalt ein, bring Joy in deinen Herbst!"),
];

fn ostersonntag(jahr: i32) -> Option<NaiveDate> {
    let (a, b, c) = (jahr % 19, jahr / 100, jahr % 100);
    let d = (19 * a + b - b / 4 - (b - (b + 8) / 25 + 1) / 3 + 15) % 30;
    let e = (32 + 2 * (b % 4) + 2 * (c / 4) - d - c % 4) % 7;
    let f = d + e - 7 * ((a + 11 * d + 22 * e) / 451) + 114;
    NaiveDate::from_ymd_opt(jahr, (f / 31) as u32, (f % 31 + 1) as u32)
}

fn key(tag: NaiveDate) -> &'static str {
    let (m, d) = (tag.month(), tag.day());
    let abstand = ostersonntag(tag.year()).map_or(999, |o| (tag - o).num_days());
    match (m, d) {
        (7, _) => "geburtstag",
        (12, 27..) | (1, ..=6) => "silvester",
        (2, 10..=14) => "valentinstag",
        _ if (-52..=-47).contains(&abstand) => "karneval",
        _ if (-7..=1).contains(&abstand) => "ostern",
        (10, 24..) => "halloween",
        (12, _) => "weihnachten",
        (1 | 2, _) => "winter",
        (3..=5, _) => "fruehling",
        (6 | 8, _) => "sommer",
        _ => "herbst",
    }
}

pub fn am(tag: NaiveDate) -> Thema {
    let mut thema = named(key(tag)).unwrap_or(THEMEN[7]);
    if thema.key == "silvester" && tag.month() == 1 {
        thema.titel = "Frohes neues Jahr!";
    }
    thema
}

pub fn named(name: &str) -> Option<Thema> {
    THEMEN.iter().copied().find(|t| t.key == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theme_has_its_own_slogan() {
        let mut all: Vec<&str> = THEMEN.iter().map(|t| t.spruch).collect();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), THEMEN.len());
    }

    #[test]
    fn occasions_beat_seasons() {
        let k = |y, m, d| am(NaiveDate::from_ymd_opt(y, m, d).unwrap()).key;
        assert_eq!(k(2027, 7, 1), "geburtstag");
        assert_eq!(k(2026, 12, 30), "silvester");
        assert_eq!(k(2026, 12, 24), "weihnachten");
        assert_eq!(k(2027, 2, 4), "karneval");
        assert_eq!(k(2027, 3, 28), "ostern");
        assert_eq!(k(2027, 9, 5), "herbst");
        assert_eq!(k(2027, 6, 5), "sommer");
        assert_eq!(am(NaiveDate::from_ymd_opt(2027, 1, 2).unwrap()).titel, "Frohes neues Jahr!");
    }
}

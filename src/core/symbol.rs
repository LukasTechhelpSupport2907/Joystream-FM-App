//! App-Symbol passend zum Fest und zur Jahreszeit.

/// Schlüssel für heute; `JSFM_THEMA` zeigt eine Vorschau.
pub fn today() -> &'static str {
    let preview = std::env::var("JSFM_THEMA").ok().and_then(|n| super::thema::named(&n));
    preview.unwrap_or_else(|| super::thema::am(chrono::Local::now().date_naive())).key
}

pub fn png(key: &str) -> &'static [u8] {
    macro_rules! s {
        ($n:literal) => {
            include_bytes!(concat!("../../assets/symbole/", $n, ".png"))
        };
    }
    match key {
        "geburtstag" => s!("geburtstag"),
        "silvester" => s!("silvester"),
        "valentinstag" => s!("valentinstag"),
        "karneval" => s!("karneval"),
        "ostern" => s!("ostern"),
        "halloween" => s!("halloween"),
        "weihnachten" => s!("weihnachten"),
        "winter" => s!("winter"),
        "fruehling" => s!("fruehling"),
        "sommer" => s!("sommer"),
        "herbst" => s!("herbst"),
        _ => s!("standard"),
    }
}

#[cfg(windows)]
pub fn ico(key: &str) -> &'static [u8] {
    macro_rules! s {
        ($n:literal) => {
            include_bytes!(concat!("../../assets/symbole/", $n, ".ico"))
        };
    }
    match key {
        "geburtstag" => s!("geburtstag"),
        "silvester" => s!("silvester"),
        "valentinstag" => s!("valentinstag"),
        "karneval" => s!("karneval"),
        "ostern" => s!("ostern"),
        "halloween" => s!("halloween"),
        "weihnachten" => s!("weihnachten"),
        "winter" => s!("winter"),
        "fruehling" => s!("fruehling"),
        "sommer" => s!("sommer"),
        "herbst" => s!("herbst"),
        _ => s!("standard"),
    }
}

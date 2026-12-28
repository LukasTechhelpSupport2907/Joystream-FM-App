//! Liest den Sendeplan aus der öffentlichen Seite des Senders. Ausgewertet wird
//! der sichtbare Text je Wochentag, nicht feste CSS-Klassen.
use chrono::{Datelike, Duration, NaiveDate, NaiveTime};
use scraper::{Html, Selector};

#[derive(Debug, Clone, PartialEq)]
pub struct Show {
    pub title: String,
    pub host: String,
    pub start: NaiveTime,
    pub end: NaiveTime,
    pub genre: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Day {
    /// z. B. "Montag 28. Dezember 2026"
    pub label: String,
    pub shows: Vec<Show>,
}

pub const WEEKDAYS: [&str; 7] = ["Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag", "Sonntag"];
const MONTHS: [&str; 12] = ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];

fn label(d: NaiveDate) -> String {
    format!("{} {}. {} {}", WEEKDAYS[d.weekday().num_days_from_monday() as usize], d.day(), MONTHS[d.month0() as usize], d.year())
}

/// Alle Uhrzeiten einer Zeile.
fn times(line: &str) -> Vec<NaiveTime> {
    line.split(|c: char| !(c.is_ascii_digit() || c == ':'))
        .filter(|w| w.contains(':'))
        .filter_map(|w| NaiveTime::parse_from_str(w.trim_matches(':'), "%H:%M").ok())
        .collect()
}

/// Zeile, die nur Zeitangaben enthält
fn only_time(line: &str) -> bool {
    !times(line).is_empty()
        && line.replace("Uhr", "").replace("bis", "").replace("ab", "").chars().all(|c| !c.is_alphabetic())
}

fn host_of(line: &str) -> Option<String> {
    ["mit ", "DJ ", "DJ: ", "Moderation: "].iter().find_map(|p| line.strip_prefix(p)).map(str::to_string)
}

fn shows_in(lines: &[String]) -> Vec<Show> {
    let mut shows = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let t = times(&lines[i]);
        i += 1;
        let Some(&start) = t.first() else { continue };
        let end = t.get(1).copied().unwrap_or(start + Duration::hours(1));
        let mut rest = lines[i..].iter().take_while(|l| !only_time(l));
        let Some(title) = rest.next() else { continue };
        let host = rest.next().map(|l| host_of(l).unwrap_or_else(|| l.clone())).unwrap_or_default();
        shows.push(Show { title: title.clone(), host, start, end, genre: String::new() });
    }
    shows
}

/// `None`, wenn die Seite gar nicht wie ein Sendeplan aussieht.
pub fn parse(html: &str, today: NaiveDate) -> Option<Vec<Day>> {
    let doc = Html::parse_document(html);
    let body = Selector::parse("body").ok()?;
    let lines: Vec<String> = doc
        .select(&body)
        .next()?
        .text()
        .map(|t| t.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|t| !t.is_empty())
        .collect();
    let heading = |l: &str| WEEKDAYS.iter().position(|w| l.starts_with(w) && l.chars().count() <= 40);
    let marks: Vec<(usize, usize)> = lines.iter().enumerate().filter_map(|(i, l)| Some((i, heading(l)?))).collect();
    let mut found: [Option<Vec<Show>>; 7] = Default::default();
    for (n, &(at, weekday)) in marks.iter().enumerate() {
        let end = marks.get(n + 1).map_or(lines.len(), |m| m.0);
        let shows = shows_in(&lines[at + 1..end]);
        // Die Sprungmarken oben nennen die Tage auch: der Abschnitt mit Inhalt zählt
        if found[weekday].as_ref().is_none_or(|old| old.len() < shows.len()) {
            found[weekday] = Some(shows);
        }
    }
    let days: Vec<Day> = (0..7)
        .filter_map(|offset| {
            let date = today + Duration::days(offset);
            let shows = found[date.weekday().num_days_from_monday() as usize].take()?;
            Some(Day { label: label(date), shows })
        })
        .collect();
    (!days.is_empty()).then_some(days)
}

/// "Mittwoch 23. Dezember 2026" -> Datum
pub fn date_of(label: &str) -> Option<NaiveDate> {
    const MONTHS: [&str; 12] = [
        "Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September",
        "Oktober", "November", "Dezember",
    ];
    let mut words = label.split_whitespace().rev();
    let year = words.next()?.parse().ok()?;
    let month = MONTHS.iter().position(|m| Some(*m) == words.clone().next())? as u32 + 1;
    words.next();
    let day = words.next()?.trim_end_matches('.').parse().ok()?;
    NaiveDate::from_ymd_opt(year, month, day).filter(|d| d.year() == year)
}

impl Show {
    pub fn is_on(&self, now: NaiveTime) -> bool {
        if self.end > self.start {
            now >= self.start && now < self.end
        } else {
            now >= self.start // läuft über Mitternacht
        }
    }
    pub fn time_text(&self) -> String {
        format!("{} – {}", self.start.format("%H:%M"), self.end.format("%H:%M"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 28).unwrap()
    }

    #[test]
    fn empty_week_and_shows() {
        let page = "<body><a>Montag</a><a>Dienstag</a><h2>Montag, 28.12.</h2><p>Keine Sendungen eingetragen</p>
            <h2>Dienstag, 29.12.</h2><p>20:00 - 22:00 Uhr</p><h3>Abendsendung</h3><p>mit Kim</p></body>";
        let days = parse(page, today()).unwrap();
        assert_eq!(days.len(), 2);
        assert!(days[0].shows.is_empty());
        let s = &days[1].shows[0];
        assert_eq!((s.title.as_str(), s.host.as_str()), ("Abendsendung", "Kim"));
        assert_eq!(s.time_text(), "20:00 – 22:00");
        assert_eq!(date_of(&days[1].label), NaiveDate::from_ymd_opt(2026, 12, 29));
        assert!(parse("<p>Wartungsarbeiten</p>", today()).is_none());
    }
}

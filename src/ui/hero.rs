//! Startbild wie auf der Webseite: Szene passend zum Thema, langsames Heranfahren
//! und eine Animation je Anlass oder Jahreszeit.
use super::*;
use crate::core::thema::{Effekt, Thema};

const SECONDS: f32 = 7.0;

fn scene(key: &str) -> &'static [u8] {
    macro_rules! s {
        ($n:literal) => {
            include_bytes!(concat!("../../assets/themen/", $n, ".jpg"))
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
        "fruehling" => s!("fruehling"),
        "sommer" => s!("sommer"),
        "herbst" => s!("herbst"),
        _ => s!("winter"),
    }
}

/// Wortmarke mit dem Zeichen zum Anlass, je für dunklen und hellen Grund.
pub(super) fn logo(key: &str, dark: bool) -> &'static [u8] {
    macro_rules! l {
        ($n:literal) => {
            if dark {
                include_bytes!(concat!("../../assets/themen/logo-", $n, ".png")).as_slice()
            } else {
                include_bytes!(concat!("../../assets/themen/logo-", $n, "-hell.png")).as_slice()
            }
        };
    }
    match key {
        "geburtstag" => l!("geburtstag"),
        "silvester" => l!("silvester"),
        "valentinstag" => l!("valentinstag"),
        "karneval" => l!("karneval"),
        "ostern" => l!("ostern"),
        "halloween" => l!("halloween"),
        "weihnachten" => l!("weihnachten"),
        "winter" => l!("winter"),
        "fruehling" => l!("fruehling"),
        "sommer" => l!("sommer"),
        "herbst" => l!("herbst"),
        _ => l!("standard"),
    }
}

/// Gleiche Zahl für gleiche Eingabe, verteilt zwischen 0 und 1.
fn zufall(n: u32, k: u32) -> f32 {
    let x = (n.wrapping_mul(2_654_435_761) ^ k.wrapping_mul(40_503)).wrapping_mul(2_246_822_519);
    (x >> 16) as f32 / 65_536.0
}

fn effects(painter: &egui::Painter, rect: egui::Rect, effekt: Effekt, time: f32) {
    use Effekt::*;
    let colors = [(255, 176, 31), (244, 113, 0), (255, 90, 122), (76, 201, 240), (140, 224, 107), (255, 255, 255)].map(|(r, g, b)| Color32::from_rgb(r, g, b));
    let at = |x: f32, y: f32| rect.min + vec2(x * rect.width(), y * rect.height());
    let shape = |points: Vec<egui::Pos2>, color: Color32| painter.add(egui::Shape::convex_polygon(points, color, egui::Stroke::NONE));
    // Gedrehtes Oval als Vieleck
    let oval = |c: egui::Pos2, rx: f32, ry: f32, turn: f32, color: Color32| {
        let (s, co) = turn.sin_cos();
        shape((0..10).map(|i| {
            let a = i as f32 / 10.0 * std::f32::consts::TAU;
            let (x, y) = (a.cos() * rx, a.sin() * ry);
            c + vec2(x * co - y * s, x * s + y * co)
        }).collect(), color);
    };
    let count = match effekt {
        Schnee => 70,
        Konfetti => 70,
        Blueten => 34,
        Blaetter => 32,
        Herzen => 24,
        Ballons => 40,
        Fledermaeuse => 8,
        Funken => 34,
        Feuerwerk => 0,
    };
    for n in 0..count {
        let r = |k| zufall(n, k);
        let speed = 0.035 + r(1) * 0.07;
        let size = 0.7 + r(2) * 0.8;
        let balloon = effekt == Ballons && n < 6;
        let rising = effekt == Herzen || balloon;
        let fall = (r(3) + time * if effekt == Funken { speed / 4.0 } else { speed }).fract();
        let y = if rising { 1.1 - fall * 1.2 } else { fall * 1.1 - 0.05 };
        let c = at(r(4), y) + vec2((fall * 11.0 + n as f32).sin() * 12.0, 0.0);
        let turn = n as f32 + time * (1.0 + r(5));
        match effekt {
            Schnee => {
                painter.circle_filled(c, 1.8 * size, Color32::from_white_alpha(210));
            }
            Ballons if balloon => {
                let color = colors[n as usize % 4];
                painter.line_segment([c + vec2(0.0, 15.0 * size), c + vec2(4.0, 40.0 * size)], egui::Stroke::new(1.0, Color32::from_white_alpha(100)));
                oval(c, 11.0 * size, 14.0 * size, 0.0, color);
            }
            Ballons | Konfetti => oval(c, 4.5 * size, 1.8 * size, turn * 2.0, colors[(n % 6) as usize]),
            Blueten => oval(c, 5.5 * size, 3.0 * size, turn, if size > 1.1 { Color32::WHITE } else { Color32::from_rgb(255, 183, 203) }),
            Blaetter => oval(c, 8.0 * size, 3.5 * size, turn, colors[(n % 2) as usize]),
            Herzen => {
                let color = if size > 1.1 { colors[2] } else { Color32::from_rgb(255, 209, 220) };
                let k = 4.5 * size;
                painter.circle_filled(c + vec2(-k * 0.55, 0.0), k * 0.65, color);
                painter.circle_filled(c + vec2(k * 0.55, 0.0), k * 0.65, color);
                shape(vec![c + vec2(-k * 1.14, k * 0.3), c + vec2(0.0, -k * 0.1), c + vec2(k * 1.14, k * 0.3), c + vec2(0.0, k * 1.55)], color);
            }
            Funken => {
                let glow = 0.35 + 0.65 * (time * 1.7 + n as f32).sin().abs();
                painter.circle_filled(c, 2.0 * size, Color32::from_rgb(255, 226, 122).gamma_multiply(glow));
            }
            Fledermaeuse => {
                let c = at((r(4) + time * speed).fract() * 1.2 - 0.1, 0.06 + r(6) * 0.55) + vec2(0.0, (time * 2.0 + n as f32).sin() * 14.0);
                let wing = (time * 11.0 + n as f32).sin() * 7.0 * size;
                let dark = Color32::from_rgb(8, 3, 14);
                for side in [-1.0, 1.0] {
                    shape(vec![c + vec2(0.0, -2.0), c + vec2(side * 22.0 * size, -5.0 * size - wing), c + vec2(side * 9.0 * size, 2.0), c + vec2(0.0, 5.0 * size)], dark);
                }
                painter.circle_filled(c, 3.0 * size, dark);
            }
            Feuerwerk => {}
        }
    }
    if effekt == Feuerwerk {
        for rocket in 0..4u32 {
            let age = time / 2.4 + rocket as f32 * 0.27;
            let (round, part) = (age.floor() as u32, age.fract());
            let r = |k| zufall(round.wrapping_mul(7).wrapping_add(rocket), k);
            let c = at(0.1 + r(1) * 0.8, 0.1 + r(2) * 0.45);
            let color = colors[(r(3) * 6.0) as usize % 6].gamma_multiply(1.0 - part);
            let radius = (1.0 - (1.0 - part).powi(3)) * (40.0 + r(4) * 55.0);
            for i in 0..28 {
                let a = i as f32 / 28.0 * std::f32::consts::TAU;
                painter.circle_filled(c + vec2(a.cos() * radius, a.sin() * radius + part * part * 30.0), 2.0, color);
            }
        }
    }
}

/// Knopf auf das Bild setzen, ohne den Textfluss darunter zu verschieben.
fn place(ui: &mut Ui, at: egui::Rect, button: egui::Button) -> bool {
    ui.new_child(egui::UiBuilder::new().max_rect(at)).put(at, button).clicked()
}

impl App {
    pub(super) fn hero(&mut self, ui: &mut Ui) {
        let thema: Thema = self.thema;
        if self.slides.is_empty() || self.slides_key != thema.key {
            let files: [&[u8]; 3] = [scene(thema.key), include_bytes!("../../assets/slides/studio.jpg"), include_bytes!("../../assets/slides/party.jpg")];
            self.slides = files.iter().filter_map(|b| platform::decode(b)).map(|i| texture(ui.ctx(), "szene", &i)).collect();
            self.slides_key = thema.key;
        }
        if self.slides.len() < 3 {
            return;
        }
        let slides: [(&str, &str, &str, Tab); 3] = [
            (thema.titel, thema.text, "Wunschbox", Tab::Radio),
            ("Live aus dem Studio", "Sieh nach, wer als Nächstes am Mikro ist.", "Sendeplan", Tab::Schedule),
            ("Die Stimmen dahinter", "Lerne unser Team kennen.", "Zum Team", Tab::Team),
        ];
        let width = ui.available_width();
        let height = (width * 0.42).clamp(210.0, 360.0).min((ui.ctx().content_rect().height() * 0.45).max(200.0));
        let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let time = if self.lively() { self.started.elapsed().as_secs_f32() } else { 0.0 };
        let step = (time / SECONDS) as i64 + self.slide_shift;
        let part = (time / SECONDS).fract();
        let index = step.rem_euclid(3) as usize;
        let painter = ui.painter_at(rect);
        let draw = |i: usize, zoom: f32, alpha: f32| {
            let tex = &self.slides[i];
            // Bild füllend zuschneiden, unten bündig
            let image = tex.resolution_vec2();
            let scale = (rect.width() / image.x).max(rect.height() / image.y) * zoom;
            let (w, h) = (rect.width() / (image.x * scale), rect.height() / (image.y * scale));
            let uv = egui::Rect::from_min_size(pos2((1.0 - w) / 2.0, (1.0 - h) * 0.7), vec2(w, h));
            egui::Image::from_texture((tex.id(), image)).uv(uv).corner_radius(16.0).tint(Color32::WHITE.gamma_multiply(alpha)).paint_at(ui, rect);
        };
        // Überblenden in der ersten Sekunde
        let fade = if time < SECONDS { 1.0 } else { (part * SECONDS).min(1.0) };
        if fade < 1.0 {
            draw((step - 1).rem_euclid(3) as usize, 1.09, 1.0);
        }
        draw(index, 1.0 + 0.09 * part, fade);
        painter.rect_filled(rect, 16.0, Color32::from_black_alpha(70));
        if self.lively() {
            effects(&painter, rect, thema.effekt, time);
        }
        let (title, text, button, tab) = slides[index];
        let rise = (1.0 - fade) * 18.0;
        let center = rect.center() + vec2(0.0, rise - 8.0);
        let big = (rect.width() * 0.065).clamp(22.0, 42.0);
        let shadowed = |offset: f32, line: &str, font: egui::FontId| {
            let at = center + vec2(0.0, offset);
            painter.text(at + vec2(1.5, 2.0), egui::Align2::CENTER_CENTER, line, font.clone(), Color32::from_black_alpha((200.0 * fade) as u8));
            painter.text(at, egui::Align2::CENTER_CENTER, line, font, Color32::WHITE.gamma_multiply(fade));
        };
        shadowed(-38.0, title, display(big));
        shadowed(0.0, text, regular(if rect.width() < 460.0 { 12.0 } else { 15.0 }));
        let knob = egui::Button::new(egui::RichText::new(button).font(medium(14.0)).color(Color32::from_rgb(26, 15, 7))).fill(self.accent).corner_radius(20.0);
        if place(ui, egui::Rect::from_center_size(center + vec2(0.0, 44.0), vec2(150.0, 38.0)), knob) {
            if tab == Tab::Radio {
                self.open(ui, WISH);
            } else {
                self.tab = tab;
            }
        }
        for (side, x, sign) in [(-1i64, rect.left() + 26.0, "‹"), (1, rect.right() - 26.0, "›")] {
            let arrow = egui::Button::new(egui::RichText::new(sign).font(regular(22.0)).color(Color32::WHITE)).fill(Color32::from_black_alpha(110)).corner_radius(18.0);
            if place(ui, egui::Rect::from_center_size(pos2(x, rect.center().y), Vec2::splat(36.0)), arrow) {
                self.slide_shift += side;
            }
        }
        for i in 0..3 {
            let at = pos2(rect.center().x + (i as f32 - 1.0) * 16.0, rect.bottom() - 14.0);
            painter.circle_filled(at, if i == index { 5.0 } else { 3.5 }, if i == index { self.accent } else { Color32::from_white_alpha(150) });
        }
        ui.add_space(14.0);
    }
}

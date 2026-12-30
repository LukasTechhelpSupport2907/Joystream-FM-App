//! Startbild wie auf der Webseite: wechselnde Szenen, langsames Heranfahren, Schnee im Winter.
use super::*;
use chrono::Datelike;

const SECONDS: f32 = 7.0;

/// Knopf auf das Bild setzen, ohne den Textfluss darunter zu verschieben.
fn place(ui: &mut Ui, at: egui::Rect, button: egui::Button) -> bool {
    ui.new_child(egui::UiBuilder::new().max_rect(at)).put(at, button).clicked()
}

impl App {
    pub(super) fn hero(&mut self, ui: &mut Ui) {
        if self.slides.is_empty() {
            let files: [&[u8]; 3] = [include_bytes!("../../assets/slides/winter.jpg"), include_bytes!("../../assets/slides/studio.jpg"), include_bytes!("../../assets/slides/party.jpg")];
            self.slides = files.iter().filter_map(|b| platform::decode(b)).map(|i| texture(ui.ctx(), "szene", &i)).collect();
        }
        if self.slides.len() < 3 {
            return;
        }
        let winter = matches!(chrono::Local::now().month(), 12 | 1 | 2);
        let slides: [(usize, &str, &str, &str, Tab); 3] = [
            if winter {
                (0, "Guten Rutsch!", "Die Musik zum Jahreswechsel läuft bei uns.", "Wunschbox", Tab::Radio)
            } else {
                (2, "Dein Sound. Deine Leute.", "Musik, Menschen, gute Laune.", "Wunschbox", Tab::Radio)
            },
            (1, "Live aus dem Studio", "Sieh nach, wer als Nächstes am Mikro ist.", "Sendeplan", Tab::Schedule),
            (2, "Die Stimmen dahinter", "Lerne unser Team kennen.", "Zum Team", Tab::Team),
        ];
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(width, (width * 0.42).clamp(210.0, 360.0).min((ui.ctx().content_rect().height() * 0.45).max(200.0))), Sense::hover());
        let time = if self.lively() { self.started.elapsed().as_secs_f32() } else { 0.0 };
        let step = (time / SECONDS) as i64 + self.slide_shift;
        let part = (time / SECONDS).fract();
        let index = step.rem_euclid(3) as usize;
        let painter = ui.painter_at(rect);
        let draw = |i: usize, zoom: f32, alpha: f32| {
            let tex = &self.slides[slides[i].0];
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
        if winter && self.lively() {
            for n in 0..70u32 {
                let r = |k: u32| (n.wrapping_mul(k).wrapping_add(k >> 7) % 1000) as f32 / 1000.0;
                let y = (r(7919) + time * (0.03 + r(104_729) * 0.07)).fract();
                let x = r(2_654_435) * rect.width() + (y * 12.0 + n as f32).sin() * 10.0;
                painter.circle_filled(rect.min + vec2(x, y * rect.height()), 1.0 + r(31_337) * 1.8, Color32::from_white_alpha(200));
            }
        }
        let (_, title, text, button, tab) = slides[index];
        let rise = (1.0 - fade) * 18.0;
        let center = rect.center() + vec2(0.0, rise - 8.0);
        let big = (rect.width() * 0.07).clamp(24.0, 42.0);
        let shadowed = |offset: f32, line: &str, font: egui::FontId| {
            let at = center + vec2(0.0, offset);
            painter.text(at + vec2(1.5, 2.0), egui::Align2::CENTER_CENTER, line, font.clone(), Color32::from_black_alpha((180.0 * fade) as u8));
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

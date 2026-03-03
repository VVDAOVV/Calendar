#![windows_subsystem = "windows"]

use chrono::{Datelike, NaiveDate, Duration, Weekday};
use eframe::egui;
use egui::{Color32, FontId, RichText};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1400.0, 900.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Year Calendar",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(CalendarApp::new(
                chrono::Local::now().year(),
            )) as Box<dyn eframe::App>)
        }),
    )
}

struct CalendarApp {
    year: i32,
    selected_holiday: Option<(NaiveDate, String)>,
}

impl CalendarApp {
    fn new(year: i32) -> Self {
        Self { year, selected_holiday: None }
    }

    fn month_name(month: u32) -> &'static str {
        match month {
            1 => "January",
            2 => "February",
            3 => "March",
            4 => "April",
            5 => "May",
            6 => "June",
            7 => "July",
            8 => "August",
            9 => "September",
            10 => "October",
            11 => "November",
            12 => "December",
            _ => "",
        }
    }

    fn days_in_month(year: i32, month: u32) -> u32 {
        let next_month = if month == 12 { 1 } else { month + 1 };
        let next_year = if month == 12 { year + 1 } else { year };
        let first_next = NaiveDate::from_ymd_opt(next_year, next_month, 1).unwrap();
        (first_next - Duration::days(1)).day()
    }

    // Orthodox Easter calculation
    fn orthodox_easter(year: i32) -> NaiveDate {
        let a = year % 19;
        let b = year % 7;
        let c = year % 4;

        let d = (19 * a + 16) % 30;
        let e = (2 * c + 4 * b + 6 * d) % 7;
        let mut day = d + e + 3;

        let mut month = 4;
        if day > 30 {
            month = 5;
            day -= 30;
        }

        NaiveDate::from_ymd_opt(year, month, day as u32).unwrap()
    }

    fn holiday_name(&self, date: NaiveDate) -> Option<String> {
        let fixed = [
            ((1, 1), "Anul Nou"),
            ((1, 2), "A doua zi de Anul Nou"),
            ((1, 24), "Unirea Principatelor Române"),
            ((5, 1), "Ziua Muncii"),
            ((6, 1), "Ziua Copilului"),
            ((8, 15), "Adormirea Maicii Domnului"),
            ((11, 30), "Sfântul Andrei"),
            ((12, 1), "Ziua Națională a României"),
            ((12, 25), "Crăciunul"),
            ((12, 26), "A doua zi de Crăciun"),
        ];

        for ((m, d), name) in fixed {
            if date.month() == m && date.day() == d {
                return Some(name.to_string());
            }
        }

        let y = self.year;
        let easter = Self::orthodox_easter(y);

        let movable = [
            (easter, "Paștele Ortodox"),
            (easter + Duration::days(1), "A doua zi de Paște"),
            (easter + Duration::days(49), "Rusalii"),
            (easter + Duration::days(50), "A doua zi de Rusalii"),
        ];

        for (d, name) in movable {
            if date == d {
                return Some(name.to_string());
            }
        }

        None
    }

    fn is_holiday(&self, date: NaiveDate) -> bool {
        self.holiday_name(date).is_some()
    }

    // FIX: now &mut self
    fn draw_month(&mut self, ui: &mut egui::Ui, month: u32) {
        let month_name = Self::month_name(month);

        egui::Frame::group(ui.style())
            .fill(ui.visuals().extreme_bg_color)
            .rounding(8.0)
            .inner_margin(8.0)
            .show(ui, |ui| {
                ui.set_width(300.0);

                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(format!("{} {}", month_name, self.year))
                            .font(FontId::proportional(18.0))
                            .color(Color32::from_rgb(220, 220, 255)),
                    );
                });

                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    let days = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];
                    for d in days {
                        ui.add_sized(
                            [26.0, 24.0],
                            egui::Label::new(
                                RichText::new(d)
                                    .strong()
                                    .color(Color32::from_rgb(180, 180, 200)),
                            ),
                        );
                    }
                });

                ui.add_space(4.0);

                let first = NaiveDate::from_ymd_opt(self.year, month, 1).unwrap();
                let offset = first.weekday().num_days_from_monday() as i32;
                let total_days = Self::days_in_month(self.year, month);
                let today = chrono::Local::now().date_naive();

                for week in 0..6 {
                    let mut any_day = false;

                    ui.horizontal(|ui| {
                        for wd in 0..7 {
                            let index = week * 7 + wd;
                            let d = index as i32 - offset + 1;

                            if d < 1 || d > total_days as i32 {
                                ui.add_sized([26.0, 24.0], egui::Label::new(" "));
                            } else {
                                any_day = true;

                                let date = NaiveDate::from_ymd_opt(self.year, month, d as u32).unwrap();

                                let is_today = date == today;
                                let is_sunday = date.weekday() == Weekday::Sun;
                                let holiday_name = self.holiday_name(date);
                                let is_holiday = holiday_name.is_some();

                                let bg = if is_today {
                                    Color32::from_rgb(0, 120, 215)
                                } else if is_holiday {
                                    Color32::from_rgb(120, 0, 180)
                                } else {
                                    ui.visuals().extreme_bg_color
                                };

                                let text_color = if is_today {
                                    Color32::WHITE
                                } else if is_holiday {
                                    Color32::WHITE
                                } else if is_sunday {
                                    Color32::from_rgb(255, 80, 80)
                                } else {
                                    Color32::from_rgb(220, 220, 240)
                                };

                                let button = ui.add_sized(
                                    [26.0, 24.0],
                                    egui::Button::new(
                                        RichText::new(format!("{:2}", d))
                                            .color(text_color),
                                    )
                                    .fill(bg),
                                );

                                if button.clicked() {
                                    if let Some(name) = holiday_name {
                                        self.selected_holiday = Some((date, name));
                                    }
                                }
                            }
                        }
                    });

                    if !any_day {
                        break;
                    }
                }
            });
    }
}

impl eframe::App for CalendarApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(egui::Visuals::dark());

        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Year Calendar");
                ui.add_space(16.0);

                if ui.button("◀").clicked() {
                    self.year -= 1;
                }

                ui.add(
                    egui::DragValue::new(&mut self.year)
                        .speed(1)
                        .range(1..=9999),
                );

                if ui.button("▶").clicked() {
                    self.year += 1;
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.columns(4, |cols| {
                        for (i, month) in (1..=12).enumerate() {
                            let col = i % 4;
                            cols[col].vertical(|ui| {
                                self.draw_month(ui, month);
                                ui.add_space(20.0);
                            });
                        }
                    });
                });
        });

        // FIX: clone before window to avoid borrow conflict
        let popup = self.selected_holiday.clone();

        if let Some((date, name)) = popup {
            egui::Window::new("Holiday details")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label(format!("Date: {}.{}", date.day(), date.month()));
                    ui.label(format!("Holiday: {}", name));
                    ui.add_space(10.0);
                    if ui.button("Close").clicked() {
                        self.selected_holiday = None;
                    }
                });
        }
    }
}
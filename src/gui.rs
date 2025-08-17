use crate::numbobulate::{self, result_to_string};
pub use eframe;
pub use eframe::egui;
use eframe::egui::{Ui, Vec2};

pub struct MyApp {
    num0: i32,
    num1: i32,
    num2: i32,
    num3: i32,
    goal: i32,
    index: usize,
    result: String,
}

impl MyApp {
    fn set_next_number(&mut self, num: i32) {
        match self.index {
            0 => self.num0 = num,
            1 => self.num1 = num,
            2 => self.num2 = num,
            3 => self.num3 = num,
            _ => {}
        };
        if self.index < 3 {
            self.index += 1
        }
    }

    fn goal_value_slider(&mut self, ui: &mut egui::Ui) {
        let Self {
            goal,
            index: _,
            num0: _,
            num1: _,
            num2: _,
            num3: _,
            result: _,
        } = self;

        ui.add(egui::DragValue::new(goal));
    }

    fn number_button(&mut self, ui: &mut egui::Ui, number: i32) {
        if ui
            .add(
                egui::Button::new(number.to_string())
                    .selected(
                        self.num0 == number
                            || self.num1 == number
                            || self.num2 == number
                            || self.num3 == number,
                    )
                    .min_size(Vec2::new(40.0, 40.0)),
            )
            .clicked()
        {
            self.set_next_number(number);
        }
    }

    fn number_grid(&mut self, ui: &mut egui::Ui) {
        egui::Grid::new("numbers_grid").show(ui, |ui| {
            self.number_button(ui, 1);
            self.number_button(ui, 2);
            self.number_button(ui, 3);
            ui.end_row();
            self.number_button(ui, 4);
            self.number_button(ui, 5);
            self.number_button(ui, 6);
            ui.end_row();
            self.number_button(ui, 7);
            self.number_button(ui, 8);
            self.number_button(ui, 9);
            ui.end_row();
        });
    }

    fn reset(&mut self) {
        self.num0 = 0;
        self.num1 = 0;
        self.num2 = 0;
        self.num3 = 0;
        self.index = 0;
        self.goal = 69;
        self.result = "".to_string()
    }
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            goal: 69,
            index: 0,
            num0: 0,
            num1: 0,
            num2: 0,
            num3: 0,
            result: "".to_string(),
        }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &eframe::egui::Context, frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Pick the numbers");
            // self.number_grid(ui);
            ui.horizontal(|ui| {
                self.number_grid(ui);
                self.goal_value_slider(ui);
            });

            ui.separator();
            ui.horizontal_centered(|ui| {
                if ui.button("Reset").clicked() {
                    self.reset();
                }
                if ui.button("Solve").clicked() {
                    let result = numbobulate::numbobulate(
                        [self.num0, self.num1, self.num2, self.num3],
                        self.goal,
                    );
                    self.result = result_to_string(result)
                }
                ui.label(&self.result);
            });
        });
    }
}

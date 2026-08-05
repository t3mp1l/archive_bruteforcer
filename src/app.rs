use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crossbeam_channel::Receiver;
use eframe::egui;

use archive_bruteforcer::bruteforce;

pub struct App {
    archive_dir: String,
    password_file: String,
    output_dir: String,
    num_threads: usize,
    delete_after: bool,

    running: bool,
    cancel_flag: Option<Arc<AtomicBool>>,
    receiver: Option<Receiver<bruteforce::Message>>,

    lines: Vec<String>,
    processed: usize,
    total: usize,
}

impl Default for App {
    fn default() -> Self {
        Self {
            archive_dir: String::new(),
            password_file: String::new(),
            output_dir: String::new(),
            num_threads: num_cpus::get().max(1),
            delete_after: true,
            running: false,
            cancel_flag: None,
            receiver: None,
            lines: Vec::new(),
            processed: 0,
            total: 0,
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_messages();

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Archive Bruteforcer");
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                ui.label("Архивы:");
                ui.text_edit_singleline(&mut self.archive_dir);
                if ui.button("Обзор").clicked() {
                    if let Some(path) = rfd::FileDialog::new().pick_folder() {
                        self.archive_dir = path.display().to_string();
                    }
                }
            });

            ui.horizontal(|ui| {
                ui.label("Пароли:");
                ui.text_edit_singleline(&mut self.password_file);
                if ui.button("Обзор").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Text", &["txt"])
                        .pick_file()
                    {
                        self.password_file = path.display().to_string();
                    }
                }
            });

            ui.horizontal(|ui| {
                ui.label("Выход:");
                ui.text_edit_singleline(&mut self.output_dir);
                if ui.button("Обзор").clicked() {
                    if let Some(path) = rfd::FileDialog::new().pick_folder() {
                        self.output_dir = path.display().to_string();
                    }
                }
            });

            ui.add_space(4.0);

            ui.horizontal(|ui| {
                ui.label("Потоки:");
                ui.add(egui::DragValue::new(&mut self.num_threads).range(1..=256));
                ui.checkbox(&mut self.delete_after, "Удалять архивы после распаковки");
            });

            ui.add_space(4.0);

            ui.horizontal(|ui| {
                let can_start = !self.running
                    && !self.archive_dir.is_empty()
                    && !self.password_file.is_empty()
                    && !self.output_dir.is_empty();

                if ui.add_enabled(can_start, egui::Button::new("Старт")).clicked() {
                    self.start();
                }
                if ui.add_enabled(self.running, egui::Button::new("Стоп")).clicked() {
                    self.stop();
                }
            });

            if self.total > 0 {
                ui.add_space(4.0);
                ui.label(format!("Обработано: {} / {}", self.processed, self.total));
                ui.add(egui::ProgressBar::new(self.processed as f32 / self.total as f32));
            }

            ui.add_space(8.0);
            ui.separator();

            egui::ScrollArea::vertical()
                .stick_to_bottom(true)
                .max_height(300.0)
                .show(ui, |ui| {
                    for line in &self.lines {
                        ui.label(line);
                    }
                });
        });

        if self.running {
            ctx.request_repaint();
        }
    }
}

impl App {
    fn start(&mut self) {
        self.lines.clear();
        self.processed = 0;
        self.total = 0;
        self.running = true;

        let (sender, receiver) = crossbeam_channel::unbounded();
        self.receiver = Some(receiver);

        let config = bruteforce::Config {
            archive_dir: self.archive_dir.clone().into(),
            password_file: self.password_file.clone().into(),
            output_dir: self.output_dir.clone().into(),
            num_threads: self.num_threads,
            delete_after: self.delete_after,
        };

        self.cancel_flag = Some(bruteforce::run(config, sender));
        self.log("Запущено...".into());
    }

    fn stop(&mut self) {
        if let Some(flag) = &self.cancel_flag {
            flag.store(true, Ordering::Relaxed);
        }
        self.running = false;
        self.log("Остановлено.".into());
    }

    fn log(&mut self, line: String) {
        self.lines.push(line);
        if self.lines.len() > 2000 {
            self.lines.drain(0..500);
        }
    }

    fn poll_messages(&mut self) {
        let msgs: Vec<_> = match &self.receiver {
            Some(rx) => rx.try_iter().collect(),
            None => return,
        };

        for msg in msgs {
            match msg {
                bruteforce::Message::StartArchive { total, name } => {
                    self.total = total;
                    self.log(format!(">> {}", name));
                }
                bruteforce::Message::PasswordFound { name, password } => {
                    self.log(format!("  НАЙДЕН пароль для {}: {}", name, password));
                    self.processed += 1;
                }
                bruteforce::Message::NotFound { name } => {
                    self.log(format!("  Пароль не найден: {}", name));
                    self.processed += 1;
                }
                bruteforce::Message::Error { name, error } => {
                    self.log(format!("  Ошибка [{}]: {}", name, error));
                }
                bruteforce::Message::Extracted { name } => {
                    self.log(format!("  Распакован: {}", name));
                }
                bruteforce::Message::Done => {
                    self.running = false;
                    self.cancel_flag = None;
                    self.log("Готово!".into());
                }
            }
        }
    }
}

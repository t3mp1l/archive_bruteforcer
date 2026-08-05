use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

use crossbeam_channel::Sender;

use crate::archive::{self, ArchiveFormat};
use crate::scanner;

#[derive(Debug, Clone)]
pub enum Message {
    StartArchive { total: usize, name: String },
    PasswordFound { name: String, password: String },
    NotFound { name: String },
    Error { name: String, error: String },
    Extracted { name: String },
    Done,
}

pub struct Config {
    pub archive_dir: PathBuf,
    pub password_file: PathBuf,
    pub output_dir: PathBuf,
    pub num_threads: usize,
    pub delete_after: bool,
}

pub fn run(config: Config, sender: Sender<Message>) -> Arc<AtomicBool> {
    let cancel = Arc::new(AtomicBool::new(false));
    let cancel_clone = cancel.clone();
    thread::spawn(move || worker(config, sender, cancel_clone));
    cancel
}

fn worker(config: Config, sender: Sender<Message>, cancel: Arc<AtomicBool>) {
    let passwords = match fs::read_to_string(&config.password_file) {
        Ok(s) => s.lines().map(str::to_string).collect::<Vec<_>>(),
        Err(e) => {
            let _ = sender.send(Message::Error {
                name: "passwords".into(),
                error: format!("Не удалось прочитать файл паролей: {}", e),
            });
            let _ = sender.send(Message::Done);
            return;
        }
    };

    if passwords.is_empty() {
        let _ = sender.send(Message::Error {
            name: "passwords".into(),
            error: "Файл паролей пуст".into(),
        });
        let _ = sender.send(Message::Done);
        return;
    }

    let archives = scanner::scan_archives(&config.archive_dir);
    let total = archives.len();

    if total == 0 {
        let _ = sender.send(Message::Error {
            name: "archives".into(),
            error: "Архивы не найдены".into(),
        });
        let _ = sender.send(Message::Done);
        return;
    }

    for archive_path in &archives {
        if cancel.load(Ordering::Relaxed) {
            break;
        }

        let name = archive_path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        let _ = sender.send(Message::StartArchive { total, name: name.clone() });

        let format = match archive::detect_format(archive_path) {
            Some(f) => f,
            None => continue,
        };

        match try_passwords(archive_path, format, &passwords, config.num_threads, &cancel) {
            Some(password) => {
                let _ = sender.send(Message::PasswordFound {
                    name: name.clone(),
                    password: password.clone(),
                });

                let stem = archive_path
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                let out_dir = config.output_dir.join(&stem);

                match archive::extract(archive_path, &password, &out_dir, format) {
                    Ok(()) => {
                        if config.delete_after {
                            let _ = fs::remove_file(archive_path);
                        }
                        let _ = sender.send(Message::Extracted { name });
                    }
                    Err(e) => {
                        let _ = sender.send(Message::Error {
                            name,
                            error: format!("Ошибка распаковки: {}", e),
                        });
                    }
                }
            }
            None => {
                if !cancel.load(Ordering::Relaxed) {
                    let _ = sender.send(Message::NotFound { name });
                }
            }
        }
    }

    let _ = sender.send(Message::Done);
}

fn try_passwords(
    path: &Path,
    format: ArchiveFormat,
    passwords: &[String],
    num_threads: usize,
    global_cancel: &AtomicBool,
) -> Option<String> {
    let found = Arc::new(AtomicBool::new(false));
    let result: Arc<parking_lot::Mutex<Option<String>>> = Arc::new(parking_lot::Mutex::new(None));

    let chunk_size = passwords.len().div_ceil(num_threads);

    thread::scope(|s| {
        for chunk in passwords.chunks(chunk_size) {
            let found = found.clone();
            let result = result.clone();
            let path = path.to_path_buf();

            s.spawn(move || {
                for password in chunk {
                    if found.load(Ordering::Relaxed) || global_cancel.load(Ordering::Relaxed) {
                        return;
                    }
                    if archive::test_password(&path, password, format) {
                        found.store(true, Ordering::Relaxed);
                        *result.lock() = Some(password.clone());
                        return;
                    }
                }
            });
        }
    });

    Arc::try_unwrap(result).unwrap().into_inner()
}

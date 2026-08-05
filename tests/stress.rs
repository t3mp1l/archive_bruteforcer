use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::Instant;

fn archives_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("test_data")
        .join("archives")
}

fn passwords_file() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("test_data")
        .join("passwords.txt")
}

fn output_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("test_data")
        .join("output_test")
}

// ---------- archive::detect_format ----------

#[test]
fn detect_zip() {
    use archive_bruteforcer::archive;
    assert_eq!(
        archive::detect_format(Path::new("foo.zip")),
        Some(archive::ArchiveFormat::Zip)
    );
}

#[test]
fn detect_rar() {
    use archive_bruteforcer::archive;
    assert_eq!(
        archive::detect_format(Path::new("foo.RAR")),
        Some(archive::ArchiveFormat::Rar)
    );
}

#[test]
fn detect_7z() {
    use archive_bruteforcer::archive;
    assert_eq!(
        archive::detect_format(Path::new("foo.7z")),
        Some(archive::ArchiveFormat::SevenZ)
    );
}

#[test]
fn detect_unknown() {
    use archive_bruteforcer::archive;
    assert!(archive::detect_format(Path::new("foo.tar")).is_none());
    assert!(archive::detect_format(Path::new("foo.gz")).is_none());
    assert!(archive::detect_format(Path::new("noext")).is_none());
}

// ---------- archive::test_password (ZIP) ----------

#[test]
fn zip_correct_password() {
    use archive_bruteforcer::archive::{self, ArchiveFormat};
    let path = archives_dir().join("archive_zip_1.zip");
    assert!(archive::test_password(&path, "secret123", ArchiveFormat::Zip));
}

#[test]
fn zip_wrong_password() {
    use archive_bruteforcer::archive::{self, ArchiveFormat};
    let path = archives_dir().join("archive_zip_1.zip");
    assert!(!archive::test_password(&path, "wrongpass", ArchiveFormat::Zip));
}

#[test]
fn zip_empty_password() {
    use archive_bruteforcer::archive::{self, ArchiveFormat};
    let path = archives_dir().join("archive_zip_1.zip");
    assert!(!archive::test_password(&path, "", ArchiveFormat::Zip));
}

#[test]
fn zip2_correct_password() {
    use archive_bruteforcer::archive::{self, ArchiveFormat};
    let path = archives_dir().join("archive_zip_2.zip");
    assert!(archive::test_password(&path, "P@ssw0rd!", ArchiveFormat::Zip));
}

#[test]
fn zip3_correct_password() {
    use archive_bruteforcer::archive::{self, ArchiveFormat};
    let path = archives_dir().join("archive_zip_3.zip");
    assert!(archive::test_password(&path, "qwerty777", ArchiveFormat::Zip));
}

// ---------- archive::test_password (7z) ----------

#[test]
fn sevenz_correct_password() {
    use archive_bruteforcer::archive::{self, ArchiveFormat};
    let path = archives_dir().join("archive_7z_1.7z");
    assert!(archive::test_password(&path, "dragon99", ArchiveFormat::SevenZ));
}

#[test]
fn sevenz_wrong_password() {
    use archive_bruteforcer::archive::{self, ArchiveFormat};
    let path = archives_dir().join("archive_7z_1.7z");
    assert!(!archive::test_password(&path, "badpass", ArchiveFormat::SevenZ));
}

#[test]
fn sevenz2_correct_password() {
    use archive_bruteforcer::archive::{self, ArchiveFormat};
    let path = archives_dir().join("archive_7z_2.7z");
    assert!(archive::test_password(&path, "MyPass2024", ArchiveFormat::SevenZ));
}

// ---------- archive::extract (ZIP) ----------

#[test]
fn zip_extract() {
    use archive_bruteforcer::archive::{self, ArchiveFormat};
    let path = archives_dir().join("archive_zip_1.zip");
    let out = output_dir().join("extract_zip1");
    let _ = std::fs::remove_dir_all(&out);

    let r = archive::extract(&path, "secret123", &out, ArchiveFormat::Zip);
    assert!(r.is_ok(), "extract failed: {:?}", r);
    // должны появиться файлы
    let count = std::fs::read_dir(&out)
        .unwrap()
        .filter_map(|e| e.ok())
        .count();
    assert!(count > 0, "output dir is empty after extract");
    let _ = std::fs::remove_dir_all(&out);
}

#[test]
fn zip_extract_wrong_password_fails() {
    use archive_bruteforcer::archive::{self, ArchiveFormat};
    let path = archives_dir().join("archive_zip_1.zip");
    let out = output_dir().join("extract_zip1_bad");
    let _ = std::fs::remove_dir_all(&out);

    let r = archive::extract(&path, "notthepassword", &out, ArchiveFormat::Zip);
    // с неверным паролем распаковка должна вернуть ошибку
    assert!(r.is_err(), "expected error for wrong password");
    let _ = std::fs::remove_dir_all(&out);
}

// ---------- archive::extract (7z) ----------

#[test]
fn sevenz_extract() {
    use archive_bruteforcer::archive::{self, ArchiveFormat};
    let path = archives_dir().join("archive_7z_1.7z");
    let out = output_dir().join("extract_7z1");
    let _ = std::fs::remove_dir_all(&out);

    let r = archive::extract(&path, "dragon99", &out, ArchiveFormat::SevenZ);
    assert!(r.is_ok(), "extract failed: {:?}", r);
    let _ = std::fs::remove_dir_all(&out);
}

// ---------- scanner ----------

#[test]
fn scanner_finds_all_archives() {
    use archive_bruteforcer::scanner;
    let found = scanner::scan_archives(&archives_dir());
    assert_eq!(found.len(), 5, "expected 5 archives, got {}: {:?}", found.len(), found);
}

#[test]
fn scanner_empty_dir() {
    use archive_bruteforcer::scanner;
    let tmp = std::env::temp_dir().join("brute_test_empty_dir");
    let _ = std::fs::create_dir_all(&tmp);
    let found = scanner::scan_archives(&tmp);
    assert!(found.is_empty());
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn scanner_recursive() {
    use archive_bruteforcer::scanner;
    // создаём вложенную структуру с архивом
    let tmp = std::env::temp_dir().join("brute_test_recursive");
    let sub = tmp.join("sub").join("deep");
    let _ = std::fs::create_dir_all(&sub);

    // копируем один архив вглубь
    let src = archives_dir().join("archive_zip_1.zip");
    let dst = sub.join("nested.zip");
    std::fs::copy(&src, &dst).unwrap();

    let found = scanner::scan_archives(&tmp);
    assert_eq!(found.len(), 1, "expected nested archive to be found");
    let _ = std::fs::remove_dir_all(&tmp);
}

// ---------- параллельный перебор (stress) ----------

/// Проверяем что при параллельном тестировании одного и того же архива
/// разными паролями нет data races (запускаем много потоков).
#[test]
fn parallel_no_races() {
    use archive_bruteforcer::archive::{self, ArchiveFormat};
    use std::thread;

    let path = archives_dir().join("archive_zip_1.zip");
    let passwords = vec!["wrong1", "wrong2", "wrong3", "secret123", "wrong4", "wrong5"];

    let handles: Vec<_> = passwords
        .iter()
        .map(|pw| {
            let p = path.clone();
            let pw = pw.to_string();
            thread::spawn(move || archive::test_password(&p, &pw, ArchiveFormat::Zip))
        })
        .collect();

    let results: Vec<bool> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    // только "secret123" (индекс 3) должен вернуть true
    let trues: usize = results.iter().filter(|&&b| b).count();
    assert_eq!(trues, 1, "ровно один пароль должен подходить");
}

/// Параллельный тест на 7z — проверяем отсутствие коллизий temp-директорий.
#[test]
fn sevenz_parallel_no_collision() {
    use archive_bruteforcer::archive::{self, ArchiveFormat};
    use std::thread;

    let path = archives_dir().join("archive_7z_2.7z");
    // несколько потоков одновременно тестируют один архив с разными паролями
    let passwords = vec!["bad1", "bad2", "bad3", "bad4", "MyPass2024", "bad5", "bad6", "bad7"];

    let handles: Vec<_> = passwords
        .iter()
        .map(|pw| {
            let p = path.clone();
            let pw = pw.to_string();
            thread::spawn(move || archive::test_password(&p, &pw, ArchiveFormat::SevenZ))
        })
        .collect();

    let results: Vec<bool> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    let trues: usize = results.iter().filter(|&&b| b).count();
    assert_eq!(trues, 1);
}

/// Полный цикл брутфорса через bruteforce::run — end-to-end тест.
#[test]
fn bruteforce_end_to_end() {
    use archive_bruteforcer::bruteforce;

    // временная папка для вывода
    let out = output_dir().join("e2e");
    let _ = std::fs::remove_dir_all(&out);

    let config = bruteforce::Config {
        archive_dir: archives_dir(),
        password_file: passwords_file(),
        output_dir: out.clone(),
        num_threads: 4,
        delete_after: false, // не удалять — тест-данные нужны для других тестов
    };

    let (tx, rx) = crossbeam_channel::unbounded();
    let _cancel = bruteforce::run(config, tx);

    let mut found_count = 0usize;
    let mut errors = vec![];

    for msg in rx {
        match msg {
            bruteforce::Message::PasswordFound { .. } => found_count += 1,
            bruteforce::Message::NotFound { name } => {
                errors.push(format!("not found: {name}"));
            }
            bruteforce::Message::Error { name, error } => {
                errors.push(format!("error [{name}]: {error}"));
            }
            bruteforce::Message::Done => break,
            _ => {}
        }
    }

    assert!(
        errors.is_empty(),
        "unexpected errors/not-found: {:?}",
        errors
    );
    // 5 архивов = 5 найденных паролей (RAR нет, только ZIP + 7z)
    assert_eq!(found_count, 5, "expected 5 passwords found, got {found_count}");

    let _ = std::fs::remove_dir_all(&out);
}

/// Тест скорости: 100 попыток неверного пароля на ZIP < 5 секунд.
#[test]
fn zip_speed_wrong_passwords() {
    use archive_bruteforcer::archive::{self, ArchiveFormat};
    let path = archives_dir().join("archive_zip_1.zip");
    let start = Instant::now();
    for i in 0..100 {
        let pw = format!("password{i}");
        archive::test_password(&path, &pw, ArchiveFormat::Zip);
    }
    let elapsed = start.elapsed();
    assert!(
        elapsed.as_secs() < 5,
        "100 ZIP attempts took {:?}, too slow",
        elapsed
    );
}

/// Флаг отмены должен остановить брутфорс.
#[test]
fn cancel_stops_bruteforce() {
    use archive_bruteforcer::bruteforce;

    let out = output_dir().join("cancel_test");
    let _ = std::fs::remove_dir_all(&out);

    let config = bruteforce::Config {
        archive_dir: archives_dir(),
        password_file: passwords_file(),
        output_dir: out.clone(),
        num_threads: 2,
        delete_after: false,
    };

    let (tx, rx) = crossbeam_channel::unbounded();
    let cancel = bruteforce::run(config, tx);

    // даём чуть-чуть поработать, потом отменяем
    std::thread::sleep(std::time::Duration::from_millis(50));
    cancel.store(true, Ordering::Relaxed);

    // ждём Done — без зависания
    let timeout = Instant::now();
    for msg in rx {
        if matches!(msg, bruteforce::Message::Done) {
            break;
        }
        assert!(
            timeout.elapsed().as_secs() < 30,
            "bruteforce did not stop within 30s after cancel"
        );
    }

    let _ = std::fs::remove_dir_all(&out);
}

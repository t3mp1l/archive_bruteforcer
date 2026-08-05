use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ArchiveFormat {
    Zip,
    Rar,
    SevenZ,
}

pub fn detect_format(path: &Path) -> Option<ArchiveFormat> {
    let ext = path.extension()?.to_str()?.to_lowercase();
    match ext.as_str() {
        "zip" => Some(ArchiveFormat::Zip),
        "rar" => Some(ArchiveFormat::Rar),
        "7z" => Some(ArchiveFormat::SevenZ),
        _ => None,
    }
}

pub fn test_password(path: &Path, password: &str, format: ArchiveFormat) -> bool {
    match format {
        ArchiveFormat::Zip => test_zip(path, password),
        ArchiveFormat::Rar => test_rar(path, password),
        ArchiveFormat::SevenZ => test_7z(path, password),
    }
}

pub fn extract(
    path: &Path,
    password: &str,
    output_dir: &Path,
    format: ArchiveFormat,
) -> Result<(), String> {
    match format {
        ArchiveFormat::Zip => extract_zip(path, password, output_dir),
        ArchiveFormat::Rar => extract_rar(path, password, output_dir),
        ArchiveFormat::SevenZ => extract_7z(path, password, output_dir),
    }
}

fn test_zip(path: &Path, password: &str) -> bool {
    let file = match fs::File::open(path) {
        Ok(f) => f,
        Err(_) => return false,
    };
    let mut archive = match zip::ZipArchive::new(file) {
        Ok(a) => a,
        Err(_) => return false,
    };

    for i in 0..archive.len() {
        match archive.by_index_decrypt(i, password.as_bytes()) {
            Ok(entry) if !entry.is_dir() => return true,
            Ok(_) => continue,
            Err(_) => return false,
        }
    }
    true
}

fn extract_zip(path: &Path, password: &str, output_dir: &Path) -> Result<(), String> {
    let file = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index_decrypt(i, password.as_bytes())
            .map_err(|e| e.to_string())?;

        let name = entry.name().to_string();
        let out_path = output_dir.join(&name);

        if entry.is_dir() {
            fs::create_dir_all(&out_path).map_err(|e| e.to_string())?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let mut out_file = fs::File::create(&out_path).map_err(|e| e.to_string())?;
            std::io::copy(&mut entry, &mut out_file).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn test_rar(path: &Path, password: &str) -> bool {
    use unrar::Archive;

    // open_for_listing не проверяет пароль для data-encrypted RAR,
    // поэтому единственный способ — попробовать реально распаковать
    let tmp = temp_dir("rar");
    let result = Archive::with_password(path, password)
        .open_for_processing()
        .and_then(|a| a.extract_all(&tmp));
    let _ = fs::remove_dir_all(&tmp);

    match result {
        Ok(_) => true,
        Err(e) => {
            use unrar::error::Code;
            !matches!(e.code, Code::BadPassword | Code::MissingPassword | Code::BadData)
        }
    }
}

fn extract_rar(path: &Path, password: &str, output_dir: &Path) -> Result<(), String> {
    use unrar::Archive;

    fs::create_dir_all(output_dir).map_err(|e: std::io::Error| e.to_string())?;

    Archive::with_password(path, password)
        .open_for_processing()
        .map_err(|e| e.to_string())?
        .extract_all(output_dir)
        .map_err(|e| e.to_string())
}

fn test_7z(path: &Path, password: &str) -> bool {
    let tmp = temp_dir("7z");
    let pwd = sevenz_rust::Password::from(password);
    let ok = sevenz_rust::decompress_file_with_password(path, &tmp, pwd).is_ok();
    let _ = fs::remove_dir_all(&tmp);
    ok
}

fn extract_7z(path: &Path, password: &str, output_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(output_dir).map_err(|e: std::io::Error| e.to_string())?;
    let pwd = sevenz_rust::Password::from(password);
    sevenz_rust::decompress_file_with_password(path, output_dir, pwd)
        .map_err(|e| e.to_string())
}

// уникальная временная директория на случай параллельного запуска
fn temp_dir(prefix: &str) -> std::path::PathBuf {
    use std::thread;
    let tid: String = format!("{:?}", thread::current().id())
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect();
    std::env::temp_dir().join(format!("brute_{}_{}_{}",
        prefix, std::process::id(), tid))
}

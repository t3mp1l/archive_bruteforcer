use std::path::PathBuf;
use std::sync::atomic::Ordering;

use clap::Parser;

use archive_bruteforcer::bruteforce;

#[derive(Parser, Debug)]
#[command(name = "archive-bruteforcer", version, about = "Brute-force archive passwords (CLI mode)")]
pub struct CliArgs {
    #[arg(short = 'a', long = "archives", help = "Directory with archives")]
    pub archives: PathBuf,

    #[arg(short = 'p', long = "passwords", help = "Path to password list (one per line)")]
    pub passwords: PathBuf,

    #[arg(short = 'o', long = "output", help = "Output directory for extracted archives")]
    pub output: PathBuf,

    #[arg(short = 't', long = "threads", help = "Number of threads (default: CPU count)")]
    pub threads: Option<usize>,

    #[arg(long = "no-delete", help = "Don't delete archives after successful extraction")]
    pub no_delete: bool,
}

pub fn run() -> std::process::ExitCode {
    let args = CliArgs::parse();

    let num_threads = args.threads.unwrap_or_else(|| num_cpus::get().max(1));

    let config = bruteforce::Config {
        archive_dir: args.archives,
        password_file: args.passwords,
        output_dir: args.output,
        num_threads,
        delete_after: !args.no_delete,
    };

    println!("Archives:  {}", config.archive_dir.display());
    println!("Passwords: {}", config.password_file.display());
    println!("Output:    {}", config.output_dir.display());
    println!("Threads:   {}", config.num_threads);
    println!("Delete:    {}", config.delete_after);
    println!();

    let (sender, receiver) = crossbeam_channel::unbounded();
    let cancel = bruteforce::run(config, sender);

    let cancel_for_ctrlc = cancel.clone();
    let _ = ctrlc::set_handler(move || {
        eprintln!("\n[!] Interrupt received, stopping...");
        cancel_for_ctrlc.store(true, Ordering::Relaxed);
    });

    let mut processed = 0;
    let mut total = 0;
    let mut found_count = 0;
    let mut not_found_count = 0;
    let mut error_count = 0;

    for msg in receiver {
        match msg {
            bruteforce::Message::StartArchive { total: t, name } => {
                total = t;
                println!("[{}/{}] {}", processed + 1, total, name);
            }
            bruteforce::Message::PasswordFound { name, password } => {
                println!("    FOUND: {} -> {}", name, password);
                processed += 1;
                found_count += 1;
            }
            bruteforce::Message::NotFound { name } => {
                println!("    NOT FOUND: {}", name);
                processed += 1;
                not_found_count += 1;
            }
            bruteforce::Message::Error { name, error } => {
                eprintln!("    ERROR [{}]: {}", name, error);
                error_count += 1;
            }
            bruteforce::Message::Extracted { name } => {
                println!("    EXTRACTED: {}", name);
            }
            bruteforce::Message::Done => {
                break;
            }
        }
    }

    println!();
    println!("=== Summary ===");
    println!("Processed:  {}/{}", processed, total);
    println!("Found:      {}", found_count);
    println!("Not found:  {}", not_found_count);
    println!("Errors:     {}", error_count);

    if error_count > 0 && found_count == 0 {
        std::process::ExitCode::FAILURE
    } else {
        std::process::ExitCode::SUCCESS
    }
}

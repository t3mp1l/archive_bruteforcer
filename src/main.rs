mod app;
mod cli;

fn main() -> std::process::ExitCode {
    env_logger::init();

    if std::env::args().len() > 1 {
        return cli::run();
    }

    let wgpu_options = eframe::egui_wgpu::WgpuConfiguration {
        wgpu_setup: eframe::egui_wgpu::WgpuSetup::CreateNew(
            eframe::egui_wgpu::WgpuSetupCreateNew {
                native_adapter_selector: Some(std::sync::Arc::new(|adapters, _surface| {
                    if adapters.is_empty() {
                        return Err("No wgpu adapters available on this system".to_string());
                    }
                    let chosen = adapters
                        .iter()
                        .find(|a| {
                            a.get_info().device_type == eframe::wgpu::DeviceType::DiscreteGpu
                        })
                        .or_else(|| {
                            adapters.iter().find(|a| {
                                a.get_info().device_type
                                    == eframe::wgpu::DeviceType::IntegratedGpu
                            })
                        })
                        .unwrap_or(&adapters[0]);
                    log::info!("Selected wgpu adapter: {:?}", chosen.get_info());
                    Ok(chosen.clone())
                })),
                ..Default::default()
            },
        ),
        ..Default::default()
    };

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([600.0, 500.0])
            .with_title("Archive Bruteforcer"),
        wgpu_options,
        ..Default::default()
    };

    match eframe::run_native(
        "Archive Bruteforcer",
        options,
        Box::new(|_cc| Ok(Box::new(app::App::default()))),
    ) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("GUI error: {}", e);
            std::process::ExitCode::FAILURE
        }
    }
}

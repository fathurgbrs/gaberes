use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use anyhow::{Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use gaberes_core::{
    AmericasLauncherManifest, GaberesConfig, HostHardwareProfile, PerformancePreset,
};
use gaberes_gpu::GaberesGpuContext;
use gaberes_hle::{HleRuntimeSession, VK_F10};
use gaberes_vram::VramBudgetPlan;

#[derive(Parser, Debug)]
#[command(
    name = "victory",
    version = "1.0.0",
    about = "Gaberes Runner (victory.exe) — Custom High-Efficiency Runner for RTX 3050 Laptop 4GB"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum PresetArg {
    #[value(name = "rtx3050-60fps")]
    Rtx305060Fps,
    #[value(name = "rtx3050-30fps")]
    Rtx305030Fps,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Jalankan executable target dari Americas Launcher atau CLI
    Run {
        /// Path ke executable target (misal: game_scarlett_master.exe)
        game_exe: Option<PathBuf>,

        /// Flag eksekusi dari Americas Launcher (--execute)
        #[arg(long, default_value_t = false)]
        execute: bool,

        /// Profil performa target
        #[arg(long, value_enum, default_value_t = PresetArg::Rtx305060Fps)]
        preset: PresetArg,

        /// Batas keras VRAM dalam MiB (default: 3456 MiB untuk RTX 3050 4GB)
        #[arg(long)]
        vram_budget: Option<u64>,

        /// Tampilkan preview overlay Maroon di terminal saat standalone
        #[arg(long, default_value_t = false)]
        preview_overlay: bool,

        /// Argumen tambahan apa pun dari launcher/game diteruskan dengan aman
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        extra_args: Vec<String>,
    },
    /// Hasilkan file manifest & konfigurasi untuk integrasi Americas Launcher
    InitLauncher {
        #[arg(long, default_value = ".")]
        out_dir: PathBuf,
    },
    /// Tampilkan laporan alokasi VRAM 4GB & spillover RAM 32GB dalam format JSON
    Diagnose,
}

/// Menyalin seluruh shim DLL Scarlett/GDK ke direktori game
fn deploy_scarlett_shim_dlls(runner_dir: &Path, game_dir: &Path) {
    let dll_mappings = [
        ("xmem.dll", "xmem.dll"),
        ("d3d12_xs.dll", "d3d12_xs.dll"),
        ("chad.dll", "chad.dll"),
        ("xg_xs.dll", "xg.xs.dll"),
        ("xg_xs.dll", "xg_xs.dll"),
        ("xcrdapi.dll", "XCRDAPI.dll"),
        ("xapu.dll", "xapu.dll"),
        ("acphal.dll", "AcpHal.dll"),
    ];

    for (src_name, dst_name) in dll_mappings {
        let src = runner_dir.join(src_name);
        if src.exists() {
            let runner_alias = runner_dir.join(dst_name);
            if src != runner_alias {
                let _ = std::fs::copy(&src, &runner_alias);
            }

            let dst = game_dir.join(dst_name);
            match std::fs::copy(&src, &dst) {
                Ok(_) => println!("[Gaberes-GDK] Deployed shim DLL -> {}", dst.display()),
                Err(e) => eprintln!(
                    "[Gaberes-GDK] Peringatan: gagal menyalin {} ke {}: {}",
                    src.display(),
                    dst.display(),
                    e
                ),
            }
        }
    }
}

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .without_time()
        .init();

    let cli = Cli::parse();
    let hw = HostHardwareProfile::detect_or_default();
    let cfg_path = GaberesConfig::default_config_path();
    let mut cfg = GaberesConfig::load_or_create(&cfg_path, &hw)?;

    match cli.command.unwrap_or(Commands::Run {
        game_exe: None,
        execute: false,
        preset: PresetArg::Rtx305060Fps,
        vram_budget: None,
        preview_overlay: true,
        extra_args: Vec::new(),
    }) {
        Commands::Run {
            game_exe,
            execute,
            preset,
            vram_budget,
            preview_overlay,
            extra_args,
        } => {
            match preset {
                PresetArg::Rtx305060Fps => cfg.switch_preset(PerformancePreset::Rtx3050Laptop60Fps),
                PresetArg::Rtx305030Fps => {
                    cfg.switch_preset(PerformancePreset::Rtx3050Laptop30FpsLocked)
                }
            }
            if let Some(budget) = vram_budget {
                cfg.vram_hard_budget_mb = budget.clamp(2800, 3800);
            }

            let gpu = GaberesGpuContext::initialize(cfg.clone());
            let mut session = HleRuntimeSession::bootstrap(hw.clone(), cfg.clone());

            println!("==================================================================");
            println!("  GABERES RUNNER v{} — MAROON EDITION", cfg.runner_version);
            println!("  Host   : {} ({})", hw.laptop_model, hw.cpu_name);
            println!("  GPU    : {} ({} MB GDDR6)", hw.gpu_name, hw.dedicated_vram_mb);
            println!(
                "  RAM    : {} GB DDR4 (Spillover Pool: {} MB)",
                hw.system_ram_mb / 1024,
                cfg.system_ram_spillover_pool_mb
            );
            println!(
                "  Preset : {:?} -> Target {} FPS ({})",
                cfg.preset,
                cfg.target_fps,
                cfg.upscale_mode.label()
            );
            println!(
                "  VRAM   : {} MB / {} MB Hard Cap (4GB Safe)",
                gpu.vram_plan.estimated_total_vram_mb,
                gpu.vram_plan.usable_vram_target_mb
            );
            println!("  Hotkeys: [F9] Perf HUD | [F10] Settings Menu | [F8] 60/30 FPS");
            println!("==================================================================");

            if let Some(exe) = game_exe {
                let forwarded_args: Vec<String> = extra_args
                    .into_iter()
                    .filter(|arg| arg != "--execute")
                    .collect();

                println!(
                    "[Gaberes] Meluncurkan target executable (execute={}): {}",
                    execute,
                    exe.display()
                );

                let runner_dir = std::env::current_exe()
                    .ok()
                    .and_then(|p| p.parent().map(|d| d.to_path_buf()));

                if let Some(game_dir) = exe.parent() {
                    let local_cfg = game_dir.join("gaberes.config.json");
                    let _ = cfg.save(&local_cfg);

                    if let Some(ref r_dir) = runner_dir {
                        deploy_scarlett_shim_dlls(r_dir, game_dir);
                    }
                }

                let mut cmd = Command::new(&exe);
                if let Some(game_dir) = exe.parent() {
                    if game_dir.exists() {
                        cmd.current_dir(game_dir);
                    }
                }

                if let Some(ref r_dir) = runner_dir {
                    let existing_path = std::env::var_os("PATH").unwrap_or_default();
                    let mut paths = vec![r_dir.clone()];
                    paths.extend(std::env::split_paths(&existing_path));
                    if let Ok(joined) = std::env::join_paths(paths) {
                        cmd.env("PATH", joined);
                    }
                }

                cmd.args(&forwarded_args)
                    .env("GABERES_ACTIVE", "1")
                    .env("GABERES_THEME", "maroon")
                    .env("GABERES_VRAM_MB", cfg.vram_hard_budget_mb.to_string())
                    .env(
                        "GABERES_RAM_SPILLOVER_MB",
                        cfg.system_ram_spillover_pool_mb.to_string(),
                    )
                    .env("GABERES_TARGET_FPS", cfg.target_fps.to_string())
                    .env("GABERES_UPSCALE_MODE", cfg.upscale_mode.label())
                    .env("GABERES_DISABLE_RT", if cfg.disable_ray_tracing { "1" } else { "0" })
                    .env("GABERES_NVIDIA_REFLEX", if cfg.nvidia_reflex { "1" } else { "0" })
                    .stdin(Stdio::inherit())
                    .stdout(Stdio::inherit())
                    .stderr(Stdio::inherit());

                let mut child = cmd.spawn().with_context(|| {
                    format!(
                        "Gagal menjalankan executable target: {}",
                        exe.display()
                    )
                })?;

                let status = child
                    .wait()
                    .context("Gagal menunggu proses target selesai")?;

                println!(
                    "[Gaberes] Proses selesai dengan status: {}",
                    status
                );

                if let Some(code) = status.code() {
                    std::process::exit(code);
                }
            } else {
                println!("[Gaberes] Mode Standalone / Launcher Ready (menunggu argumen game_exe).");
                if preview_overlay {
                    session.handle_hotkey(VK_F10);
                    println!("
{}", session.overlay.render_hud_preview(&session.config));
                }
            }
        }
        Commands::InitLauncher { out_dir } => {
            std::fs::create_dir_all(&out_dir)?;
            let manifest = AmericasLauncherManifest::generate_default();
            let manifest_path = out_dir.join("runner.manifest.json");
            std::fs::write(&manifest_path, serde_json::to_string_pretty(&manifest)?)?;

            let config_out = out_dir.join("gaberes.config.json");
            cfg.save(&config_out)?;

            println!("Berhasil membuat file integrasi Americas Launcher:");
            println!(" - {}", manifest_path.display());
            println!(" - {}", config_out.display());
        }
        Commands::Diagnose => {
            let plan = VramBudgetPlan::compute(&cfg);
            println!("{}", serde_json::to_string_pretty(&plan)?);
        }
    }

    Ok(())
}

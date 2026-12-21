pub mod theme;

use gaberes_core::{GaberesConfig, HostHardwareProfile, PerformancePreset};
use gaberes_vram::VramBudgetPlan;
pub use theme::{MaroonTheme, Rgb};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PerfOverlayMode {
    Off,
    Compact,
    Full,
}

impl PerfOverlayMode {
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Compact,
            Self::Compact => Self::Full,
            Self::Full => Self::Off,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MenuOptionRow {
    pub key: &'static str,
    pub label: &'static str,
    pub value: String,
    pub badge: Option<&'static str>,
    pub description: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    Performance4Gb,
    GraphicsUpscaling,
    DisplayFpsCap,
    ControlsHotkeys,
}

impl SettingsTab {
    pub const ALL: [Self; 4] = [
        Self::Performance4Gb,
        Self::GraphicsUpscaling,
        Self::DisplayFpsCap,
        Self::ControlsHotkeys,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Performance4Gb => "RTX 3050 4GB",
            Self::GraphicsUpscaling => "Graphics",
            Self::DisplayFpsCap => "Display & FPS",
            Self::ControlsHotkeys => "Hotkeys",
        }
    }
}

#[derive(Debug, Clone)]
pub struct GaberesOverlayState {
    pub brand_title: String,
    pub version: String,
    pub theme: MaroonTheme,
    pub perf_mode: PerfOverlayMode,
    pub settings_open: bool,
    pub active_tab: SettingsTab,
    pub selected_row: usize,
    pub current_fps: f32,
    pub frame_time_ms: f32,
    pub one_percent_low_fps: f32,
    pub vram_used_mb: u64,
    pub vram_budget_mb: u64,
    pub ram_used_gb: f32,
    pub ram_total_gb: f32,
    pub gpu_busy_percent: u32,
    pub cpu_busy_percent: u32,
    pub status_banner: Option<String>,
}

impl GaberesOverlayState {
    pub fn new(cfg: &GaberesConfig, hw: &HostHardwareProfile, plan: &VramBudgetPlan) -> Self {
        Self {
            brand_title: "GABERES".to_string(),
            version: cfg.runner_version.clone(),
            theme: MaroonTheme::GABERES_MAROON,
            perf_mode: PerfOverlayMode::Full,
            settings_open: false,
            active_tab: SettingsTab::Performance4Gb,
            selected_row: 0,
            current_fps: cfg.target_fps as f32,
            frame_time_ms: 1000.0 / (cfg.target_fps.max(1) as f32),
            one_percent_low_fps: (cfg.target_fps as f32) * 0.90,
            vram_used_mb: plan.estimated_total_vram_mb,
            vram_budget_mb: plan.usable_vram_target_mb,
            ram_used_gb: 11.4,
            ram_total_gb: (hw.system_ram_mb as f32) / 1024.0,
            gpu_busy_percent: 82,
            cpu_busy_percent: 34,
            status_banner: Some(format!(
                "Profil Aktif: {} | Target {} FPS | RTX 3050 4GB Safe Mode",
                hw.laptop_model, cfg.target_fps
            )),
        }
    }

    pub fn on_press_f9(&mut self) {
        self.perf_mode = self.perf_mode.next();
    }

    pub fn on_press_f10(&mut self) {
        self.settings_open = !self.settings_open;
    }

    pub fn on_press_f8(&mut self, cfg: &mut GaberesConfig, plan: &mut VramBudgetPlan) {
        let next = match cfg.preset {
            PerformancePreset::Rtx3050Laptop60Fps => PerformancePreset::Rtx3050Laptop30FpsLocked,
            PerformancePreset::Rtx3050Laptop30FpsLocked => PerformancePreset::Rtx3050Laptop60Fps,
        };
        cfg.switch_preset(next);
        *plan = VramBudgetPlan::compute(cfg);
        self.vram_used_mb = plan.estimated_total_vram_mb;
        self.vram_budget_mb = plan.usable_vram_target_mb;
        self.current_fps = cfg.target_fps as f32;
        self.frame_time_ms = 1000.0 / (cfg.target_fps as f32);
        self.status_banner = Some(format!(
            "Mode diganti ke {:?} ({} FPS Target, {})",
            cfg.preset,
            cfg.target_fps,
            cfg.upscale_mode.label()
        ));
    }

    pub fn build_tab_rows(&self, cfg: &GaberesConfig) -> Vec<MenuOptionRow> {
        match self.active_tab {
            SettingsTab::Performance4Gb => vec![
                MenuOptionRow {
                    key: "preset",
                    label: "Profil Hardware",
                    value: match cfg.preset {
                        PerformancePreset::Rtx3050Laptop60Fps => "RTX 3050 4GB — 60 FPS Target".into(),
                        PerformancePreset::Rtx3050Laptop30FpsLocked => "RTX 3050 4GB — 30 FPS Locked".into(),
                    },
                    badge: Some("WAJIB 4GB"),
                    description: "Mengatur seluruh pipeline agar VRAM terkunci di bawah 3.45 GB tanpa spillover stutter.",
                },
                MenuOptionRow {
                    key: "vram_budget",
                    label: "Batas Keras VRAM",
                    value: format!("{} MB / 4096 MB", cfg.vram_hard_budget_mb),
                    badge: Some("SAFE"),
                    description: "Menyisakan ~640 MB VRAM untuk Windows DWM agar tidak drop ke 11-15 FPS.",
                },
                MenuOptionRow {
                    key: "ram_spillover",
                    label: "32GB DDR4 Spillover Cache",
                    value: format!("{} MB Aktif", cfg.system_ram_spillover_pool_mb),
                    badge: Some("32GB RAM"),
                    description: "Memanfaatkan 32 GB RAM dual-channel Ryzen 7 5800H untuk cache aset non-kritis.",
                },
                MenuOptionRow {
                    key: "rt",
                    label: "Ray Tracing / DXR",
                    value: if cfg.disable_ray_tracing { "Off (Hemat 450 MB)".into() } else { "On".into() },
                    badge: Some("RECOMMENDED"),
                    description: "Menonaktifkan BVH RT agar Tensor Core RTX 3050 fokus 100% ke NVIDIA DLSS.",
                },
            ],
            SettingsTab::GraphicsUpscaling => vec![
                MenuOptionRow {
                    key: "upscaler",
                    label: "NVIDIA DLSS Mode",
                    value: cfg.upscale_mode.label().into(),
                    badge: Some("TENSOR"),
                    description: "Render internal 540p/626p di-upscale ke 1920x1080 untuk menjaga 60 FPS.",
                },
                MenuOptionRow {
                    key: "textures",
                    label: "Texture Mip Cap",
                    value: format!("{:?}", cfg.texture_tier),
                    badge: Some("4GB TUNED"),
                    description: "Membatasi resolusi tekstur maksimal agar tidak melebihi kapasitas VRAM 4 GB GDDR6.",
                },
                MenuOptionRow {
                    key: "reflex",
                    label: "NVIDIA Reflex Low Latency",
                    value: if cfg.nvidia_reflex { "On + Boost".into() } else { "Off".into() },
                    badge: None,
                    description: "Meminimalkan input lag saat GPU RTX 3050 berada di utilisasi 85-99%.",
                },
            ],
            SettingsTab::DisplayFpsCap => vec![
                MenuOptionRow {
                    key: "fps_cap",
                    label: "Target Frame Rate",
                    value: format!("{} FPS ({:.2} ms)", cfg.target_fps, 1000.0 / cfg.target_fps.max(1) as f32),
                    badge: Some("PACED"),
                    description: "Pilih 60 FPS untuk gameplay mulus atau 30 FPS Locked untuk kestabilan penuh.",
                },
                MenuOptionRow {
                    key: "resolution",
                    label: "Output Resolusi Layar",
                    value: "1920 x 1080 (15.6-inch FHD)".into(),
                    badge: None,
                    description: "Resolusi native layar Lenovo IdeaPad Gaming 3 15ACH6.",
                },
                MenuOptionRow {
                    key: "theme",
                    label: "Warna Overlay HUD",
                    value: "Gaberes Maroon (#9B1B30)".into(),
                    badge: Some("MAROON"),
                    description: "Tema eksklusif Gaberes Maroon dengan kontras tinggi.",
                },
            ],
            SettingsTab::ControlsHotkeys => vec![
                MenuOptionRow {
                    key: "hk_f9",
                    label: "Toggle Performance Overlay",
                    value: "F9".into(),
                    badge: None,
                    description: "Ganti mode panel FPS Gaberes (Off -> Compact -> Full).",
                },
                MenuOptionRow {
                    key: "hk_f10",
                    label: "Buka / Tutup Menu Settings",
                    value: "F10".into(),
                    badge: None,
                    description: "Membuka panel pengaturan Gaberes Maroon di dalam game.",
                },
                MenuOptionRow {
                    key: "hk_f8",
                    label: "Quick Switch 60 FPS / 30 FPS",
                    value: "F8".into(),
                    badge: None,
                    description: "Berpindah cepat antara mode 60 FPS Performance dan 30 FPS Locked.",
                },
            ],
        }
    }

    pub fn render_hud_preview(&self, cfg: &GaberesConfig) -> String {
        let mut out = String::new();
        let accent = self.theme.accent.to_css_hex();
        let bg = self.theme.bg.to_css_hex();

        if self.perf_mode != PerfOverlayMode::Off {
            out.push_str(&format!(
                "┌──────────────────────────────────────────────────────────┐
                 │ [■] GABERES v{}   [Theme: MAROON {} / {}] │
                 ├──────────────────────────────────────────────────────────┤
                 │  {:.0} FPS  ({:.2} ms)   |   1% Low: {:.0} FPS                │
                 │  Render: {} -> 1920x1080                   │
",
                self.version,
                accent,
                bg,
                self.current_fps,
                self.frame_time_ms,
                self.one_percent_low_fps,
                cfg.upscale_mode.label()
            ));
            if self.perf_mode == PerfOverlayMode::Full {
                out.push_str(&format!(
                    "├──────────────────────────────────────────────────────────┤
                     │  GPU (RTX 3050 4GB): {:>2}%   |   CPU (R7 5800H): {:>2}%      │
                     │  VRAM: {:.2} / {:.2} GB  [SAFE < 3.45 GB HARD CAP]          │
                     │  RAM : {:.1} / {:.1} GB  [32GB DDR4 Spillover Active]     │
",
                    self.gpu_busy_percent,
                    self.cpu_busy_percent,
                    self.vram_used_mb as f32 / 1024.0,
                    self.vram_budget_mb as f32 / 1024.0,
                    self.ram_used_gb,
                    self.ram_total_gb
                ));
            }
            out.push_str("└──────────────────────────────────────────────────────────┘
");
        }

        if self.settings_open {
            out.push_str(&format!(
                "
╔════════════════════════════════════════════════════════════════════════════╗
                 ║ [■] GABERES SETTINGS (F10) — MAROON EDITION ({})                     ║
                 ╠════════════════════════════════════════════════════════════════════════════╣
                 ║ Tabs: [RTX 3050 4GB] | Graphics | Display & FPS | Hotkeys                  ║
                 ╠════════════════════════════════════════════════════════════════════════════╣
",
                accent
            ));
            for (idx, row) in self.build_tab_rows(cfg).iter().enumerate() {
                let cursor = if idx == self.selected_row { "▶" } else { " " };
                let badge = row.badge.map(|b| format!(" [{b}]")).unwrap_or_default();
                out.push_str(&format!(
                    "║ {cursor} {:<28} {:<30}{} ║
",
                    row.label, row.value, badge
                ));
            }
            out.push_str(
                "╠════════════════════════════════════════════════════════════════════════════╣
                 ║ [F8] Switch 60/30 FPS   [F9] Perf HUD   [F10/ESC] Close                    ║
                 ╚════════════════════════════════════════════════════════════════════════════╝
",
            );
        }

        out
    }
}

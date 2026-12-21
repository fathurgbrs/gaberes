use std::path::{Path, PathBuf};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use crate::hardware::HostHardwareProfile;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PerformancePreset {
    Rtx3050Laptop60Fps,
    Rtx3050Laptop30FpsLocked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UpscaleMode {
    DlssUltraPerformance,
    DlssPerformance,
    DlssBalanced,
    DlssQuality,
    Fsr3Quality,
    Native,
}

impl UpscaleMode {
    pub fn scale_factor(self) -> f32 {
        match self {
            Self::DlssUltraPerformance => 0.333,
            Self::DlssPerformance => 0.500,
            Self::DlssBalanced => 0.580,
            Self::DlssQuality => 0.667,
            Self::Fsr3Quality => 0.667,
            Self::Native => 1.000,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::DlssUltraPerformance => "DLSS Ultra Perf (360p)",
            Self::DlssPerformance => "DLSS Performance (540p)",
            Self::DlssBalanced => "DLSS Balanced (626p)",
            Self::DlssQuality => "DLSS Quality (720p)",
            Self::Fsr3Quality => "FSR 3 Quality (720p)",
            Self::Native => "Native (1080p)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextureTier {
    Compact4Gb,
    Balanced4Gb,
    High8Gb,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GaberesConfig {
    pub runner_name: String,
    pub runner_version: String,
    pub preset: PerformancePreset,
    pub target_fps: u32,
    pub upscale_mode: UpscaleMode,
    pub texture_tier: TextureTier,
    pub vram_hard_budget_mb: u64,
    pub system_ram_spillover_pool_mb: u64,
    pub disable_ray_tracing: bool,
    pub nvidia_reflex: bool,
    pub shader_worker_threads: u32,
    pub overlay_theme: String,
    pub overlay_opacity: u32,
    pub overlay_position: String,
}

impl GaberesConfig {
    pub fn optimal_for_hardware(hw: &HostHardwareProfile) -> Self {
        if hw.is_4gb_rtx_laptop {
            Self {
                runner_name: "Gaberes".to_string(),
                runner_version: "1.0.0-rtx3050-4gb".to_string(),
                preset: PerformancePreset::Rtx3050Laptop60Fps,
                target_fps: 60,
                upscale_mode: UpscaleMode::DlssPerformance,
                texture_tier: TextureTier::Compact4Gb,
                vram_hard_budget_mb: 3456,
                system_ram_spillover_pool_mb: 6144,
                disable_ray_tracing: true,
                nvidia_reflex: true,
                shader_worker_threads: 12,
                overlay_theme: "maroon".to_string(),
                overlay_opacity: 85,
                overlay_position: "top-left".to_string(),
            }
        } else {
            Self {
                runner_name: "Gaberes".to_string(),
                runner_version: "1.0.0".to_string(),
                preset: PerformancePreset::Rtx3050Laptop60Fps,
                target_fps: 60,
                upscale_mode: UpscaleMode::DlssQuality,
                texture_tier: TextureTier::High8Gb,
                vram_hard_budget_mb: hw.dedicated_vram_mb.saturating_sub(800),
                system_ram_spillover_pool_mb: 4096,
                disable_ray_tracing: false,
                nvidia_reflex: true,
                shader_worker_threads: 12,
                overlay_theme: "maroon".to_string(),
                overlay_opacity: 85,
                overlay_position: "top-left".to_string(),
            }
        }
    }

    pub fn switch_preset(&mut self, preset: PerformancePreset) {
        self.preset = preset;
        match preset {
            PerformancePreset::Rtx3050Laptop60Fps => {
                self.target_fps = 60;
                self.upscale_mode = UpscaleMode::DlssPerformance;
                self.texture_tier = TextureTier::Compact4Gb;
                self.vram_hard_budget_mb = 3456;
                self.disable_ray_tracing = true;
            }
            PerformancePreset::Rtx3050Laptop30FpsLocked => {
                self.target_fps = 30;
                self.upscale_mode = UpscaleMode::DlssBalanced;
                self.texture_tier = TextureTier::Balanced4Gb;
                self.vram_hard_budget_mb = 3584;
                self.disable_ray_tracing = true;
            }
        }
    }

    pub fn load_or_create(path: &Path, hw: &HostHardwareProfile) -> Result<Self> {
        if path.exists() {
            let raw = std::fs::read_to_string(path)
                .with_context(|| format!("Gagal membaca config {}", path.display()))?;
            let cfg: Self = serde_json::from_str(&raw)
                .with_context(|| format!("Format JSON tidak valid di {}", path.display()))?;
            Ok(cfg)
        } else {
            let cfg = Self::optimal_for_hardware(hw);
            cfg.save(path)?;
            Ok(cfg)
        }
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(path, json)?;
        Ok(())
    }

    pub fn default_config_path() -> PathBuf {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("gaberes.config.json")))
            .unwrap_or_else(|| PathBuf::from("gaberes.config.json"))
    }
}

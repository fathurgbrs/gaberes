use gaberes_core::{GaberesConfig, TextureTier, UpscaleMode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VramPoolAllocation {
    pub name: String,
    pub allocated_mb: u64,
    pub budget_mb: u64,
    pub resident_in_vram: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VramBudgetPlan {
    pub physical_vram_mb: u64,
    pub os_driver_reserve_mb: u64,
    pub usable_vram_target_mb: u64,
    pub render_targets_mb: u64,
    pub dlss_buffers_mb: u64,
    pub shader_pipelines_mb: u64,
    pub texture_stream_pool_mb: u64,
    pub system_ram_spillover_mb: u64,
    pub estimated_total_vram_mb: u64,
    pub pools: Vec<VramPoolAllocation>,
}

impl VramBudgetPlan {
    pub fn compute(cfg: &GaberesConfig) -> Self {
        let physical_vram_mb: u64 = 4096;
        let os_driver_reserve_mb = physical_vram_mb.saturating_sub(cfg.vram_hard_budget_mb);
        let usable_vram_target_mb = cfg.vram_hard_budget_mb;

        let render_targets_mb = match cfg.upscale_mode {
            UpscaleMode::DlssUltraPerformance => 540,
            UpscaleMode::DlssPerformance => 680,
            UpscaleMode::DlssBalanced => 790,
            UpscaleMode::DlssQuality | UpscaleMode::Fsr3Quality => 910,
            UpscaleMode::Native => 1320,
        };

        let dlss_buffers_mb = match cfg.upscale_mode {
            UpscaleMode::Native | UpscaleMode::Fsr3Quality => 96,
            _ => 195,
        };

        let shader_pipelines_mb = 420;

        let fixed_vram = render_targets_mb + dlss_buffers_mb + shader_pipelines_mb;
        let max_tex_by_tier = match cfg.texture_tier {
            TextureTier::Compact4Gb => 1750,
            TextureTier::Balanced4Gb => 1950,
            TextureTier::High8Gb => 3600,
        };
        let texture_stream_pool_mb = usable_vram_target_mb
            .saturating_sub(fixed_vram)
            .min(max_tex_by_tier);

        let estimated_total_vram_mb = fixed_vram + texture_stream_pool_mb;
        let system_ram_spillover_mb = cfg.system_ram_spillover_pool_mb;

        let pools = vec![
            VramPoolAllocation {
                name: "Textures (Mip-Capped)".to_string(),
                allocated_mb: texture_stream_pool_mb,
                budget_mb: max_tex_by_tier,
                resident_in_vram: true,
            },
            VramPoolAllocation {
                name: "Render Targets".to_string(),
                allocated_mb: render_targets_mb,
                budget_mb: 950,
                resident_in_vram: true,
            },
            VramPoolAllocation {
                name: "Shaders & PSO".to_string(),
                allocated_mb: shader_pipelines_mb,
                budget_mb: 480,
                resident_in_vram: true,
            },
            VramPoolAllocation {
                name: "DLSS / Upscaler".to_string(),
                allocated_mb: dlss_buffers_mb,
                budget_mb: 240,
                resident_in_vram: true,
            },
            VramPoolAllocation {
                name: "32GB RAM Spillover".to_string(),
                allocated_mb: system_ram_spillover_mb / 3,
                budget_mb: system_ram_spillover_mb,
                resident_in_vram: false,
            },
        ];

        Self {
            physical_vram_mb,
            os_driver_reserve_mb,
            usable_vram_target_mb,
            render_targets_mb,
            dlss_buffers_mb,
            shader_pipelines_mb,
            texture_stream_pool_mb,
            system_ram_spillover_mb,
            estimated_total_vram_mb,
            pools,
        }
    }

    pub fn is_safe_for_4gb(&self) -> bool {
        self.estimated_total_vram_mb <= self.usable_vram_target_mb
    }

    pub fn pressure_ratio(&self, live_used_mb: u64) -> f32 {
        if self.usable_vram_target_mb == 0 {
            return 1.0;
        }
        (live_used_mb as f32 / self.usable_vram_target_mb as f32).clamp(0.0, 1.5)
    }
}

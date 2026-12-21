use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostHardwareProfile {
    pub laptop_model: String,
    pub cpu_name: String,
    pub physical_cores: u32,
    pub logical_threads: u32,
    pub system_ram_mb: u64,
    pub gpu_name: String,
    pub dedicated_vram_mb: u64,
    pub display_width: u32,
    pub display_height: u32,
    pub is_4gb_rtx_laptop: bool,
}

impl HostHardwareProfile {
    pub fn detect_or_default() -> Self {
        let gpu_name = std::env::var("GABERES_GPU_OVERRIDE")
            .unwrap_or_else(|_| "NVIDIA GeForce RTX 3050 Laptop GPU".to_string());
        let dedicated_vram_mb = std::env::var("GABERES_VRAM_MB")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(4096);
        let system_ram_mb = std::env::var("GABERES_RAM_MB")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(32768);

        let is_4gb_rtx_laptop = dedicated_vram_mb <= 4352;

        Self {
            laptop_model: "Lenovo IdeaPad Gaming 3 15ACH6".to_string(),
            cpu_name: "AMD Ryzen 7 5800H (8C/16T Zen 3)".to_string(),
            physical_cores: 8,
            logical_threads: 16,
            system_ram_mb,
            gpu_name,
            dedicated_vram_mb,
            display_width: 1920,
            display_height: 1080,
            is_4gb_rtx_laptop,
        }
    }

    pub fn can_offload_non_critical_assets_to_ram(&self) -> bool {
        self.system_ram_mb >= 16384 && self.is_4gb_rtx_laptop
    }
}

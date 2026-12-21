use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AmericasLauncherManifest {
    pub id: String,
    pub display_name: String,
    pub executable: String,
    pub version: String,
    pub author: String,
    pub architecture: String,
    pub supported_gpus: Vec<String>,
    pub min_vram_mb: u64,
    pub default_theme: String,
    pub bundled_runtime_dlls: Vec<String>,
    pub hotkeys: LauncherHotkeys,
    pub launch_args_template: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LauncherHotkeys {
    pub performance_overlay: String,
    pub settings_menu: String,
    pub toggle_fps_cap: String,
    pub dismiss_notice: String,
}

impl AmericasLauncherManifest {
    pub fn generate_default() -> Self {
        Self {
            id: "gaberes-runner-win64".to_string(),
            display_name: "Gaberes Runner (RTX 3050 4GB Edition)".to_string(),
            executable: "victory.exe".to_string(),
            version: "1.0.0".to_string(),
            author: "Fathur".to_string(),
            architecture: "x86_64-znver3".to_string(),
            supported_gpus: vec![
                "NVIDIA GeForce RTX 3050 Laptop GPU (4GB)".to_string(),
                "NVIDIA GeForce RTX 3050 Ti Laptop GPU (4GB)".to_string(),
                "NVIDIA GeForce RTX Series (4GB+)".to_string(),
            ],
            min_vram_mb: 4096,
            default_theme: "maroon".to_string(),
            bundled_runtime_dlls: vec![
                "xmem.dll".to_string(),
                "d3d12_xs.dll".to_string(),
                "chad.dll".to_string(),
                "xg.xs.dll".to_string(),
                "XCRDAPI.dll".to_string(),
                "xapu.dll".to_string(),
                "AcpHal.dll".to_string(),
            ],
            hotkeys: LauncherHotkeys {
                performance_overlay: "F9".to_string(),
                settings_menu: "F10".to_string(),
                toggle_fps_cap: "F8".to_string(),
                dismiss_notice: "F11".to_string(),
            },
            launch_args_template: vec![
                "run".to_string(),
                "--preset".to_string(),
                "rtx3050-60fps".to_string(),
                "--vram-budget".to_string(),
                "3456".to_string(),
                "{GAME_EXE}".to_string(),
                "--execute".to_string(),
            ],
        }
    }
}

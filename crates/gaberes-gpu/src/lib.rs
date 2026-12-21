use std::time::{Duration, Instant};
use gaberes_core::GaberesConfig;
use gaberes_overlay::MaroonTheme;
use gaberes_vram::VramBudgetPlan;

pub const GABERES_OVERLAY_BLEND_HLSL: &str = r#"
Texture2D<float4> gaberes_panel : register(t0);
cbuffer GaberesOverlayParams : register(b0) {
    int2 origin;
    float opacity;
    uint maroon_tint_boost;
};

float4 vs_fullscreen(uint id : SV_VertexID) : SV_Position {
    return float4((id & 1) * 4.0 - 1.0, 1.0 - (id >> 1) * 4.0, 0.0, 1.0);
}

float4 ps_overlay_blend(float4 pos : SV_Position) : SV_Target {
    float4 texel = gaberes_panel.Load(int3(int2(pos.xy) - origin, 0));
    texel.a *= saturate(opacity);
    return texel;
}
"#;

pub struct PrecisionFramePacer {
    target_interval: Duration,
    last_present: Instant,
}

impl PrecisionFramePacer {
    pub fn new(target_fps: u32) -> Self {
        let fps = target_fps.clamp(30, 144);
        let nanos = 1_000_000_000u64 / (fps as u64);
        Self {
            target_interval: Duration::from_nanos(nanos),
            last_present: Instant::now(),
        }
    }

    pub fn update_target_fps(&mut self, target_fps: u32) {
        let fps = target_fps.clamp(30, 144);
        self.target_interval = Duration::from_nanos(1_000_000_000u64 / (fps as u64));
    }

    pub fn pace_frame(&mut self) -> f32 {
        let now = Instant::now();
        let elapsed = now.saturating_duration_since(self.last_present);
        if elapsed < self.target_interval {
            let remaining = self.target_interval - elapsed;
            if remaining > Duration::from_millis(2) {
                std::thread::sleep(remaining - Duration::from_millis(1));
            }
            while Instant::now().saturating_duration_since(self.last_present) < self.target_interval {
                std::hint::spin_loop();
            }
        }
        let finished = Instant::now();
        let frame_dt = finished.saturating_duration_since(self.last_present);
        self.last_present = finished;
        frame_dt.as_secs_f32() * 1000.0
    }
}

pub struct GaberesGpuContext {
    pub config: GaberesConfig,
    pub vram_plan: VramBudgetPlan,
    pub theme: MaroonTheme,
    pub pacer: PrecisionFramePacer,
}

impl GaberesGpuContext {
    pub fn initialize(config: GaberesConfig) -> Self {
        let vram_plan = VramBudgetPlan::compute(&config);
        let pacer = PrecisionFramePacer::new(config.target_fps);
        Self {
            config,
            vram_plan,
            theme: MaroonTheme::GABERES_MAROON,
            pacer,
        }
    }
}

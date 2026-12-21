use gaberes_core::{GaberesConfig, HostHardwareProfile};
use gaberes_overlay::GaberesOverlayState;
use gaberes_vram::VramBudgetPlan;

pub const VK_F8: u16 = 0x77;
pub const VK_F9: u16 = 0x78;
pub const VK_F10: u16 = 0x79;
pub const VK_F11: u16 = 0x7A;
pub const VK_ESCAPE: u16 = 0x1B;

pub struct HleRuntimeSession {
    pub hardware: HostHardwareProfile,
    pub config: GaberesConfig,
    pub vram_plan: VramBudgetPlan,
    pub overlay: GaberesOverlayState,
}

impl HleRuntimeSession {
    pub fn bootstrap(hardware: HostHardwareProfile, config: GaberesConfig) -> Self {
        let vram_plan = VramBudgetPlan::compute(&config);
        let overlay = GaberesOverlayState::new(&config, &hardware, &vram_plan);
        Self {
            hardware,
            config,
            vram_plan,
            overlay,
        }
    }

    pub fn handle_hotkey(&mut self, vk_code: u16) -> bool {
        match vk_code {
            VK_F9 => {
                self.overlay.on_press_f9();
                true
            }
            VK_F10 => {
                self.overlay.on_press_f10();
                true
            }
            VK_F8 => {
                self.overlay.on_press_f8(&mut self.config, &mut self.vram_plan);
                true
            }
            VK_ESCAPE if self.overlay.settings_open => {
                self.overlay.settings_open = false;
                true
            }
            _ => false,
        }
    }
}

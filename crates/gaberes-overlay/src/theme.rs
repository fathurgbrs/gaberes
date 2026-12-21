#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub [u8; 3]);

impl Rgb {
    pub const fn hex(v: u32) -> Self {
        Self([(v >> 16) as u8, (v >> 8) as u8, v as u8])
    }

    pub fn to_css_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.0[0], self.0[1], self.0[2])
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaroonTheme {
    pub name: &'static str,
    pub bg: Rgb,
    pub panel: Rgb,
    pub surface: Rgb,
    pub hover: Rgb,
    pub line: Rgb,
    pub line_strong: Rgb,
    pub fg: Rgb,
    pub muted: Rgb,
    pub subtle: Rgb,
    pub accent: Rgb,
    pub on_accent: Rgb,
    pub ok: Rgb,
    pub warn: Rgb,
    pub danger: Rgb,
}

impl MaroonTheme {
    pub const GABERES_MAROON: Self = Self {
        name: "Gaberes Maroon",
        bg: Rgb::hex(0x14070a),
        panel: Rgb::hex(0x1f0b10),
        surface: Rgb::hex(0x2d1018),
        hover: Rgb::hex(0x3d1621),
        line: Rgb::hex(0x4f1c29),
        line_strong: Rgb::hex(0x7a283b),
        fg: Rgb::hex(0xfff5f7),
        muted: Rgb::hex(0xd9aeb8),
        subtle: Rgb::hex(0x9e6b77),
        accent: Rgb::hex(0x9b1b30),
        on_accent: Rgb::hex(0xffffff),
        ok: Rgb::hex(0x4ade80),
        warn: Rgb::hex(0xfbbf24),
        danger: Rgb::hex(0xf87171),
    };
}

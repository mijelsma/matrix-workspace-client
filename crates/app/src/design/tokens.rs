//! Shared baseline tokens for the 0.1.0 workspace interface.

pub mod color {
    pub const NAV_RAIL: u32 = 0x241126;
    pub const NAV_SIDEBAR: u32 = 0x3b183d;
    pub const NAV_HOVER: u32 = 0x4d2850;
    pub const NAV_ACTIVE: u32 = 0x5b4ab3;
    pub const NAV_TEXT: u32 = 0xfffaff;
    pub const NAV_MUTED: u32 = 0xcdbfce;
    pub const SURFACE: u32 = 0xffffff;
    pub const SURFACE_SUBTLE: u32 = 0xf8f7fa;
    pub const SURFACE_HOVER: u32 = 0xf4f1f5;
    pub const BORDER: u32 = 0xe7e3e8;
    pub const BORDER_STRONG: u32 = 0xc9c3cb;
    pub const TEXT: u32 = 0x1d1c1d;
    pub const TEXT_MUTED: u32 = 0x6f6871;
    pub const ACCENT: u32 = 0x5b4ab3;
    pub const ACCENT_SOFT: u32 = 0xeeebff;
    pub const FOCUS: u32 = 0x1677d2;
    pub const SUCCESS: u32 = 0x217a4a;
    pub const WARNING: u32 = 0x8a5a00;
    pub const WARNING_SOFT: u32 = 0xfff4d6;
    pub const DANGER: u32 = 0xb42318;
    pub const DANGER_SOFT: u32 = 0xffe9e7;
    pub const AVATAR_BLUE: u32 = 0xdff1fb;
    pub const AVATAR_BLUE_TEXT: u32 = 0x126b94;
    pub const AVATAR_GOLD: u32 = 0xffedcc;
    pub const AVATAR_GOLD_TEXT: u32 = 0x8a5500;
    pub const AVATAR_GREEN: u32 = 0xdff4e9;
    pub const AVATAR_GREEN_TEXT: u32 = 0x19613b;
    pub const AVATAR_LILAC: u32 = 0xeee7ff;
    pub const AVATAR_LILAC_TEXT: u32 = 0x5c3a9e;
}

pub mod space {
    pub const XS: f32 = 4.;
    pub const SM: f32 = 8.;
    pub const MD: f32 = 12.;
    pub const LG: f32 = 16.;
    pub const XL: f32 = 20.;
    pub const XXL: f32 = 24.;
}

pub mod dimension {
    pub const WORKSPACE_RAIL: f32 = 64.;
    pub const SIDEBAR: f32 = 248.;
    pub const HEADER: f32 = 68.;
    pub const COMPOSER_MIN: f32 = 104.;
    pub const AVATAR: f32 = 38.;
    pub const ROW: f32 = 34.;
}

pub mod typography {
    pub const SECTION: f32 = 11.;
    pub const META: f32 = 12.;
    pub const BODY: f32 = 15.;
    pub const TITLE: f32 = 18.;
}

pub mod radius {
    pub const SM: f32 = 6.;
    pub const MD: f32 = 10.;
    pub const LG: f32 = 14.;
}

pub mod breakpoint {
    pub const NARROW: f32 = 760.;
    pub const WIDE: f32 = 960.;
}

//! Default color palette for action and object icons (port of `com.formdev.flatlaf.FlatIconColors`).

/// An icon color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlatIconColors {
    pub rgb: u32,
    pub key: &'static str,
    pub light: bool,
    pub dark: bool,
}

const fn c(rgb: u32, key: &'static str, light: bool, dark: bool) -> FlatIconColors {
    FlatIconColors { rgb, key, light, dark }
}

impl FlatIconColors {
    pub const ACTIONS_RED: FlatIconColors = c(0xDB5860, "Actions.Red", true, false);
    pub const ACTIONS_RED_DARK: FlatIconColors = c(0xC75450, "Actions.Red", false, true);
    pub const ACTIONS_YELLOW: FlatIconColors = c(0xEDA200, "Actions.Yellow", true, false);
    pub const ACTIONS_YELLOW_DARK: FlatIconColors = c(0xF0A732, "Actions.Yellow", false, true);
    pub const ACTIONS_GREEN: FlatIconColors = c(0x59A869, "Actions.Green", true, false);
    pub const ACTIONS_GREEN_DARK: FlatIconColors = c(0x499C54, "Actions.Green", false, true);
    pub const ACTIONS_BLUE: FlatIconColors = c(0x389FD6, "Actions.Blue", true, false);
    pub const ACTIONS_BLUE_DARK: FlatIconColors = c(0x3592C4, "Actions.Blue", false, true);
    pub const ACTIONS_GREY: FlatIconColors = c(0x6E6E6E, "Actions.Grey", true, false);
    pub const ACTIONS_GREY_DARK: FlatIconColors = c(0xAFB1B3, "Actions.Grey", false, true);
    pub const ACTIONS_GREYINLINE: FlatIconColors = c(0x7F8B91, "Actions.GreyInline", true, false);
    pub const ACTIONS_GREYINLINE_DARK: FlatIconColors = c(0x7F8B91, "Actions.GreyInline", false, true);

    pub const OBJECTS_GREY: FlatIconColors = c(0x9AA7B0, "Objects.Grey", true, true);
    pub const OBJECTS_BLUE: FlatIconColors = c(0x40B6E0, "Objects.Blue", true, true);
    pub const OBJECTS_GREEN: FlatIconColors = c(0x62B543, "Objects.Green", true, true);
    pub const OBJECTS_YELLOW: FlatIconColors = c(0xF4AF3D, "Objects.Yellow", true, true);
    pub const OBJECTS_YELLOW_DARK: FlatIconColors = c(0xD9A343, "Objects.YellowDark", true, true);
    pub const OBJECTS_PURPLE: FlatIconColors = c(0xB99BF8, "Objects.Purple", true, true);
    pub const OBJECTS_PINK: FlatIconColors = c(0xF98B9E, "Objects.Pink", true, true);
    pub const OBJECTS_RED: FlatIconColors = c(0xF26522, "Objects.Red", true, true);
    pub const OBJECTS_RED_STATUS: FlatIconColors = c(0xE05555, "Objects.RedStatus", true, true);
    pub const OBJECTS_GREEN_ANDROID: FlatIconColors = c(0xA4C639, "Objects.GreenAndroid", true, true);
    pub const OBJECTS_BLACK_TEXT: FlatIconColors = c(0x231F20, "Objects.BlackText", true, true);

    /// All icon colors in declaration order.
    pub fn values() -> &'static [FlatIconColors] {
        &[
            Self::ACTIONS_RED,
            Self::ACTIONS_RED_DARK,
            Self::ACTIONS_YELLOW,
            Self::ACTIONS_YELLOW_DARK,
            Self::ACTIONS_GREEN,
            Self::ACTIONS_GREEN_DARK,
            Self::ACTIONS_BLUE,
            Self::ACTIONS_BLUE_DARK,
            Self::ACTIONS_GREY,
            Self::ACTIONS_GREY_DARK,
            Self::ACTIONS_GREYINLINE,
            Self::ACTIONS_GREYINLINE_DARK,
            Self::OBJECTS_GREY,
            Self::OBJECTS_BLUE,
            Self::OBJECTS_GREEN,
            Self::OBJECTS_YELLOW,
            Self::OBJECTS_YELLOW_DARK,
            Self::OBJECTS_PURPLE,
            Self::OBJECTS_PINK,
            Self::OBJECTS_RED,
            Self::OBJECTS_RED_STATUS,
            Self::OBJECTS_GREEN_ANDROID,
            Self::OBJECTS_BLACK_TEXT,
        ]
    }
}

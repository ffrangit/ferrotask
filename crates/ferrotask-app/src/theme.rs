use ferrotask_core::{Appearance, ColorScheme, Rgb};
use iced::{Color, Theme, color, theme::Palette};

pub fn system(appearance: Appearance) -> (Palette, Theme) {
    let Rgb { r, g, b } = appearance.accent;
    let primary = Color::from_rgb8(r, g, b);
    let palette = match appearance.scheme {
        ColorScheme::Dark => Palette {
            background: color!(0x20_20_20),
            text: Color::WHITE,
            primary,
            success: color!(0x65_d8_9b),
            warning: color!(0xff_cb_75),
            danger: color!(0xff_85_85),
        },
        ColorScheme::Light => Palette {
            background: color!(0xf3_f3_f3),
            text: color!(0x1a_1a_1a),
            primary,
            success: color!(0x10_7c_41),
            warning: color!(0x86_51_00),
            danger: color!(0xb4_23_18),
        },
    };
    (palette, Theme::custom("ferrotask", palette))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palettes_use_windows_colors() {
        for (scheme, background, text) in [
            (ColorScheme::Dark, color!(0x20_20_20), Color::WHITE),
            (ColorScheme::Light, color!(0xf3_f3_f3), color!(0x1a_1a_1a)),
        ] {
            let (palette, theme) = system(Appearance {
                scheme,
                accent: Rgb {
                    r: 90,
                    g: 30,
                    b: 210,
                },
            });
            assert_eq!(palette.background, background);
            assert_eq!(palette.text, text);
            assert_eq!(palette.primary, Color::from_rgb8(90, 30, 210));
            assert_eq!(theme.palette(), palette);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    r: u8,
    g: u8,
    b: u8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hsv {
    pub hue: f32,
    pub saturation: f32,
    pub value: f32,
}

impl Color {
    pub const fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn from_hex(value: &str) -> Option<Self> {
        let value = value.trim();
        let digits = value.strip_prefix('#').unwrap_or(value);
        if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }

        let r = u8::from_str_radix(&digits[0..2], 16).ok()?;
        let g = u8::from_str_radix(&digits[2..4], 16).ok()?;
        let b = u8::from_str_radix(&digits[4..6], 16).ok()?;
        Some(Self { r, g, b })
    }

    pub fn to_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub const fn channels(self) -> (u8, u8, u8) {
        (self.r, self.g, self.b)
    }

    pub fn from_hsv(hsv: Hsv) -> Self {
        let hue = hsv.hue.rem_euclid(1.0);
        let saturation = hsv.saturation.clamp(0.0, 1.0);
        let value = hsv.value.clamp(0.0, 1.0);
        let chroma = value * saturation;
        let sector = hue * 6.0;
        let x = chroma * (1.0 - ((sector % 2.0) - 1.0).abs());
        let (r, g, b) = match sector as i32 {
            0 => (chroma, x, 0.0),
            1 => (x, chroma, 0.0),
            2 => (0.0, chroma, x),
            3 => (0.0, x, chroma),
            4 => (x, 0.0, chroma),
            _ => (chroma, 0.0, x),
        };
        let offset = value - chroma;
        Self::from_rgb(
            ((r + offset) * 255.0).round() as u8,
            ((g + offset) * 255.0).round() as u8,
            ((b + offset) * 255.0).round() as u8,
        )
    }

    pub fn to_hsv(self) -> Hsv {
        let r = self.r as f32 / 255.0;
        let g = self.g as f32 / 255.0;
        let b = self.b as f32 / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;

        let hue = if delta == 0.0 {
            0.0
        } else if max == r {
            ((g - b) / delta).rem_euclid(6.0) / 6.0
        } else if max == g {
            (((b - r) / delta) + 2.0) / 6.0
        } else {
            (((r - g) / delta) + 4.0) / 6.0
        };
        let saturation = if max == 0.0 { 0.0 } else { delta / max };

        Hsv {
            hue: hue.rem_euclid(1.0),
            saturation,
            value: max,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Color, Hsv};

    #[test]
    fn parses_hex_with_or_without_hash() {
        assert_eq!(Color::from_hex("#E5483B"), Some(Color::from_rgb(0xE5, 0x48, 0x3B)));
        assert_eq!(Color::from_hex("e5483b"), Some(Color::from_rgb(0xE5, 0x48, 0x3B)));
        assert_eq!(Color::from_hex("  #2b5be0 "), Some(Color::from_rgb(0x2B, 0x5B, 0xE0)));
    }

    #[test]
    fn rejects_invalid_hex() {
        for value in ["", "#E5483", "#E5483BG", "#E5483BFF", "E5483G"] {
            assert_eq!(Color::from_hex(value), None, "expected {value:?} to be rejected");
        }
    }

    #[test]
    fn formats_hex_as_uppercase_rgb() {
        assert_eq!(Color::from_rgb(0xE5, 0x48, 0x3B).to_hex(), "#E5483B");
    }

    #[test]
    fn converts_between_rgb_and_hsv() {
        let color = Color::from_rgb(0x2B, 0x5B, 0xE0);
        let hsv = color.to_hsv();
        assert!((hsv.hue - 0.625).abs() < 0.01);
        assert_eq!(Color::from_hsv(hsv), color);

        let gray = Color::from_rgb(0x80, 0x80, 0x80).to_hsv();
        assert_eq!(gray.saturation, 0.0);
        assert!((gray.value - 0.502).abs() < 0.01);
    }

    #[test]
    fn hsv_round_trip_keeps_hue_range() {
        let hsv = Hsv {
            hue: -0.25,
            saturation: 1.0,
            value: 1.0,
        };
        let color = Color::from_hsv(hsv);
        assert_eq!(color, Color::from_rgb(0x80, 0x00, 0xFF));
    }
}

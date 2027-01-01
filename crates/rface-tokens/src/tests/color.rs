//! Color spaces and contrast.

pub(super) fn srgb([lightness, chroma, hue]: [f64; 3]) -> [u8; 3] {
    let (sin, cos) = hue.to_radians().sin_cos();
    let (a, b) = (chroma * cos, chroma * sin);
    let l = (lightness + 0.3963377774 * a + 0.2158037573 * b).powi(3);
    let m = (lightness - 0.1055613458 * a - 0.0638541728 * b).powi(3);
    let s = (lightness - 0.0894841775 * a - 1.2914855480 * b).powi(3);
    [
        4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
        -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
        -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s,
    ]
    .map(encode)
}

pub(super) fn encode(linear: f64) -> u8 {
    let encoded = if linear <= 0.0031308 {
        12.92 * linear
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    };
    (encoded.clamp(0.0, 1.0) * 255.0).round() as u8
}

pub(super) fn decode(channel: u8) -> f64 {
    let channel = f64::from(channel) / 255.0;
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

pub(super) fn luminance(color: [u8; 3]) -> f64 {
    let [r, g, b] = color.map(decode);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// OKLab lightness.
pub(super) fn lightness(color: [u8; 3]) -> f64 {
    let [r, g, b] = color.map(decode);
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s
}

pub(super) fn wcag(left: [u8; 3], right: [u8; 3]) -> f64 {
    let (a, b) = (luminance(left), luminance(right));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

pub(super) fn apca(text: [u8; 3], background: [u8; 3]) -> f64 {
    let luminance = |color: [u8; 3]| {
        let [r, g, b] = color.map(|channel| (f64::from(channel) / 255.0).powf(2.4));
        let y = 0.2126729 * r + 0.7151522 * g + 0.0721750 * b;
        if y < 0.022 {
            y + (0.022 - y).powf(1.414)
        } else {
            y
        }
    };
    let (text, background) = (luminance(text), luminance(background));
    if (background - text).abs() < 0.0005 {
        return 0.0;
    }
    let contrast = if background > text {
        (background.powf(0.56) - text.powf(0.57)) * 1.14
    } else {
        (background.powf(0.65) - text.powf(0.62)) * 1.14
    };
    if contrast.abs() < 0.1 {
        0.0
    } else {
        (contrast - 0.027 * contrast.signum()) * 100.0
    }
}

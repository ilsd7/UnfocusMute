use super::super::theme::mix_colors;
use windows::Win32::Foundation::COLORREF;

const MIN_ACCENT_CHROMA: u8 = 16;
const MAX_ACCENT_HUE_DISTANCE: i32 = 144;

const HUE_CIRCLE: i32 = 1536;

fn accent(pixel: u32) -> Option<(u8, i32)> {
    let [blue, green, red, _] = pixel.to_le_bytes().map(i32::from);
    let maximum = red.max(green).max(blue);
    let chroma = (maximum - red.min(green).min(blue)) as u8;
    if chroma < MIN_ACCENT_CHROMA {
        return None;
    }
    let (sector, slope) = if maximum == red {
        (0, green - blue)
    } else if maximum == green {
        (512, blue - red)
    } else {
        (1024, red - green)
    };
    Some((
        chroma,
        (sector + 256 * slope / i32::from(chroma)).rem_euclid(HUE_CIRCLE),
    ))
}

pub(super) fn tint(pixels: &mut [u32], background: COLORREF, target: COLORREF) -> bool {
    let Some((source_chroma, source_hue)) = pixels
        .iter()
        .filter_map(|&pixel| accent(pixel))
        .max_by_key(|&(chroma, _)| chroma)
    else {
        return false;
    };

    let mut changed = false;
    for pixel in pixels {
        let Some((chroma, hue)) = accent(*pixel) else {
            continue;
        };
        let distance = (hue - source_hue).abs();
        if distance.min(HUE_CIRCLE - distance) > MAX_ACCENT_HUE_DISTANCE {
            continue;
        }

        let mixed = mix_colors(
            background,
            target,
            u32::from(chroma),
            u32::from(source_chroma),
        );
        // COLORREF와 DIB의 바이트 순서가 반대라서 색상 바이트만 뒤집음
        let replacement = (*pixel & 0xff00_0000) | (mixed.0.swap_bytes() >> 8);
        changed |= replacement != *pixel;
        *pixel = replacement;
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    const BACKGROUND: COLORREF = COLORREF(u32::from_le_bytes([30, 29, 30, 0]));
    const TARGET: COLORREF = COLORREF(u32::from_le_bytes([111, 159, 234, 0]));

    fn pixel(red: u8, green: u8, blue: u8) -> u32 {
        u32::from_le_bytes([blue, green, red, 0])
    }

    #[test]
    fn tint_preserves_native_coverage_and_unrelated_pixels() {
        let neutral = pixel(8, 8, 8);
        let half = pixel(15, 75, 125);
        let red = pixel(220, 40, 35);
        for (blue, other, expected) in [
            (215, neutral, neutral),
            (220, half, pixel(71, 94, 132)),
            (215, red, red),
        ] {
            let mut pixels = [pixel(0, 120, blue), other];
            assert!(tint(&mut pixels, BACKGROUND, TARGET));
            assert_eq!(pixels, [pixel(111, 159, 234), expected]);
        }
    }

    #[test]
    fn tint_skips_neutral_gutter() {
        let mut pixels = [0x001e_1d1e, 0x00ca_caca, 0x0000_0000];
        let original = pixels;
        assert!(!tint(&mut pixels, BACKGROUND, TARGET));
        assert_eq!(pixels, original);
    }
}

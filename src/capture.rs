use crate::win32::{self, BitmapInfo, BitmapInfoHeader, BI_RGB, DIB_RGB_COLORS, SRCCOPY};
use std::mem::size_of;
use std::ptr;

#[derive(Clone, Copy, Debug, Default)]
pub struct ScreenRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl ScreenRect {
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.width && y >= self.y && y < self.y + self.height
    }
}

#[derive(Clone, Debug)]
pub struct CapturedImage {
    pub width: i32,
    pub height: i32,
    pub data: Vec<u8>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BobberPoint {
    pub x: i32,
    pub y: i32,
    pub score: i32,
}

pub fn capture(zone: ScreenRect) -> Option<CapturedImage> {
    if zone.width <= 1 || zone.height <= 1 || zone.width > 2000 || zone.height > 2000 {
        return None;
    }
    unsafe { capture_unsafe(zone) }
}

pub fn find_bobber(image: &CapturedImage, color: &str) -> Option<BobberPoint> {
    let mut best = None;
    for y in 0..image.height {
        for x in 0..image.width {
            let index = ((y * image.width + x) * 4) as usize;
            let blue = image.data[index] as i32;
            let green = image.data[index + 1] as i32;
            let red = image.data[index + 2] as i32;
            let (primary, secondary1, secondary2) = if color == "blue" {
                (blue + 80, green, red)
            } else {
                (red + 80, green, blue)
            };
            if secondary1 == 0
                || secondary2 == 0
                || secondary1 >= 255
                || secondary2 >= 255
                || (secondary1 - secondary2).abs() > 50
            {
                continue;
            }
            let separation = primary - secondary1.max(secondary2);
            if separation <= 0 {
                continue;
            }
            let score = separation - (secondary1 + secondary2);
            if best.is_none_or(|point: BobberPoint| score > point.score) {
                best = Some(BobberPoint { x, y, score });
            }
        }
    }
    best
}

pub fn pixel_change_ratio(previous: &CapturedImage, current: &CapturedImage) -> f64 {
    if previous.width != current.width || previous.height != current.height {
        return 1.0;
    }
    let pixels = (previous.width * previous.height).max(1) as f64;
    let mut changed = 0_u32;
    for index in (0..previous.data.len().min(current.data.len())).step_by(4) {
        let dr = previous.data[index] as f64 - current.data[index] as f64;
        let dg = previous.data[index + 1] as f64 - current.data[index + 1] as f64;
        let db = previous.data[index + 2] as f64 - current.data[index + 2] as f64;
        let delta = (0.299 * dr * dr + 0.587 * dg * dg + 0.114 * db * db).sqrt();
        if delta > 25.5 {
            changed += 1;
        }
    }
    changed as f64 / pixels
}

unsafe fn capture_unsafe(zone: ScreenRect) -> Option<CapturedImage> {
    let screen = win32::get_dc(ptr::null_mut());
    if screen.is_null() {
        return None;
    }
    let memory = win32::create_compatible_dc(screen);
    if memory.is_null() {
        win32::release_dc(ptr::null_mut(), screen);
        return None;
    }
    let bitmap = win32::create_compatible_bitmap(screen, zone.width, zone.height);
    if bitmap.is_null() {
        win32::delete_dc(memory);
        win32::release_dc(ptr::null_mut(), screen);
        return None;
    }
    let old = win32::select_object(memory, bitmap);
    let copied = win32::bit_blt(
        memory,
        0,
        0,
        zone.width,
        zone.height,
        screen,
        zone.x,
        zone.y,
        SRCCOPY,
    ) != 0;

    let mut info = BitmapInfo {
        header: BitmapInfoHeader {
            size: size_of::<BitmapInfoHeader>() as u32,
            width: zone.width,
            height: -zone.height,
            planes: 1,
            bit_count: 32,
            compression: BI_RGB,
            size_image: 0,
            x_pels_per_meter: 0,
            y_pels_per_meter: 0,
            clr_used: 0,
            clr_important: 0,
        },
        colors: [0],
    };
    let mut pixels = vec![0_u8; (zone.width * zone.height * 4) as usize];
    let lines = if copied {
        win32::get_dibits(
            memory,
            bitmap,
            0,
            zone.height as u32,
            pixels.as_mut_ptr().cast(),
            &mut info,
            DIB_RGB_COLORS,
        )
    } else {
        0
    };

    win32::select_object(memory, old);
    win32::delete_object(bitmap);
    win32::delete_dc(memory);
    win32::release_dc(ptr::null_mut(), screen);
    if lines == 0 {
        return None;
    }
    Some(CapturedImage {
        width: zone.width,
        height: zone.height,
        data: pixels,
    })
}

#[cfg(test)]
mod tests {
    use super::{find_bobber, pixel_change_ratio, CapturedImage};

    fn test_image() -> CapturedImage {
        let width = 12;
        let height = 10;
        let mut data = vec![0_u8; (width * height * 4) as usize];
        for index in (0..data.len()).step_by(4) {
            data[index] = 95;
            data[index + 1] = 90;
            data[index + 2] = 85;
            data[index + 3] = 255;
        }
        let target = (6 * width + 7) as usize * 4;
        data[target] = 24;
        data[target + 1] = 18;
        data[target + 2] = 230;
        CapturedImage {
            width,
            height,
            data,
        }
    }

    #[test]
    fn most_red_pixel_is_selected_instead_of_centroid() {
        let image = test_image();
        let point = find_bobber(&image, "red").expect("bobber point");
        assert_eq!((point.x, point.y), (7, 6));
    }

    #[test]
    fn identical_patches_have_zero_change() {
        let image = test_image();
        assert_eq!(pixel_change_ratio(&image, &image), 0.0);
    }
}

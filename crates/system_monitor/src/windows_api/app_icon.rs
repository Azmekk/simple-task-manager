use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC, GetDIBits,
    GetObjectW, HBITMAP, ReleaseDC,
};
use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
use windows::Win32::UI::Shell::{SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGetFileInfoW};
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};
use windows::core::HSTRING;

use crate::monitor_error::MonitorError;

const BYTES_PER_PIXEL: usize = 4;

struct IconImage {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

struct OwnedIcon(HICON);

impl Drop for OwnedIcon {
    fn drop(&mut self) {
        // SAFETY: this type owns the icon.
        let _ = unsafe { DestroyIcon(self.0) };
    }
}

struct IconBitmaps(ICONINFO);

impl Drop for IconBitmaps {
    fn drop(&mut self) {
        // SAFETY: GetIconInfo hands ownership of both bitmaps to the caller.
        unsafe {
            let _ = DeleteObject(self.0.hbmColor.into());
            let _ = DeleteObject(self.0.hbmMask.into());
        }
    }
}

/// The icon of an executable, encoded as a PNG.
pub fn load_icon_png(executable_path: &str) -> Result<Vec<u8>, MonitorError> {
    let icon = load_icon(executable_path)?;
    let mut icon_info = ICONINFO::default();
    // SAFETY: the icon is valid and the output is a live local.
    unsafe { GetIconInfo(icon.0, &raw mut icon_info)? };
    let bitmaps = IconBitmaps(icon_info);
    let mut image = read_image(bitmaps.0.hbmColor)?;
    swap_blue_and_red(&mut image.pixels);
    encode_png(&image).map_err(|_| MonitorError::IconUnavailable)
}

fn load_icon(executable_path: &str) -> Result<OwnedIcon, MonitorError> {
    let mut file_info = SHFILEINFOW::default();
    // SAFETY: the pointer and size describe the same live struct.
    let result = unsafe {
        SHGetFileInfoW(
            &HSTRING::from(executable_path),
            FILE_FLAGS_AND_ATTRIBUTES(0),
            Some(&raw mut file_info),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        )
    };
    if result == 0 || file_info.hIcon.is_invalid() {
        return Err(MonitorError::IconUnavailable);
    }
    Ok(OwnedIcon(file_info.hIcon))
}

fn read_image(bitmap: HBITMAP) -> Result<IconImage, MonitorError> {
    let (width, height) = read_size(bitmap).ok_or(MonitorError::IconUnavailable)?;
    let mut bitmap_info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width as i32,
            // A negative height returns the top row first.
            biHeight: -(height as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut pixels = vec![0_u8; width as usize * height as usize * BYTES_PER_PIXEL];
    // SAFETY: the header describes exactly the size of the pixel buffer.
    let copied_rows = unsafe {
        let screen = GetDC(None);
        let copied_rows = GetDIBits(
            screen,
            bitmap,
            0,
            height,
            Some(pixels.as_mut_ptr().cast()),
            &raw mut bitmap_info,
            DIB_RGB_COLORS,
        );
        ReleaseDC(None, screen);
        copied_rows
    };
    if copied_rows == 0 {
        return Err(MonitorError::IconUnavailable);
    }
    Ok(IconImage {
        width,
        height,
        pixels,
    })
}

/// Icons are larger on high-DPI screens.
fn read_size(bitmap: HBITMAP) -> Option<(u32, u32)> {
    let mut description = BITMAP::default();
    // SAFETY: the pointer and size describe the same live struct.
    let copied_bytes = unsafe {
        GetObjectW(
            bitmap.into(),
            size_of::<BITMAP>() as i32,
            Some((&raw mut description).cast()),
        )
    };
    let width = u32::try_from(description.bmWidth).ok()?;
    let height = u32::try_from(description.bmHeight).ok()?;
    (copied_bytes > 0 && width > 0 && height > 0).then_some((width, height))
}

/// Windows stores pixels as BGRA and PNG expects RGBA.
fn swap_blue_and_red(pixels: &mut [u8]) {
    let (whole_pixels, _) = pixels.as_chunks_mut::<BYTES_PER_PIXEL>();
    for pixel in whole_pixels {
        pixel.swap(0, 2);
    }
}

fn encode_png(image: &IconImage) -> Result<Vec<u8>, png::EncodingError> {
    let mut encoded = Vec::new();
    let mut encoder = png::Encoder::new(&mut encoded, image.width, image.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&image.pixels)?;
    Ok(encoded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_the_explorer_icon_as_png() {
        let icon = load_icon_png(r"C:\Windows\explorer.exe").unwrap();

        assert!(icon.starts_with(b"\x89PNG"));
    }
}

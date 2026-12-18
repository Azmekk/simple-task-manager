use std::ffi::c_void;

use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW,
};
use windows::core::HSTRING;

use crate::windows_api::wide_text::text_from_buffer;

/// Reads the description a developer gave their executable.
pub fn read_description(executable_path: &str) -> Option<String> {
    let version_block = read_version_block(executable_path)?;
    let (language, code_page) = read_translation(&version_block)?;
    let key = format!(r"\StringFileInfo\{language:04x}{code_page:04x}\FileDescription");
    let (text, character_count) = find_value(&version_block, &key)?;
    // SAFETY: text lengths are in characters, and the text lives in the version block.
    let characters = unsafe { std::slice::from_raw_parts(text, character_count) };
    let description = text_from_buffer(characters).trim().to_owned();
    (!description.is_empty()).then_some(description)
}

fn read_translation(version_block: &[u32]) -> Option<(u16, u16)> {
    let (translation, byte_count) = find_value(version_block, r"\VarFileInfo\Translation")?;
    if byte_count < size_of::<[u16; 2]>() {
        return None;
    }
    // SAFETY: the length check above covers both values.
    Some(unsafe { (*translation, *translation.add(1)) })
}

/// Uses u32 words because the block holds aligned values.
fn read_version_block(executable_path: &str) -> Option<Vec<u32>> {
    let path = HSTRING::from(executable_path);
    // SAFETY: the size passed to the second call is the size of the buffer.
    unsafe {
        let size_in_bytes = GetFileVersionInfoSizeW(&path, None);
        if size_in_bytes == 0 {
            return None;
        }
        let mut block = vec![0_u32; (size_in_bytes as usize).div_ceil(size_of::<u32>())];
        GetFileVersionInfoW(&path, None, size_in_bytes, block.as_mut_ptr().cast()).ok()?;
        Some(block)
    }
}

/// Returns a pointer into the block and the length Windows reports for it.
fn find_value(version_block: &[u32], key: &str) -> Option<(*const u16, usize)> {
    let mut value: *mut c_void = std::ptr::null_mut();
    let mut length = 0;
    // SAFETY: the block came from GetFileVersionInfoW and the outputs are live locals.
    let found = unsafe {
        VerQueryValueW(
            version_block.as_ptr().cast(),
            &HSTRING::from(key),
            &raw mut value,
            &raw mut length,
        )
    };
    (found.as_bool() && !value.is_null() && length > 0)
        .then(|| (value.cast_const().cast(), length as usize))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_name_of_explorer() {
        let description = read_description(r"C:\Windows\explorer.exe").unwrap();

        assert!(description.contains("Explorer"));
    }

    #[test]
    fn returns_nothing_for_a_missing_file() {
        assert!(read_description(r"C:\missing\app.exe").is_none());
    }
}

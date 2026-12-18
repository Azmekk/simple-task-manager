use windows::core::PWSTR;

/// Reads UTF-16 text up to the first null character.
pub fn text_from_buffer(buffer: &[u16]) -> String {
    let length = buffer
        .iter()
        .position(|&character| character == 0)
        .unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..length])
}

/// # Safety
/// The pointer must be null or point to null-terminated UTF-16 text.
pub unsafe fn text_from_pointer(pointer: PWSTR) -> String {
    if pointer.is_null() {
        return String::new();
    }
    // SAFETY: guaranteed by the caller.
    String::from_utf16_lossy(unsafe { pointer.as_wide() })
}

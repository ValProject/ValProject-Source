               unsafe fn give(text: &str, out: *mut u8, len: usize) -> usize {
    if !out.is_null() {
        let n = text.len().min(len);
        unsafe { std::ptr::copy_nonoverlapping(text.as_ptr(), out, n) };
    }
    text.len()
}

  pub unsafe fn status_into(buf: *mut u8, len: usize) -> usize {
    let text = std::panic::catch_unwind(crate::control::status_text).unwrap_or_default();
    unsafe { give(&text, buf, len) }
}

  pub unsafe fn command_into(line: *const u8, line_len: usize, out: *mut u8, out_len: usize) -> usize {
    let line = if line.is_null() {
        String::new()
    } else {
        String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(line, line_len) }).into_owned()
    };
    let answer = match std::panic::catch_unwind(|| crate::control::command(&line)) {
        Ok(Ok(said)) => format!("ok {said}"),
        Ok(Err(why)) => format!("error {why}"),
        Err(_) => "error the command panicked".to_owned(),
    };
    unsafe { give(&answer, out, out_len) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_are_cut_to_the_buffer_and_say_their_length() {
        let mut buf = [0u8; 8];
        let line = b"fly away";
        let n = unsafe { command_into(line.as_ptr(), line.len(), buf.as_mut_ptr(), buf.len()) };
        assert!(n > buf.len());
        assert_eq!(&buf, b"error \"f");
        let need = unsafe { status_into(std::ptr::null_mut(), 0) };
        assert!(need > 0);
        let mut all = vec![0u8; need + 4096];
        let n = unsafe { status_into(all.as_mut_ptr(), all.len()) };
        assert!(String::from_utf8_lossy(&all[..n.min(all.len())]).starts_with("loaded="));
    }
}

//! Native adapter for the shared Renju session and tactics JSON APIs.
use std::{
    ffi::{CString, c_char},
    panic::{AssertUnwindSafe, catch_unwind},
    ptr, slice, str,
};

pub struct RenjuSession(renju_session::Session);

fn response(input: *const c_char, len: usize, run: impl FnOnce(&str) -> String) -> *mut c_char {
    if (input.is_null() && len != 0) || len > isize::MAX as usize {
        return ptr::null_mut();
    }
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: callers guarantee a readable range for nonempty input.
        let bytes = if len == 0 {
            &[]
        } else {
            unsafe { slice::from_raw_parts(input.cast(), len) }
        };
        let result = match str::from_utf8(bytes) {
            Ok(json) => run(json),
            Err(_) => return ptr::null_mut(),
        };
        CString::new(result).map_or(ptr::null_mut(), CString::into_raw)
    }))
    .unwrap_or(ptr::null_mut())
}

#[unsafe(no_mangle)]
pub extern "C" fn renju_abi_version() -> u32 {
    1
}

#[unsafe(no_mangle)]
pub extern "C" fn renju_session_new() -> *mut RenjuSession {
    catch_unwind(|| Box::into_raw(Box::new(RenjuSession(renju_session::Session::default()))))
        .unwrap_or(ptr::null_mut())
}

/// # Safety
/// A non-null handle must be live and exclusively accessible for this call.
/// Nonempty input must be readable for len bytes and disjoint from the handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn renju_session_command(
    session: *mut RenjuSession,
    input: *const c_char,
    len: usize,
) -> *mut c_char {
    if session.is_null() {
        return ptr::null_mut();
    }
    response(input, len, |json| unsafe {
        (*session).0.execute_json(json)
    })
}

/// # Safety
/// Nonempty input must be readable for len bytes for the duration of the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn renju_analyze(input: *const c_char, len: usize) -> *mut c_char {
    response(input, len, |json| {
        renju_session::analyze_json(json, Default::default())
    })
}

/// # Safety
/// A non-null session must be live and exclusively accessible for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn renju_session_find_vcf(session: *const RenjuSession) -> *mut c_char {
    if session.is_null() {
        return ptr::null_mut();
    }
    response(ptr::null(), 0, |_| unsafe { (*session).0.find_vcf_json() })
}

/// # Safety
/// A non-null handle must come from renju_session_new and be freed exactly once
/// after all calls using it have completed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn renju_session_free(session: *mut RenjuSession) {
    if !session.is_null() {
        drop(unsafe { Box::from_raw(session) });
    }
}

/// # Safety
/// A non-null string must be an unchanged pointer from this library and
/// must be freed exactly once after its last use.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn renju_string_free(value: *mut c_char) {
    if !value.is_null() {
        drop(unsafe { CString::from_raw(value) });
    }
}

#[cfg(test)]
mod tests;

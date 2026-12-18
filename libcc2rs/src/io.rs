// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{AnyPtr, AsPointer, CFile, Ptr, VaArg, Value};
use std::cell::{RefCell, UnsafeCell};
use std::os::fd::AsFd;
use std::rc::Rc;

// A File with a duplicate of the descriptor of a standard stream, which C++
// streams read from and write to.
fn dup(fd: std::os::fd::BorrowedFd<'_>) -> std::fs::File {
    std::fs::File::from(fd.try_clone_to_owned().unwrap())
}

thread_local! {
    static SAFE_STDIN: Value<std::fs::File> =
        Rc::new(RefCell::new(dup(std::io::stdin().as_fd())));
    static SAFE_STDOUT: Value<std::fs::File> =
        Rc::new(RefCell::new(dup(std::io::stdout().as_fd())));
    static SAFE_STDERR: Value<std::fs::File> =
        Rc::new(RefCell::new(dup(std::io::stderr().as_fd())));
    static UNSAFE_STDIN: UnsafeCell<std::fs::File> = UnsafeCell::new(dup(std::io::stdin().as_fd()));
    static UNSAFE_STDOUT: UnsafeCell<std::fs::File> = UnsafeCell::new(dup(std::io::stdout().as_fd()));
    static UNSAFE_STDERR: UnsafeCell<std::fs::File> = UnsafeCell::new(dup(std::io::stderr().as_fd()));
}

thread_local! {
    pub static C_STDIN: Value<Ptr<CFile>> = Rc::new(RefCell::new(Ptr::alloc(CFile::new(0))));
    pub static C_STDOUT: Value<Ptr<CFile>> = Rc::new(RefCell::new(Ptr::alloc(CFile::new(1))));
    pub static C_STDERR: Value<Ptr<CFile>> = Rc::new(RefCell::new(Ptr::alloc(CFile::new(2))));
}

// Like C's `fprintf`: writes `fmt`, formatted with `va`, to `stream`.
pub fn fprintf(stream: Ptr<CFile>, fmt: Ptr<i8>, va: &[VaArg]) -> i32 {
    let s = fmt.with_c_bytes(|fmt| crate::format_c(fmt, va));
    stream.with_mut(|f| f.write(&s)) as i32
}

// `fprintf` and `printf` with a literal format, which the converter emits so
// that the call reads like `print!`.
#[macro_export]
macro_rules! fprintf {
    ($stream:expr, $fmt:literal $(, $arg:expr)* $(,)?) => {
        $crate::fprintf(
            $stream,
            $crate::Ptr::<i8>::from_string_literal($fmt),
            &[$($crate::VaArg::from($arg)),*],
        )
    };
}

#[macro_export]
macro_rules! printf {
    ($fmt:literal $(, $arg:expr)* $(,)?) => {
        $crate::fprintf!($crate::c_stdout(), $fmt $(, $arg)*)
    };
}

pub fn c_stdin() -> Ptr<CFile> {
    C_STDIN.with(|stream| stream.borrow().clone())
}

pub fn c_stdout() -> Ptr<CFile> {
    C_STDOUT.with(|stream| stream.borrow().clone())
}

pub fn c_stderr() -> Ptr<CFile> {
    C_STDERR.with(|stream| stream.borrow().clone())
}

pub fn cin() -> Ptr<std::fs::File> {
    SAFE_STDIN.with(AsPointer::as_pointer)
}

pub fn cout() -> Ptr<std::fs::File> {
    SAFE_STDOUT.with(AsPointer::as_pointer)
}

pub fn cerr() -> Ptr<std::fs::File> {
    SAFE_STDERR.with(AsPointer::as_pointer)
}

/// # Safety
///
/// The caller must ensure that the returned pointer is not used after the
/// thread finishes.
pub unsafe fn cin_unsafe() -> *mut std::fs::File {
    UNSAFE_STDIN.with(UnsafeCell::get)
}

/// # Safety
///
/// The caller must ensure that the returned pointer is not used after the
/// thread finishes.
pub unsafe fn cout_unsafe() -> *mut std::fs::File {
    UNSAFE_STDOUT.with(UnsafeCell::get)
}

/// # Safety
///
/// The caller must ensure that the returned pointer is not used after the
/// thread finishes.
pub unsafe fn cerr_unsafe() -> *mut std::fs::File {
    UNSAFE_STDERR.with(UnsafeCell::get)
}

// std::istream::get: the next byte of the stream, or EOF (-1).
pub fn istream_get(file: &mut std::fs::File) -> i32 {
    use std::io::Read;
    let mut byte = [0u8; 1];
    match file.read(&mut byte) {
        Ok(1) => byte[0] as i32,
        _ => -1,
    }
}

pub fn c_fread(a0: AnyPtr, a1: usize, a2: usize, a3: Ptr<CFile>) -> usize {
    let total = a1.saturating_mul(a2);
    if total == 0 {
        return 0;
    }
    let dst = a0.reinterpret_cast::<u8>();
    let read_bytes = dst.with_slice_mut(total, |buf| a3.with_mut(|f| f.read(buf)));
    read_bytes / a1
}

pub fn c_fwrite(a0: AnyPtr, a1: usize, a2: usize, a3: Ptr<CFile>) -> usize {
    let total = a1.saturating_mul(a2);
    if total == 0 {
        return 0;
    }
    let src = a0.reinterpret_cast::<u8>();
    let written = src.with_slice(total, |bytes| a3.with_mut(|f| f.write(bytes)));
    written / a1
}

unsafe extern "C" {
    #[cfg(target_os = "linux")]
    #[link_name = "stdin"]
    static mut LIBC_STDIN: *mut libc::FILE;
    #[cfg(target_os = "linux")]
    #[link_name = "stdout"]
    static mut LIBC_STDOUT: *mut libc::FILE;
    #[cfg(target_os = "linux")]
    #[link_name = "stderr"]
    static mut LIBC_STDERR: *mut libc::FILE;

    #[cfg(target_os = "macos")]
    #[link_name = "__stdinp"]
    static mut LIBC_STDIN: *mut libc::FILE;
    #[cfg(target_os = "macos")]
    #[link_name = "__stdoutp"]
    static mut LIBC_STDOUT: *mut libc::FILE;
    #[cfg(target_os = "macos")]
    #[link_name = "__stderrp"]
    static mut LIBC_STDERR: *mut libc::FILE;
}

/// # Safety
///
/// Returns the libc `stdin` handle. The pointer is valid for the process
/// lifetime.
pub unsafe fn c_stdin_unsafe() -> *mut libc::FILE {
    unsafe { LIBC_STDIN }
}

/// # Safety
///
/// Returns the libc `stdout` handle.
pub unsafe fn c_stdout_unsafe() -> *mut libc::FILE {
    unsafe { LIBC_STDOUT }
}

/// # Safety
///
/// Returns the libc `stderr` handle.
pub unsafe fn c_stderr_unsafe() -> *mut libc::FILE {
    unsafe { LIBC_STDERR }
}

/// # Safety
///
/// Returns the address of the libc variable `stdin`.
pub unsafe fn c_stdin_var_unsafe() -> *mut *mut libc::FILE {
    &raw mut LIBC_STDIN
}

/// # Safety
///
/// Returns the address of the libc variable `stdout`.
pub unsafe fn c_stdout_var_unsafe() -> *mut *mut libc::FILE {
    &raw mut LIBC_STDOUT
}

/// # Safety
///
/// Returns the address of the libc variable `stderr`.
pub unsafe fn c_stderr_var_unsafe() -> *mut *mut libc::FILE {
    &raw mut LIBC_STDERR
}

/// # Safety
///
/// Same contract as C's `fwrite`.
pub unsafe fn c_fwrite_unsafe(
    a0: *const ::std::ffi::c_void,
    a1: usize,
    a2: usize,
    a3: *mut libc::FILE,
) -> usize {
    unsafe { libc::fwrite(a0, a1, a2, a3) }
}

/// # Safety
///
/// Same contract as C's `fread`.
pub unsafe fn c_fread_unsafe(
    a0: *mut ::std::ffi::c_void,
    a1: usize,
    a2: usize,
    a3: *mut libc::FILE,
) -> usize {
    unsafe { libc::fread(a0, a1, a2, a3) }
}

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1() -> *mut ::libc::FILE {
    std::ptr::null_mut()
}

fn t2() -> ::libc::FILE {
    unimplemented!()
}

unsafe fn f1(a0: *const libc::c_char, a1: *const libc::c_char) -> *mut ::libc::FILE {
    libc::fopen(a0, a1)
}

unsafe fn f2(a0: *mut ::libc::FILE) -> i32 {
    libc::fclose(a0)
}

unsafe fn f3(a0: *mut ::libc::FILE) -> i64 {
    libc::ftell(a0) as i64
}

unsafe fn f4(a0: *mut ::libc::FILE, a1: i64, a2: i32) -> i32 {
    libc::fseek(a0, a1 as ::libc::c_long, a2)
}

unsafe fn f5(a0: *mut ::libc::c_void, a1: usize, a2: usize, a3: *mut ::libc::FILE) -> usize {
    c_fread(a0, a1, a2, a3)
}

unsafe fn f6(a0: *const ::libc::c_void, a1: usize, a2: usize, a3: *mut ::libc::FILE) -> usize {
    c_fwrite(a0, a1, a2, a3)
}

unsafe fn f7(a0: *mut ::libc::FILE) -> i32 {
    libc::fflush(a0)
}

unsafe fn f8() -> LvalueRef<*mut ::libc::FILE> {
    c_stdout_var().bind_lvalue()
}

unsafe fn f9() -> LvalueRef<*mut ::libc::FILE> {
    c_stderr_var().bind_lvalue()
}

unsafe fn f10() -> LvalueRef<*mut ::libc::FILE> {
    c_stdin_var().bind_lvalue()
}

unsafe fn f11(a0: i32, a1: *mut ::libc::FILE) -> i32 {
    libc::fputc(a0, a1)
}

unsafe fn f12(a0: *const libc::c_char, a1: *mut ::libc::FILE) -> i32 {
    libc::fputs(a0, a1)
}

unsafe fn f13(a0: *const libc::c_char) -> i32 {
    libc::puts(a0)
}

unsafe fn f14(a0: *mut ::libc::FILE) -> i32 {
    libc::fileno(a0)
}

unsafe fn f15(a0: *mut ::libc::FILE) -> i32 {
    libc::ferror(a0)
}

unsafe fn f16(a0: *mut ::libc::FILE) -> i32 {
    libc::feof(a0)
}

unsafe fn f17(a0: *mut libc::c_char, a1: i32, a2: *mut ::libc::FILE) -> *mut libc::c_char {
    libc::fgets(a0, a1, a2)
}

unsafe fn f18(
    a0: *const libc::c_char,
    a1: *const libc::c_char,
    a2: *mut ::libc::FILE,
) -> *mut ::libc::FILE {
    libc::freopen(a0, a1, a2)
}

unsafe fn f19(a0: *mut ::libc::FILE, a1: i64, a2: i32) -> i32 {
    libc::fseeko(a0, a1 as ::libc::off_t, a2)
}

unsafe fn f20(a0: i32, a1: *const libc::c_char) -> *mut ::libc::FILE {
    libc::fdopen(a0, a1)
}

unsafe extern "C" {
    fn f21(a0: *mut libc::c_char, a1: usize, a2: *const libc::c_char, ...) -> i32;
}

unsafe fn f22(a0: *const libc::c_char, a1: *const libc::c_char) -> i32 {
    libc::rename(a0, a1)
}

unsafe fn f23(a0: *mut ::libc::FILE) -> i32 {
    libc::fgetc(a0)
}

unsafe fn f24(a0: *mut ::libc::FILE, a1: *mut libc::c_char, a2: i32, a3: usize) -> i32 {
    libc::setvbuf(a0, a1, a2, a3)
}

fn f25() -> i32 {
    ::libc::SEEK_SET
}

fn f26() -> i32 {
    ::libc::SEEK_CUR
}

fn f27() -> i32 {
    ::libc::SEEK_END
}

unsafe extern "C" {
    fn f28(a0: *mut ::libc::FILE, a1: *const libc::c_char, ...) -> i32;
}

unsafe extern "C" {
    fn f29(a0: *const libc::c_char, ...) -> i32;
}

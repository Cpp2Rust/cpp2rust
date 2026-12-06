extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn bump_0(mut calls: *mut i32, mut delta: i32) -> i32 {
    (*calls) += delta;
    return (*calls);
}
pub unsafe fn pick_1(a: *mut [i32; 1], mut calls: *mut i32) -> *mut [i32; 1] {
    (*calls).prefix_inc();
    return a;
}
pub static mut global_calls_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut global_array_3: std::cell::LazyCell<[i32; 1]> =
    std::cell::LazyCell::new(|| unsafe { std::array::from_fn::<_, 1, _>(|_| 0_i32) });
pub unsafe fn global_pick_4() -> *mut [i32; 1] {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut global_calls_2)).prefix_inc();
    return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_array_3));
}
pub static mut global_size_5: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe {
    match (((unsafe { global_pick_4() }) as *const [i32; 1]),) {
        (__tmp_0,) => 1,
    }
});
pub unsafe fn make_array_6(mut calls: *mut i32) -> [i32; 3] {
    (*calls).prefix_inc();
    return [1, 2, 3];
}
pub unsafe fn tag_7(mut calls: *mut i32) -> *const libc::c_char {
    (*calls).prefix_inc();
    return c"".as_ptr();
}
pub unsafe fn read_calls_8(mut calls: *mut i32) -> i32 {
    return if false { 1 } else { (*calls) };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut size: usize = (*std::cell::LazyCell::force_mut(&mut *&raw mut global_size_5));
    (unsafe {
        libc::printf(
            c"global n=%zu calls=%d\n".as_ptr() as *const libc::c_char,
            (size),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut global_calls_2)),
        )
    });
    let mut a: [i32; 1] = std::array::from_fn::<_, 1, _>(|_| 0_i32);
    let mut calls: i32 = 0;
    let mut n: usize =
        match (((unsafe { pick_1(&mut a, (&mut calls as *mut i32)) }) as *const [i32; 1]),) {
            (__tmp_1,) => 1,
        };
    (unsafe {
        libc::printf(
            c"array n=%zu calls=%d\n".as_ptr() as *const libc::c_char,
            (n),
            (calls),
        )
    });
    calls = 0;
    let mut result: i64 = {
        let mut __tmp_2 = { ((unsafe { bump_0((&mut calls as *mut i32), 1) }) as i64) };
        let mut __tmp_3 = { ((unsafe { bump_0((&mut calls as *mut i32), 2) }) as i64) };
        __tmp_2
    };
    (unsafe {
        libc::printf(
            c"order value=%ld calls=%d\n".as_ptr() as *const libc::c_char,
            (result),
            (calls),
        )
    });
    calls = 0;
    n = match ((&mut (unsafe { make_array_6((&mut calls as *mut i32)) }) as *const [i32; 3]),) {
        (__tmp_4,) => 3,
    };
    (unsafe {
        libc::printf(
            c"temporary n=%zu calls=%d\n".as_ptr() as *const libc::c_char,
            (n),
            (calls),
        )
    });
    calls = 0;
    let mut nan: f32 = {
        let mut __tmp_5 = { (unsafe { tag_7((&mut calls as *mut i32)) }) };
        f32::NAN
    };
    (unsafe {
        libc::printf(
            c"pointer nan=%d calls=%d\n".as_ptr() as *const libc::c_char,
            (((nan) != (nan)) as i32),
            (calls),
        )
    });
    calls = 2;
    result = {
        let mut __tmp_6 = { ((unsafe { read_calls_8((&mut calls as *mut i32)) }) as i64) };
        let mut __tmp_7 = { ((unsafe { bump_0((&mut calls as *mut i32), 2) }) as i64) };
        __tmp_6
    };
    (unsafe {
        libc::printf(
            c"snapshot value=%ld state=%d\n".as_ptr() as *const libc::c_char,
            (result),
            (calls),
        )
    });
    calls = 0;
    result = 1_i64;
    (unsafe {
        libc::printf(
            c"pure n=%zu value=%ld folded=%ld calls=%d\n".as_ptr() as *const libc::c_char,
            (1),
            (10_i64),
            (result),
            (calls),
        )
    });
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const global_calls_2);
    std::cell::LazyCell::force(&*&raw const global_array_3);
    std::cell::LazyCell::force(&*&raw const global_size_5);
}

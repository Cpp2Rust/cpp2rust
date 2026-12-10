#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<usize>()) == (::std::mem::size_of::<*mut ::libc::c_void>())),
    "sizeof(std::size_t) == sizeof(void *)"
);
const _: () = assert!(
    ((::std::mem::size_of::<*mut i32>()) == (8_usize)),
    "sizeof(int *) == 8"
);
const _: () = assert!(
    ((::std::mem::size_of::<[libc::c_char; 3]>()) == (3_usize)),
    "sizeof(\"é\") == 3"
);
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let xu8: u8 = 8_u8;
    let xu16: u16 = 16_u16;
    let mut xu32: u32 = 32_u32;
    let mut xu64: u64 = 64_u64;
    let xsz1: usize = 64_usize;
    let mut xsz2: usize = 64_usize;
    let xi1: i8 = (-8_i32 as i8);
    let xi2: i16 = 16_i16;
    let mut xi3: i32 = 32;
    let mut xi4: i64 = 64_i64;
    let mut b: bool = (({ xu64 }) == (64_u64));
    let mut xld: f64 = 1.5_f64;
    let mut xwc: i32 = 65_i32;
    let mut xc8: u8 = 66_u8;
    let mut xc16: u16 = 67_u16;
    let mut xc32: u32 = 68_u32;
    let mut xnp: *mut ::libc::c_void = std::ptr::null_mut();
    assert!(
        ((((((((((((({ xu8 } as i32) + ({ xu16 } as i32)) as u32).wrapping_add({ xu32 }))
            as u64)
            .wrapping_add({ xu64 }))
        .wrapping_add(({ xsz1 } as u64)))
        .wrapping_add(({ xsz2 } as u64)))
        .wrapping_add(({ xi1 } as u64)))
        .wrapping_add(({ xi2 } as u64)))
        .wrapping_add(({ xi3 } as u64)))
        .wrapping_add(({ xi4 } as u64)))
            == (352_u64))
    );
    assert!(((({ xld }) * (2_f64)) == (3_f64)));
    let mut pi: f64 = 3.14159265358979_f64;
    assert!((({ pi }) < (3.141592654_f64)));
    let mut dmax: f64 = -1.7976931348623157e+308_f64;
    assert!((({ dmax }) < (-1e+308_f64)));
    let mut big: f64 = f64::INFINITY;
    assert!((({ big }) > (1.7976931348623157e+308_f64)));
    let mut fbig: f32 = f32::INFINITY;
    assert!((({ fbig }) > (3.4028235e+38_f32)));
    assert!(
        (((((({ xwc }) + ({ xc8 } as i32)) + ({ xc16 } as i32)) as u32).wrapping_add({ xc32 }))
            == (266_u32))
    );
    assert!((std::ptr::null_mut::<::libc::c_void>()).is_null());
    let mut ip: *mut i32 = std::ptr::null_mut();
    assert!(
        ((::std::mem::size_of::<*mut i32>()) == (::std::mem::size_of::<*mut ::libc::c_void>()))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

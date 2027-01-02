#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn call_with_ulong_0(mut g: Option<unsafe fn(u64) -> u64>) -> u64 {
    return ((g).unwrap()(3_u64)).wrapping_add(1_u64);
}
pub unsafe fn same_type_1(mut a: u64) -> u64 {
    return a;
}
pub unsafe fn via_size_t_param_2(mut b: usize) -> u64 {
    return (b as u64);
}
pub unsafe fn via_size_t_return_3(mut b: u64) -> usize {
    return (b as usize);
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct pair {
    pub a: i32,
    pub b: i32,
}
pub unsafe fn pair_scaled_4(mut p: pair, mut n: usize) -> u64 {
    return (((p.a as usize).wrapping_mul(n)).wrapping_add((p.b as usize)) as u64);
}
pub unsafe fn make_pair_5(mut n: usize) -> pair {
    let mut p: pair = pair {
        a: (n as i32),
        b: ((n as i32) * (2)),
    };
    return p;
}
pub static mut handled_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn die_7(mut code: i32) -> ! {
    libcc2rs::cpp2rust_exit(((code) - (code)));
}
pub unsafe fn die_twice_8(mut code: i32) -> ! {
    die_7(code);
}
pub unsafe fn die_in_loop_9(mut code: i32) -> ! {
    'loop_: while true {
        if ((code) > (0)) {
            die_7(code);
        }
        code.postfix_inc();
    }
    panic!("ub: noreturn function returns")
}
pub unsafe fn die_in_return_10(mut code: i32) -> ! {
    if ((code) > (0)) {
        die_7(code);
    }
    std::process::abort();
}
pub unsafe fn handle_11(mut code: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut handled_6)) += code;
}
pub unsafe fn user_function_12(mut x: i32) -> i32 {
    if ((x) > (0)) {
        return x;
    }
    die_twice_8(x);
}
pub unsafe fn library_function_13(mut x: i32) -> i32 {
    if ((x) > (0)) {
        return x;
    }
    libcc2rs::cpp2rust_exit((1));
}
pub unsafe fn not_last_14(mut x: i32) -> i32 {
    if ((x) > (0)) {
        return x;
    } else {
        die_in_loop_9(x);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn in_expression_15(mut x: i32) -> i32 {
    return if ((x) > (0)) {
        x
    } else {
        {
            die_in_return_10(x);
            0
        }
    };
}
pub static mut global_handler_16: std::cell::LazyCell<Option<unsafe fn(i32)>> =
    std::cell::LazyCell::new(|| unsafe {
        Some(std::mem::transmute::<unsafe fn(i32) -> !, unsafe fn(i32)>(
            die_7,
        ))
    });
pub unsafe fn call_17(mut h: Option<unsafe fn(i32)>, mut code: i32) {
    (h).unwrap()(code);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((call_with_ulong_0(Some(same_type_1 as unsafe fn(u64) -> u64),)) == (4_u64)));
    assert!(
        ((call_with_ulong_0(std::mem::transmute::<
            Option<unsafe fn(usize) -> u64>,
            Option<unsafe fn(u64) -> u64>,
        >(Some(
            via_size_t_param_2 as unsafe fn(usize) -> u64
        )),))
            == (4_u64))
    );
    assert!(
        ((call_with_ulong_0(std::mem::transmute::<
            Option<unsafe fn(u64) -> usize>,
            Option<unsafe fn(u64) -> u64>,
        >(Some(
            via_size_t_return_3 as unsafe fn(u64) -> usize
        )),))
            == (4_u64))
    );
    let mut original: Option<unsafe fn(usize) -> u64> =
        Some(via_size_t_param_2 as unsafe fn(usize) -> u64);
    let mut adapted: Option<unsafe fn(u64) -> u64> = std::mem::transmute::<
        Option<unsafe fn(usize) -> u64>,
        Option<unsafe fn(u64) -> u64>,
    >(original);
    let mut back: Option<unsafe fn(usize) -> u64> = std::mem::transmute::<
        Option<unsafe fn(u64) -> u64>,
        Option<unsafe fn(usize) -> u64>,
    >(adapted);
    assert!(((back) == (original)));
    assert!((((back).unwrap()(5_usize,)) == (5_u64)));
    let mut scaled: Option<unsafe fn(pair, u64) -> u64> =
        std::mem::transmute::<
            Option<unsafe fn(pair, usize) -> u64>,
            Option<unsafe fn(pair, u64) -> u64>,
        >(Some(pair_scaled_4 as unsafe fn(pair, usize) -> u64));
    let mut p: pair = pair { a: 3, b: 4 };
    assert!((((scaled).unwrap()(p, 10_u64,)) == (34_u64)));
    let mut make: Option<unsafe fn(u64) -> pair> =
        std::mem::transmute::<Option<unsafe fn(usize) -> pair>, Option<unsafe fn(u64) -> pair>>(
            Some(make_pair_5 as unsafe fn(usize) -> pair),
        );
    let mut q: pair = (make).unwrap()(5_u64);
    assert!(((q.a) == (5)));
    assert!(((q.b) == (10)));
    assert!(((user_function_12(1,)) == (1)));
    assert!(((library_function_13(2,)) == (2)));
    assert!(((not_last_14(3,)) == (3)));
    assert!(((in_expression_15(4,)) == (4)));
    let mut h: Option<unsafe fn(i32)> = Some(handle_11 as unsafe fn(i32));
    (h).unwrap()(5);
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut handled_6)) == (5)));
    assert!(
        ((h) != (Some(std::mem::transmute::<unsafe fn(i32) -> !, unsafe fn(i32)>(
            die_7
        ))))
    );
    h = Some(std::mem::transmute::<unsafe fn(i32) -> !, unsafe fn(i32)>(
        die_7,
    ));
    assert!(
        ((h) == (Some(std::mem::transmute::<unsafe fn(i32) -> !, unsafe fn(i32)>(
            die_7
        ))))
    );
    assert!(((h) == (*std::cell::LazyCell::force_mut(&mut *&raw mut global_handler_16))));
    assert!(
        ((h) != (Some(std::mem::transmute::<unsafe fn(i32) -> !, unsafe fn(i32)>(
            die_twice_8
        )) as Option<unsafe fn(i32)>))
    );
    call_17(h, 6);
    return 1;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const handled_6);
    std::cell::LazyCell::force(&*&raw const global_handler_16);
}

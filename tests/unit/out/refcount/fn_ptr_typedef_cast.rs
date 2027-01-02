extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn call_with_ulong_0(mut g: FnPtr<fn(u64) -> u64>) -> u64 {
    return ({ g.call(3_u64) }).wrapping_add(1_u64);
}
pub fn same_type_1(mut a: u64) -> u64 {
    return a;
}
pub fn via_size_t_param_2(mut b: usize) -> u64 {
    return (b as u64);
}
pub fn via_size_t_return_3(mut b: u64) -> usize {
    return (b as usize);
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct pair {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
pub fn pair_scaled_4(mut p: pair, mut n: usize) -> u64 {
    return (((p.a as usize).wrapping_mul(n)).wrapping_add((p.b as usize)) as u64);
}
pub fn make_pair_5(mut n: usize) -> pair {
    let mut p: pair = pair {
        a: (n as i32),
        b: ((n as i32) * 2),
    };
    return p;
}
thread_local!(
    pub static handled_6: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn die_7(mut code: i32) -> ! {
    libcc2rs::cpp2rust_exit((code - code));
}
pub fn die_twice_8(mut code: i32) -> ! {
    ({ die_7(code) });
}
pub fn die_in_loop_9(mut code: i32) -> ! {
    'loop_: while true {
        if (code > 0) {
            ({ die_7(code) });
        }
        code.postfix_inc();
    }
    panic!("ub: noreturn function returns")
}
pub fn die_in_return_10(mut code: i32) -> ! {
    if (code > 0) {
        ({ die_7(code) });
    }
    std::process::abort();
}
pub fn handle_11(mut code: i32) {
    handled_6.with(|rc| *rc.borrow_mut() += code);
}
pub fn user_function_12(mut x: i32) -> i32 {
    if (x > 0) {
        return x;
    }
    ({ die_twice_8(x) });
}
pub fn library_function_13(mut x: i32) -> i32 {
    if (x > 0) {
        return x;
    }
    libcc2rs::cpp2rust_exit((1));
}
pub fn not_last_14(mut x: i32) -> i32 {
    if (x > 0) {
        return x;
    } else {
        ({ die_in_loop_9(x) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn in_expression_15(mut x: i32) -> i32 {
    return if (x > 0) {
        x
    } else {
        {
            ({ die_in_return_10(x) });
            0
        }
    };
}
thread_local!(
    pub static global_handler_16: Value<FnPtr<fn(i32)>> = Rc::new(RefCell::new(
        FnPtr::<fn(i32) -> !>::new(die_7).cast::<fn(i32)>(),
    ));
);
pub fn call_17(mut h: FnPtr<fn(i32)>, mut code: i32) {
    ({ h.call(code) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((({ call_with_ulong_0(FnPtr::<fn(u64) -> u64>::new(same_type_1),) }) == 4_u64));
    assert!(
        (({
            call_with_ulong_0(
                (FnPtr::<fn(usize) -> u64>::new(via_size_t_param_2)).cast::<fn(u64) -> u64>(),
            )
        }) == 4_u64)
    );
    assert!(
        (({
            call_with_ulong_0(
                FnPtr::<fn(u64) -> usize>::new(via_size_t_return_3).cast::<fn(u64) -> u64>(),
            )
        }) == 4_u64)
    );
    let mut original: FnPtr<fn(usize) -> u64> = FnPtr::<fn(usize) -> u64>::new(via_size_t_param_2);
    let mut adapted: FnPtr<fn(u64) -> u64> = original.cast::<fn(u64) -> u64>();
    let mut back: FnPtr<fn(usize) -> u64> = adapted.cast::<fn(usize) -> u64>();
    assert!(({ (back).clone() } == { (original).clone() }));
    assert!((({ back.call(5_usize,) }) == 5_u64));
    let mut scaled: FnPtr<fn(pair, u64) -> u64> =
        FnPtr::<fn(pair, usize) -> u64>::new(pair_scaled_4).cast::<fn(pair, u64) -> u64>();
    let mut p: pair = pair { a: 3, b: 4 };
    assert!((({ scaled.call(p, 10_u64,) }) == 34_u64));
    let mut make: FnPtr<fn(u64) -> pair> =
        FnPtr::<fn(usize) -> pair>::new(make_pair_5).cast::<fn(u64) -> pair>();
    let mut q: pair = ({ make.call(5_u64) });
    assert!((q.a == 5));
    assert!((q.b == 10));
    assert!((({ user_function_12(1,) }) == 1));
    assert!((({ library_function_13(2,) }) == 2));
    assert!((({ not_last_14(3,) }) == 3));
    assert!((({ in_expression_15(4,) }) == 4));
    let mut h: FnPtr<fn(i32)> = FnPtr::<fn(i32)>::new(handle_11);
    ({ h.call(5) });
    assert!((handled_6.with(|rc| *rc.borrow()) == 5));
    assert!(({ (h).clone() } != { FnPtr::<fn(i32) -> !>::new(die_7).cast::<fn(i32)>() }));
    h = FnPtr::<fn(i32) -> !>::new(die_7).cast::<fn(i32)>();
    assert!(({ (h).clone() } == { FnPtr::<fn(i32) -> !>::new(die_7).cast::<fn(i32)>() }));
    assert!(
        ({ ({ (h).clone() } == { (*global_handler_16.with(Value::clone).borrow()).clone() }) })
    );
    assert!(({ (h).clone() } != { FnPtr::<fn(i32) -> !>::new(die_twice_8).cast::<fn(i32)>() }));
    ({ call_17((h).clone(), 6) });
    return 1;
}
pub fn __cpp2rust_init_globals() {
    let _ = handled_6.with(|_| ());
    let _ = global_handler_16.with(|_| ());
}

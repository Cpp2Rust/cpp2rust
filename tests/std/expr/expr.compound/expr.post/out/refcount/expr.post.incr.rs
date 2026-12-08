extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static global_counter_0: Value<i32> = Rc::new(RefCell::new(10));
);
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(16)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(8)]
    pub y: f64,
}
pub fn take_1(mut value: i32, mut seen: Ptr<i32>) -> i32 {
    seen.write(value);
    return value;
}
pub fn test_2() {
    let x: Value<i32> = Rc::new(RefCell::new(0));
    let mut old: i32 = { TrivialPostfixIncrement::postfix_increment(&mut (*x.borrow_mut())) };
    assert!(({ (old == 0) && ((*x.borrow()) == 1) }));
    {
        TrivialPostfixIncrement::postfix_increment(&mut (*x.borrow_mut()))
    };
    assert!(({ ((*x.borrow()) == 2) }));
    let r: Ptr<i32> = x.as_pointer();
    let mut via_ref: i32 = { r.with_mut(|__v| TrivialPostfixIncrement::postfix_increment(__v)) };
    assert!(({ (via_ref == 2) && ((*x.borrow()) == 3) }));
    let mut px: Ptr<i32> = (x.as_pointer());
    let mut via_ptr: i32 = { px.with_mut(|__v| TrivialPostfixIncrement::postfix_increment(__v)) };
    assert!(({ (via_ptr == 3) && ((*x.borrow()) == 4) }));
    let mut u: u32 = !0_u32;
    let mut before: u32 = TrivialPostfixIncrement::postfix_increment(&mut u);
    assert!((before == !0_u32) && (u == 0_u32));
    let mut c: i8 = ('a' as i8);
    let mut c_old: i8 = TrivialPostfixIncrement::postfix_increment(&mut c);
    assert!(((c_old as i32) == (('a' as i8) as i32)) && ((c as i32) == (('b' as i8) as i32)));
    let mut d: f64 = 1.5_f64;
    let mut d_old: f64 = TrivialPostfixIncrement::postfix_increment(&mut d);
    assert!((d_old == 1.5_f64) && (d == 2.5_f64));
    let mut g_old: i32 = global_counter_0
        .with(|rc| TrivialPostfixIncrement::postfix_increment(&mut *rc.borrow_mut()));
    assert!((g_old == 10) && (global_counter_0.with(|rc| *rc.borrow()) == 11));
    let pt: Value<Point> = Rc::new(RefCell::new(Point { x: 1, y: 0.5_f64 }));
    let mut pp: Ptr<Point> = (pt.as_pointer());
    let mut field_old: i32 =
        { field!(pp, x).with_mut(|__v| TrivialPostfixIncrement::postfix_increment(__v)) };
    assert!((field_old == 1) && ({ (*pt.borrow()).x } == 2));
    {
        TrivialPostfixIncrement::postfix_increment(&mut (*pt.borrow_mut()).y)
    };
    assert!(({ (*pt.borrow()).y } == 1.5_f64));
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([1, 2, 3])));
    let mut i: i32 = 0;
    let mut elem_old: i32 = {
        TrivialPostfixIncrement::postfix_increment(
            &mut (*a.borrow_mut())[(TrivialPostfixIncrement::postfix_increment(&mut i)) as usize],
        )
    };
    assert!(({ ((elem_old == 1) && ((*a.borrow())[(0) as usize] == 2)) && (i == 1) }));
    let mut p: Ptr<i32> = a.decay();
    let mut first: i32 = (TrivialPostfixIncrement::postfix_increment(&mut p).read());
    assert!((first == 2) && ({ (p).clone() } == { a.decay().offset((1) as isize) }));
    TrivialPostfixIncrement::postfix_increment(&mut p).write(7);
    assert!(
        ({
            ((*a.borrow())[(1) as usize] == 7)
                && ({ (p).clone() } == { a.decay().offset((2) as isize) })
        })
    );
    let q: Value<Ptr<i32>> = Rc::new(RefCell::new(a.decay()));
    let mut qq: Ptr<Ptr<i32>> = (q.as_pointer());
    let mut q_old: Ptr<i32> = {
        let _ptr = qq.clone();
        let mut __v = _ptr.read();
        let __r = TrivialPostfixIncrement::postfix_increment(&mut __v);
        _ptr.write(__v);
        __r
    };
    assert!(
        ({
            ({ (q_old).clone() } == { a.decay() })
                && ({ (*q.borrow()).clone() } == { a.decay().offset((1) as isize) })
        })
    );
    let seen: Value<i32> = Rc::new(RefCell::new(0));
    let mut passed: i32 = ({
        take_1(
            { TrivialPostfixIncrement::postfix_increment(&mut (*x.borrow_mut())) },
            (seen.as_pointer()),
        )
    });
    assert!(({ ((passed == 4) && ((*seen.borrow()) == 4)) && ((*x.borrow()) == 5) }));
    let mut sum: i32 = 0;
    {
        let mut k: usize = 0_usize;
        'loop_: while (k < 3_usize) {
            'for_body: {
                sum += (k as i32);
            }
            TrivialPostfixIncrement::postfix_increment(&mut k);
        }
    }
    assert!((sum == 3));
}
pub fn test_3() {
    let mut n: i32 = 3;
    let mut iterations: i32 = 0;
    'loop_: while (TrivialPostfixDecrement::postfix_decrement(&mut n) != 0) {
        TrivialPrefixIncrement::prefix_increment(&mut iterations);
    }
    assert!((iterations == 3) && (n == -1_i32));
    let mut u: u32 = 0_u32;
    let mut u_old: u32 = TrivialPostfixDecrement::postfix_decrement(&mut u);
    assert!((u_old == 0_u32) && (u == !0_u32));
    let mut d: f64 = 0.5_f64;
    let mut d_old: f64 = TrivialPostfixDecrement::postfix_decrement(&mut d);
    assert!((d_old == 0.5_f64) && (d == -0.5_f64));
    let mut g_old: i32 = global_counter_0
        .with(|rc| TrivialPostfixDecrement::postfix_decrement(&mut *rc.borrow_mut()));
    assert!((g_old == 11) && (global_counter_0.with(|rc| *rc.borrow()) == 10));
    let pt: Value<Point> = Rc::new(RefCell::new(Point { x: 5, y: 2_f64 }));
    let mut pp: Ptr<Point> = (pt.as_pointer());
    let mut field_old: i32 =
        { field!(pp, x).with_mut(|__v| TrivialPostfixDecrement::postfix_decrement(__v)) };
    assert!((field_old == 5) && ({ (*pt.borrow()).x } == 4));
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([1, 2, 3])));
    let mut p: Ptr<i32> = a.decay().offset((2) as isize);
    let mut last: i32 = (TrivialPostfixDecrement::postfix_decrement(&mut p).read());
    assert!((last == 3) && ({ (p).clone() } == { a.decay().offset((1) as isize) }));
    let mut q: Ptr<i32> = TrivialPostfixDecrement::postfix_decrement(&mut p);
    assert!(
        ({ (q).clone() } == { a.decay().offset((1) as isize) })
            && ({ (p).clone() } == { a.decay() })
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_2() });
    ({ test_3() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = global_counter_0.with(|_| ());
}

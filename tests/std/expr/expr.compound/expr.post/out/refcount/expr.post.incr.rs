extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static global_counter_0: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(10));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(global_counter_0.with(Value::clone).as_pointer())
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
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
    let mut old: i32 = (*x.borrow_mut()).postfix_inc();
    assert!(({ (old == 0) && ((*x.borrow()) == 1) }));
    (*x.borrow_mut()).postfix_inc();
    assert!(({ ((*x.borrow()) == 2) }));
    let r: Ptr<i32> = x.as_pointer();
    let mut via_ref: i32 = r.with_mut(|__v| __v.postfix_inc());
    assert!(({ (via_ref == 2) && ((*x.borrow()) == 3) }));
    let mut px: Ptr<i32> = (x.as_pointer());
    let mut via_ptr: i32 = px.with_mut(|__v| __v.postfix_inc());
    assert!(({ (via_ptr == 3) && ((*x.borrow()) == 4) }));
    let mut u: u32 = !0_u32;
    let mut before: u32 = u.postfix_inc();
    assert!((before == !0_u32) && (u == 0_u32));
    let mut c: i8 = ('a' as i8);
    let mut c_old: i8 = c.postfix_inc();
    assert!(((c_old as i32) == (('a' as i8) as i32)) && ((c as i32) == (('b' as i8) as i32)));
    let mut d: f64 = 1.5_f64;
    let mut d_old: f64 = d.postfix_inc();
    assert!((d_old == 1.5_f64) && (d == 2.5_f64));
    let mut g_old: i32 = (*global_counter_0.with(Value::clone).borrow_mut()).postfix_inc();
    assert!((g_old == 10) && (global_counter_0.with(|rc| *rc.borrow()) == 11));
    let pt: Value<Point> = Rc::new(RefCell::new(Point { x: 1, y: 0.5_f64 }));
    let mut pp: Ptr<Point> = (pt.as_pointer());
    let mut field_old: i32 = field!(pp, x).with_mut(|__v| __v.postfix_inc());
    assert!((field_old == 1) && ({ (*pt.borrow()).x } == 2));
    (*pt.borrow_mut()).y.postfix_inc();
    assert!(({ (*pt.borrow()).y } == 1.5_f64));
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([1, 2, 3])));
    let mut i: i32 = 0;
    let mut elem_old: i32 = (*a.borrow_mut())[(i.postfix_inc()) as usize].postfix_inc();
    assert!(({ ((elem_old == 1) && ((*a.borrow())[(0) as usize] == 2)) && (i == 1) }));
    let mut p: Ptr<i32> = a.decay();
    let mut first: i32 = (p.postfix_inc().read());
    assert!((first == 2) && ({ (p).clone() } == { a.decay().offset((1) as isize) }));
    p.postfix_inc().write(7);
    assert!(
        ({
            ((*a.borrow())[(1) as usize] == 7)
                && ({ (p).clone() } == { a.decay().offset((2) as isize) })
        })
    );
    let q: Value<Ptr<i32>> = Rc::new(RefCell::new(a.decay()));
    let mut qq: Ptr<Ptr<i32>> = (q.as_pointer());
    let mut q_old: Ptr<i32> = qq.with_mut(|__v| __v.postfix_inc());
    assert!(
        ({
            ({ (q_old).clone() } == { a.decay() })
                && ({ (*q.borrow()).clone() } == { a.decay().offset((1) as isize) })
        })
    );
    let seen: Value<i32> = Rc::new(RefCell::new(0));
    let mut passed: i32 = ({ take_1({ (*x.borrow_mut()).postfix_inc() }, (seen.as_pointer())) });
    assert!(({ ((passed == 4) && ((*seen.borrow()) == 4)) && ((*x.borrow()) == 5) }));
    let mut sum: i32 = 0;
    {
        let mut k: usize = 0_usize;
        'loop_: while (k < 3_usize) {
            'for_body: {
                sum += (k as i32);
            }
            k.postfix_inc();
        }
    }
    assert!((sum == 3));
}
pub fn test_3() {
    let mut n: i32 = 3;
    let mut iterations: i32 = 0;
    'loop_: while (n.postfix_dec() != 0) {
        iterations.prefix_inc();
    }
    assert!((iterations == 3) && (n == -1_i32));
    let mut u: u32 = 0_u32;
    let mut u_old: u32 = u.postfix_dec();
    assert!((u_old == 0_u32) && (u == !0_u32));
    let mut d: f64 = 0.5_f64;
    let mut d_old: f64 = d.postfix_dec();
    assert!((d_old == 0.5_f64) && (d == -0.5_f64));
    let mut g_old: i32 = (*global_counter_0.with(Value::clone).borrow_mut()).postfix_dec();
    assert!((g_old == 11) && (global_counter_0.with(|rc| *rc.borrow()) == 10));
    let pt: Value<Point> = Rc::new(RefCell::new(Point { x: 5, y: 2_f64 }));
    let mut pp: Ptr<Point> = (pt.as_pointer());
    let mut field_old: i32 = field!(pp, x).with_mut(|__v| __v.postfix_dec());
    assert!((field_old == 5) && ({ (*pt.borrow()).x } == 4));
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([1, 2, 3])));
    let mut p: Ptr<i32> = a.decay().offset((2) as isize);
    let mut last: i32 = (p.postfix_dec().read());
    assert!((last == 3) && ({ (p).clone() } == { a.decay().offset((1) as isize) }));
    let mut q: Ptr<i32> = p.postfix_dec();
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

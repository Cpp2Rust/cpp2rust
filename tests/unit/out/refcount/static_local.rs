#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn foo_0() -> i32 {
    kX1_4.with(|rc| *rc.borrow_mut() += 1);
    return ((kX1_4.with(|rc| *rc.borrow()) + kX2_5.with(|rc| *rc.borrow()))
        + static_i_1.with(|rc| *rc.borrow()));
}
thread_local!(
    static static_i_1: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    static static_f_2: Value<f32> = Rc::new(RefCell::new(0_f32));
);
thread_local!(
    static static_b_3: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    static kX1_4: Value<i32> = Rc::new(RefCell::new(1));
);
thread_local!(
    static kX2_5: Value<i32> = Rc::new(RefCell::new(2));
);
pub fn from_local_class_6() -> i32 {
    return {
        temporary!(__tmp_0: Value<S_8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<S_8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (({
            (temporary!(__tmp_0 = Rc::new(RefCell::new(<S_8>::default()))))
                .bind_lvalue_const()
                .get()
        }) + ({
            (temporary!(__tmp_1 = Rc::new(RefCell::new(<S_8>::default()))))
                .bind_lvalue_const()
                .get()
        }))
    };
}
thread_local!(
    static x_7: Value<i32> = Rc::new(RefCell::new(3));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct S_8 {}
impl S_8 {
    pub fn get(self: LvalueRef<Const<Self>>) -> i32 {
        let this = self.as_pointer();
        return (*(*x_7.with(Value::clone).borrow_mut()).prefix_inc());
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((((({ foo_0() }) + ({ foo_0() })) + ({ foo_0() })) == 15));
    assert!((({ from_local_class_6() }) == 9));
    assert!((({ from_local_class_6() }) == 13));
    return 0;
}
pub fn __cpp2rust_init_globals() {}

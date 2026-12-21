#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let plain: Ptr<i32> = x.as_pointer();
    let read_only: Ptr<i32> = x.as_pointer();
    plain.write(2);
    assert!(((read_only.read()) == 2));
    assert!(({ (read_only).clone() } == { (x.as_pointer()) }));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p5_3_reference_to_rvalue_Counter {
    #[offset(0)]
    pub count: i32,
}
pub fn make_1(mut count: i32) -> p5_3_reference_to_rvalue_Counter {
    return p5_3_reference_to_rvalue_Counter { count: count };
}
pub fn test_2() {
    temporary!(__tmp_0: Value<p5_3_reference_to_rvalue_Counter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    let kept: Ptr<p5_3_reference_to_rvalue_Counter> =
        temporary!(__tmp_0 = Rc::new(RefCell::new(({ make_1(3,) }))));
    temporary!(__tmp_1: Value<p5_3_reference_to_rvalue_Counter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    let owned: Ptr<p5_3_reference_to_rvalue_Counter> =
        temporary!(__tmp_1 = Rc::new(RefCell::new(({ make_1(4,) }))));
    {
        field!(owned, count).with_mut(|__v| *__v = *__v + 1)
    };
    assert!((kept.with(|__s| __s.count) == 3));
    assert!((owned.with(|__s| __s.count) == 5));
    temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    let number: Ptr<i32> = temporary!(__tmp_2 = Rc::new(RefCell::new(7)));
    temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    let temporary: Ptr<i32> = temporary!(__tmp_3 = Rc::new(RefCell::new(8)));
    {
        temporary.with_mut(|__v| *__v = *__v + 1)
    };
    assert!(((number.read()) == 7));
    assert!(((temporary.read()) == 9));
}
pub fn which_3(_a0: LvalueRef<i32>) -> i32 {
    let _a0 = _a0.as_pointer();
    return 1;
}
pub fn which_4(_a0: LvalueRef<Const<i32>>) -> i32 {
    let _a0 = _a0.as_pointer();
    return 2;
}
pub fn which_5(_a0: RvalueRef<i32>) -> i32 {
    let _a0 = _a0.as_pointer();
    return 3;
}
pub fn test_6() {
    let x: Value<i32> = Rc::new(RefCell::new(0));
    let y: Value<i32> = Rc::new(RefCell::new(0));
    assert!((({ which_3(LvalueRef::bind(x.as_pointer()),) }) == 1));
    assert!((({ which_4(LvalueRef::bind(y.as_pointer()),) }) == 2));
    {
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_4 = Rc::new(RefCell::new(5)));
                which_5(RvalueRef::bind(__tmp_4.as_pointer()))
            }) == 3)
        )
    };
    assert!((({ which_5(RvalueRef::bind(x.as_pointer()),) }) == 3));
}
pub fn which_7(_a0: LvalueRef<Const<i32>>) -> i32 {
    let _a0 = _a0.as_pointer();
    return 1;
}
pub fn which_8(_a0: RvalueRef<i32>) -> i32 {
    let _a0 = _a0.as_pointer();
    return 2;
}
pub fn test_9() {
    let x: Value<i32> = Rc::new(RefCell::new(0));
    assert!((({ which_7(LvalueRef::bind(x.as_pointer()),) }) == 1));
    assert!((({ which_8(RvalueRef::bind(x.as_pointer()),) }) == 2));
    {
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_5 = Rc::new(RefCell::new(3)));
                which_8(RvalueRef::bind(__tmp_5.as_pointer()))
            }) == 2)
        )
    };
}
pub fn test_10() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let moved: Ptr<i32> = x.as_pointer();
    moved.write(6);
    assert!(({ ((*x.borrow()) == 6) }));
    assert!(({ (moved).clone() } == { (x.as_pointer()) }));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_2() });
    ({ test_6() });
    ({ test_9() });
    ({ test_10() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}

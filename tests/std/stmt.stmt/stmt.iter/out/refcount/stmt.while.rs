extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static ctorCount_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static dtorCount_1: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    ConstructibleFrom,
    DefaultConstructible,
    Memberwise,
    CopyConstructible,
    Movable,
)]
#[memberwise(copy_assign)]
#[constructible_from(i32, construct, value)]
#[byte_size(4)]
pub struct p2_condition_variable_created_each_iteration_ConvertsToBool {
    #[offset(0)]
    pub value: i32,
}
impl p2_condition_variable_created_each_iteration_ConvertsToBool {
    pub fn construct(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
        (*ctorCount_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn to_bool(this: Ptr<Self>) -> bool {
        return (this.with(|__s| __s.value) != 0);
    }
}
impl Destructible for p2_condition_variable_created_each_iteration_ConvertsToBool {
    fn destroy(this: Ptr<Self>) {
        (*dtorCount_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl
    ConversionFunction<
        bool,
        LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: Ptr<bool>,
    ) {
        let this = &this.as_pointer();
        to.write(((*this).with(|__s| __s.value) != 0));
        return;
    }
}
pub fn test_2() {
    let mut remaining: i32 = 2;
    let mut iterations: i32 = 0;
    'loop_: loop {
        object!(
            condition,
            p2_condition_variable_created_each_iteration_ConvertsToBool(remaining)
        );
        if !({
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                LvalueRef::bind(condition.as_pointer()),
                Ptr::clone(&__v.as_pointer()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }) {
            break;
        }
        iterations.prefix_inc();
        assert!(({ (*condition.borrow()).value } == remaining));
        assert!((ctorCount_0.with(|rc| *rc.borrow()) == iterations));
        assert!((dtorCount_1.with(|rc| *rc.borrow()) == (iterations - 1)));
        remaining.prefix_dec();
    }
    assert!((iterations == 2));
    assert!((ctorCount_0.with(|rc| *rc.borrow()) == 3));
    assert!((dtorCount_1.with(|rc| *rc.borrow()) == 3));
}
thread_local!(
    pub static ctorCount_3: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static dtorCount_4: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    ConstructibleFrom,
    DefaultConstructible,
    Memberwise,
    CopyConstructible,
    Movable,
)]
#[memberwise(copy_assign)]
#[constructible_from(i32, construct, value)]
#[byte_size(4)]
pub struct p2_continue_destroys_condition_variable_ConvertsToBool {
    #[offset(0)]
    pub value: i32,
}
impl p2_continue_destroys_condition_variable_ConvertsToBool {
    pub fn construct(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
        (*ctorCount_3.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn to_bool(this: Ptr<Self>) -> bool {
        return (this.with(|__s| __s.value) != 0);
    }
}
impl Destructible for p2_continue_destroys_condition_variable_ConvertsToBool {
    fn destroy(this: Ptr<Self>) {
        (*dtorCount_4.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl
    ConversionFunction<
        bool,
        LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: Ptr<bool>,
    ) {
        let this = &this.as_pointer();
        to.write(((*this).with(|__s| __s.value) != 0));
        return;
    }
}
pub fn test_5() {
    let mut remaining: i32 = 3;
    let mut continued: i32 = 0;
    let mut completed: i32 = 0;
    'loop_: loop {
        object!(
            condition,
            p2_continue_destroys_condition_variable_ConvertsToBool(remaining)
        );
        if !({
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                LvalueRef::bind(condition.as_pointer()),
                Ptr::clone(&__v.as_pointer()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }) {
            break;
        }
        remaining.prefix_dec();
        if ({ (*condition.borrow()).value } == 3) {
            continued.prefix_inc();
            continue 'loop_;
        }
        assert!((ctorCount_3.with(|rc| *rc.borrow()) == 2));
        assert!((dtorCount_4.with(|rc| *rc.borrow()) == 1));
        completed.prefix_inc();
        break;
    }
    assert!((continued == 1));
    assert!((completed == 1));
    assert!((remaining == 1));
    assert!((ctorCount_3.with(|rc| *rc.borrow()) == 2));
    assert!((dtorCount_4.with(|rc| *rc.borrow()) == 2));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_2() });
    ({ test_5() });
    return 0;
}
pub trait p2_condition_variable_created_each_iteration_ConvertsToBoolImpl {
    fn construct(&self, value: i32);
}
impl p2_condition_variable_created_each_iteration_ConvertsToBoolImpl
    for Ptr<p2_condition_variable_created_each_iteration_ConvertsToBool>
{
    fn construct(&self, mut value: i32) {
        field!((*self), value).write(value);
        (*ctorCount_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub trait p2_continue_destroys_condition_variable_ConvertsToBoolImpl {
    fn construct(&self, value: i32);
}
impl p2_continue_destroys_condition_variable_ConvertsToBoolImpl
    for Ptr<p2_continue_destroys_condition_variable_ConvertsToBool>
{
    fn construct(&self, mut value: i32) {
        field!((*self), value).write(value);
        (*ctorCount_3.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = ctorCount_0.with(|_| ());
    let _ = dtorCount_1.with(|_| ());
    let _ = ctorCount_3.with(|_| ());
    let _ = dtorCount_4.with(|_| ());
}

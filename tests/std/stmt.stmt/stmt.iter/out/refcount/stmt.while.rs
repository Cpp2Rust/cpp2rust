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
    DefaultConstructible,
    Memberwise,
    CopyConstructible,
    Movable,
)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, value(i32))]
#[conversion_function(conversion_function_3, bool, const_lvalue_ref, explicit)]
#[byte_size(4)]
pub struct p2_condition_variable_created_each_iteration_ConvertsToBool {
    #[offset(0)]
    pub value: i32,
}
impl p2_condition_variable_created_each_iteration_ConvertsToBool {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
        (*ctorCount_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn conversion_function_3(
        this: LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        __return: Ptr<bool>,
    ) {
        let this = this.as_pointer();
        __return.write((this.with(|__s| __s.value) != 0));
        return;
    }
}
impl Destructible for p2_condition_variable_created_each_iteration_ConvertsToBool {
    fn destroy(this: Ptr<Self>) {
        (*dtorCount_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub fn test_2() {
    let mut remaining: i32 = 2;
    let mut iterations: i32 = 0;
    'loop_: loop {
        object!(
            condition,
            p2_condition_variable_created_each_iteration_ConvertsToBool::constructor_1(remaining)
        );
        if !({
            let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function_3(<LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool >>>::bind(condition .as_pointer() ), Ptr::clone(&__v.as_pointer()));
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
    DefaultConstructible,
    Memberwise,
    CopyConstructible,
    Movable,
)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, value(i32))]
#[conversion_function(conversion_function_3, bool, const_lvalue_ref, explicit)]
#[byte_size(4)]
pub struct p2_continue_destroys_condition_variable_ConvertsToBool {
    #[offset(0)]
    pub value: i32,
}
impl p2_continue_destroys_condition_variable_ConvertsToBool {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
        (*ctorCount_3.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn conversion_function_3(
        this: LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        __return: Ptr<bool>,
    ) {
        let this = this.as_pointer();
        __return.write((this.with(|__s| __s.value) != 0));
        return;
    }
}
impl Destructible for p2_continue_destroys_condition_variable_ConvertsToBool {
    fn destroy(this: Ptr<Self>) {
        (*dtorCount_4.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub fn test_5() {
    let mut remaining: i32 = 3;
    let mut continued: i32 = 0;
    let mut completed: i32 = 0;
    'loop_: loop {
        object!(
            condition,
            p2_continue_destroys_condition_variable_ConvertsToBool::constructor_1(remaining)
        );
        if !({
            let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function_3(
                <LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>>::bind(
                    condition.as_pointer(),
                ),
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
pub fn __cpp2rust_init_globals() {
    let _ = ctorCount_0.with(|_| ());
    let _ = dtorCount_1.with(|_| ());
    let _ = ctorCount_3.with(|_| ());
    let _ = dtorCount_4.with(|_| ());
}

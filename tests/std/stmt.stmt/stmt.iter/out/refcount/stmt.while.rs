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
#[derive(Clone, CppRecord, VaArg, DefaultConstructible, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy)]
#[constructor(constructor_1, i32)]
#[conversion_function(to_bool, LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool >>, bool , explicit)]
#[byte_size(4)]
pub struct p2_condition_variable_created_each_iteration_ConvertsToBool {
    #[offset(0)]
    pub value: i32,
}
impl p2_condition_variable_created_each_iteration_ConvertsToBool {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
        PrefixIncrement::prefix_increment((ctorCount_0.with(|v| v.as_pointer())).bind_lvalue());
    }
    pub fn to_bool(this: Ptr<Self>) -> bool {
        return (this.with(|__s| __s.value) != 0);
    }
}
impl Destructible for p2_condition_variable_created_each_iteration_ConvertsToBool {
    fn destroy(this: Ptr<Self>) {
        PrefixIncrement::prefix_increment((dtorCount_1.with(|v| v.as_pointer())).bind_lvalue());
    }
}
pub fn test_2() {
    let remaining: Value<i32> = Rc::new(RefCell::new(2));
    let iterations: Value<i32> = Rc::new(RefCell::new(0));
    'loop_: loop {
        object!(
            condition,
            p2_condition_variable_created_each_iteration_ConvertsToBool::constructor_1({
                (*remaining.borrow())
            })
        );
        if !({
            p2_condition_variable_created_each_iteration_ConvertsToBool::to_bool(
                condition.as_pointer(),
            )
        }) {
            break;
        }
        PrefixIncrement::prefix_increment((iterations.as_pointer()).bind_lvalue());
        assert!(({ ({ (*condition.borrow()).value } == (*remaining.borrow())) }));
        assert!(({ (ctorCount_0.with(|rc| *rc.borrow()) == (*iterations.borrow())) }));
        assert!(({ (dtorCount_1.with(|rc| *rc.borrow()) == ((*iterations.borrow()) - 1)) }));
        PrefixDecrement::prefix_decrement((remaining.as_pointer()).bind_lvalue());
    }
    assert!(({ ((*iterations.borrow()) == 2) }));
    assert!((ctorCount_0.with(|rc| *rc.borrow()) == 3));
    assert!((dtorCount_1.with(|rc| *rc.borrow()) == 3));
}
thread_local!(
    pub static ctorCount_3: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static dtorCount_4: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(Clone, CppRecord, VaArg, DefaultConstructible, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy)]
#[constructor(constructor_1, i32)]
#[conversion_function(to_bool, LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool >>, bool , explicit)]
#[byte_size(4)]
pub struct p2_continue_destroys_condition_variable_ConvertsToBool {
    #[offset(0)]
    pub value: i32,
}
impl p2_continue_destroys_condition_variable_ConvertsToBool {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
        PrefixIncrement::prefix_increment((ctorCount_3.with(|v| v.as_pointer())).bind_lvalue());
    }
    pub fn to_bool(this: Ptr<Self>) -> bool {
        return (this.with(|__s| __s.value) != 0);
    }
}
impl Destructible for p2_continue_destroys_condition_variable_ConvertsToBool {
    fn destroy(this: Ptr<Self>) {
        PrefixIncrement::prefix_increment((dtorCount_4.with(|v| v.as_pointer())).bind_lvalue());
    }
}
pub fn test_5() {
    let remaining: Value<i32> = Rc::new(RefCell::new(3));
    let continued: Value<i32> = Rc::new(RefCell::new(0));
    let completed: Value<i32> = Rc::new(RefCell::new(0));
    'loop_: loop {
        object!(
            condition,
            p2_continue_destroys_condition_variable_ConvertsToBool::constructor_1({
                (*remaining.borrow())
            })
        );
        if !({
            p2_continue_destroys_condition_variable_ConvertsToBool::to_bool(condition.as_pointer())
        }) {
            break;
        }
        PrefixDecrement::prefix_decrement((remaining.as_pointer()).bind_lvalue());
        if ({ (*condition.borrow()).value } == 3) {
            PrefixIncrement::prefix_increment((continued.as_pointer()).bind_lvalue());
            continue 'loop_;
        }
        assert!((ctorCount_3.with(|rc| *rc.borrow()) == 2));
        assert!((dtorCount_4.with(|rc| *rc.borrow()) == 1));
        PrefixIncrement::prefix_increment((completed.as_pointer()).bind_lvalue());
        break;
    }
    assert!(({ ((*continued.borrow()) == 1) }));
    assert!(({ ((*completed.borrow()) == 1) }));
    assert!(({ ((*remaining.borrow()) == 1) }));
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

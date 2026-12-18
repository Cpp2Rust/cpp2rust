extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct p4_implicit_object_parameter_type_Counter {
    #[offset(0)]
    pub value: i32,
}
impl p4_implicit_object_parameter_type_Counter {
    pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_pointer();
        return this.with(|__s| __s.value);
    }
    pub fn bump(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            field!(this, value).with_mut(|__v| *__v = *__v + 1)
        };
    }
    pub fn get_lvalue(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_pointer();
        return (this.with(|__s| __s.value) + 10);
    }
    pub fn get_rvalue(this: RvalueRef<Const<Self>>) -> i32 {
        let this = this.as_pointer();
        return (this.with(|__s| __s.value) + 20);
    }
    pub fn bump_lvalue(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            field!(this, value).with_mut(|__v| *__v = *__v + 2)
        };
    }
    pub fn take(this: RvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        let mut taken: i32 = this.with(|__s| __s.value);
        field!(this, value).write(0);
        return taken;
    }
    pub fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_pointer();
        return ((({
            p4_implicit_object_parameter_type_Counter::get(LvalueRef::bind(this.clone()))
        }) + ({
            p4_implicit_object_parameter_type_Counter::get_lvalue(LvalueRef::bind(this.clone()))
        })) + ({
            p4_implicit_object_parameter_type_Counter::get_rvalue(RvalueRef::bind((this).clone()))
        }));
    }
    pub fn bump_twice(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ p4_implicit_object_parameter_type_Counter::bump(LvalueRef::bind(this.clone())) });
        ({ p4_implicit_object_parameter_type_Counter::bump_lvalue(LvalueRef::bind(this.clone())) });
    }
    pub fn consume(this: RvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        ({ p4_implicit_object_parameter_type_Counter::bump_twice(LvalueRef::bind(this.clone())) });
        return (({
            p4_implicit_object_parameter_type_Counter::take(RvalueRef::bind((this).clone()))
        }) + ({
            p4_implicit_object_parameter_type_Counter::get_rvalue(RvalueRef::bind((this).clone()))
        }));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p4_implicit_object_parameter_type_Counter {
    fn default() -> Self {
        { p4_implicit_object_parameter_type_Counter { value: 1 } }
    }
}
pub fn test_0() {
    let counter: Value<p4_implicit_object_parameter_type_Counter> = Rc::new(RefCell::new(
        <p4_implicit_object_parameter_type_Counter>::default(),
    ));
    assert!(
        (({
            p4_implicit_object_parameter_type_Counter::get(LvalueRef::bind(counter.as_pointer()))
        }) == 1)
    );
    ({ p4_implicit_object_parameter_type_Counter::bump(LvalueRef::bind(counter.as_pointer())) });
    ({
        p4_implicit_object_parameter_type_Counter::bump_lvalue(LvalueRef::bind(
            counter.as_pointer(),
        ))
    });
    assert!(
        (({
            p4_implicit_object_parameter_type_Counter::get_lvalue(LvalueRef::bind(
                counter.as_pointer(),
            ))
        }) == 14)
    );
    assert!(
        (({
            p4_implicit_object_parameter_type_Counter::get_rvalue(RvalueRef::bind(
                counter.as_pointer(),
            ))
        }) == 24)
    );
    assert!(
        (({
            p4_implicit_object_parameter_type_Counter::sum(LvalueRef::bind(counter.as_pointer()))
        }) == ((4 + 14) + 24))
    );
    ({
        p4_implicit_object_parameter_type_Counter::bump_twice(LvalueRef::bind(counter.as_pointer()))
    });
    assert!(
        (({
            p4_implicit_object_parameter_type_Counter::get(LvalueRef::bind(counter.as_pointer()))
        }) == 7)
    );
    assert!(
        (({
            p4_implicit_object_parameter_type_Counter::consume(RvalueRef::bind(
                counter.as_pointer(),
            ))
        }) == (10 + 20))
    );
    assert!(
        (({
            p4_implicit_object_parameter_type_Counter::get(LvalueRef::bind(counter.as_pointer()))
        }) == 0)
    );
    let fixed: Value<p4_implicit_object_parameter_type_Counter> = Rc::new(RefCell::new(
        <p4_implicit_object_parameter_type_Counter>::default(),
    ));
    assert!(
        ((({
            p4_implicit_object_parameter_type_Counter::get(LvalueRef::bind(fixed.as_pointer()))
        }) + ({
            p4_implicit_object_parameter_type_Counter::get_lvalue(LvalueRef::bind(
                fixed.as_pointer(),
            ))
        })) == (1 + 11))
    );
    assert!(
        (({
            p4_implicit_object_parameter_type_Counter::get_rvalue(RvalueRef::bind(
                fixed.as_pointer(),
            ))
        }) == 21)
    );
    assert!(
        (({
            p4_implicit_object_parameter_type_Counter::sum(LvalueRef::bind(fixed.as_pointer()))
        }) == ((1 + 11) + 21))
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter {
    #[offset(0)]
    pub value: i32,
}
impl p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter {
    pub fn bump(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        {
            field!(this, value).with_mut(|__v| *__v = *__v + 1)
        };
        return this.with(|__s| __s.value);
    }
    pub fn bump_moved(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return ({
            p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter::bump(LvalueRef::bind(
                (this).clone(),
            ))
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter {
    fn default() -> Self {
        { p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter { value: 1 } }
    }
}
pub fn make_1() -> p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter {
    return <p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter>::default();
}
pub fn test_2() {
    {
        temporary!(__tmp_0: Value<p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter :: bump ( LvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(<p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter >::default() )))) , )
            }) == 2)
        )
    };
    {
        temporary!(__tmp_1: Value<p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter::bump(
                    LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(({ make_1() }))))),
                )
            }) == 2)
        )
    };
    let counter: Value<p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter> = Rc::new(
        RefCell::new(<p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter>::default()),
    );
    assert!(
        (({
            p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter::bump(LvalueRef::bind(
                counter.as_pointer(),
            ))
        }) == 2)
    );
    assert!(
        (({
            p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter::bump_moved(
                LvalueRef::bind(counter.as_pointer()),
            )
        }) == 3)
    );
    assert!(({ (*counter.borrow()).value } == 3));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_2() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}

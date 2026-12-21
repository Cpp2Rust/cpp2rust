#![feature(arbitrary_self_types)]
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
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p4_implicit_object_parameter_type_Counter {
    #[offset(0)]
    pub value: i32,
}
impl p4_implicit_object_parameter_type_Counter {
    pub fn get(self: LvalueRef<Const<Self>>) -> i32 {
        let this = self.as_pointer();
        return this.with(|__s| __s.value);
    }
    pub fn bump(self: LvalueRef<Self>) {
        let this = self.as_pointer();
        {
            field!(this, value).with_mut(|__v| *__v = *__v + 1)
        };
    }
    pub fn get_lvalue(self: LvalueRef<Const<Self>>) -> i32 {
        let this = self.as_pointer();
        return (this.with(|__s| __s.value) + 10);
    }
    pub fn get_rvalue(self: RvalueRef<Const<Self>>) -> i32 {
        let this = self.as_pointer();
        return (this.with(|__s| __s.value) + 20);
    }
    pub fn bump_lvalue(self: LvalueRef<Self>) {
        let this = self.as_pointer();
        {
            field!(this, value).with_mut(|__v| *__v = *__v + 2)
        };
    }
    pub fn take(self: RvalueRef<Self>) -> i32 {
        let this = self.as_pointer();
        let mut taken: i32 = this.with(|__s| __s.value);
        field!(this, value).write(0);
        return taken;
    }
    pub fn sum(self: LvalueRef<Const<Self>>) -> i32 {
        let this = self.as_pointer();
        return ((({ this.clone().bind_lvalue_const().get() })
            + ({ this.clone().bind_lvalue_const().get_lvalue() }))
            + ({ (this).clone().bind_rvalue_const().get_rvalue() }));
    }
    pub fn bump_twice(self: LvalueRef<Self>) {
        let this = self.as_pointer();
        ({ this.clone().bind_lvalue().bump() });
        ({ this.clone().bind_lvalue().bump_lvalue() });
    }
    pub fn consume(self: RvalueRef<Self>) -> i32 {
        let this = self.as_pointer();
        ({ this.clone().bind_lvalue().bump_twice() });
        return (({ (this).clone().bind_rvalue().take() })
            + ({ (this).clone().bind_rvalue_const().get_rvalue() }));
    }
    pub fn constructor_1(self: Ptr<Self>) {
        self.write(<Self as Default>::default());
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
    assert!((({ counter.as_pointer().bind_lvalue_const().get() }) == 1));
    ({ counter.as_pointer().bind_lvalue().bump() });
    ({ counter.as_pointer().bind_lvalue().bump_lvalue() });
    assert!((({ counter.as_pointer().bind_lvalue_const().get_lvalue() }) == 14));
    assert!((({ counter.as_pointer().bind_rvalue_const().get_rvalue() }) == 24));
    assert!((({ counter.as_pointer().bind_lvalue_const().sum() }) == ((4 + 14) + 24)));
    ({ counter.as_pointer().bind_lvalue().bump_twice() });
    assert!((({ counter.as_pointer().bind_lvalue_const().get() }) == 7));
    assert!((({ counter.as_pointer().bind_rvalue().consume() }) == (10 + 20)));
    assert!((({ counter.as_pointer().bind_lvalue_const().get() }) == 0));
    let fixed: Value<p4_implicit_object_parameter_type_Counter> = Rc::new(RefCell::new(
        <p4_implicit_object_parameter_type_Counter>::default(),
    ));
    assert!(
        ((({ fixed.as_pointer().bind_lvalue_const().get() })
            + ({ fixed.as_pointer().bind_lvalue_const().get_lvalue() }))
            == (1 + 11))
    );
    assert!((({ fixed.as_pointer().bind_rvalue_const().get_rvalue() }) == 21));
    assert!((({ fixed.as_pointer().bind_lvalue_const().sum() }) == ((1 + 11) + 21)));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter {
    #[offset(0)]
    pub value: i32,
}
impl p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter {
    pub fn bump(self: LvalueRef<Self>) -> i32 {
        let this = self.as_pointer();
        {
            field!(this, value).with_mut(|__v| *__v = *__v + 1)
        };
        return this.with(|__s| __s.value);
    }
    pub fn bump_moved(self: LvalueRef<Self>) -> i32 {
        let this = self.as_pointer();
        return ({ (this).clone().bind_lvalue().bump() });
    }
    pub fn constructor_1(self: Ptr<Self>) {
        self.write(<Self as Default>::default());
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
                (temporary!(
                    __tmp_0 = Rc::new(RefCell::new(
                        <p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter>::default(
                        )
                    ))
                ))
                .bind_lvalue()
                .bump()
            }) == 2)
        )
    };
    {
        temporary!(__tmp_1: Value<p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                (temporary!(__tmp_1 = Rc::new(RefCell::new(({ make_1() })))))
                    .bind_lvalue()
                    .bump()
            }) == 2)
        )
    };
    let counter: Value<p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter> = Rc::new(
        RefCell::new(<p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter>::default()),
    );
    assert!((({ counter.as_pointer().bind_lvalue().bump() }) == 2));
    assert!((({ counter.as_pointer().bind_lvalue().bump_moved() }) == 3));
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

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
impl p1_template_constructor_from_own_type_Probe {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        u: LvalueRef<p1_template_constructor_from_own_type_Probe>,
    ) {
        let u = u.as_pointer();
        field!(this, value).write((u.with(|__s| __s.value) + 1));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2_1, LvalueRef<p1_template_constructor_from_own_type_Probe >)]
#[byte_size(4)]
pub struct p1_template_constructor_from_own_type_Probe {
    #[offset(0)]
    pub value: i32,
}
impl p1_template_constructor_from_own_type_Probe {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
    }
}
pub fn test_0() {
    object!(
        probe,
        p1_template_constructor_from_own_type_Probe::constructor_1(22)
    );
    object!(
        converted,
        p1_template_constructor_from_own_type_Probe::constructor_2_1(LvalueRef::bind(
            probe.as_pointer()
        ))
    );
    assert!(({ (*converted.borrow()).value } == 23));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct p1_implicit_conversion_by_constructor_Meters {
    #[offset(0)]
    pub value: i32,
}
impl p1_implicit_conversion_by_constructor_Meters {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
    }
}
pub fn test_1() {
    object!(
        m,
        p1_implicit_conversion_by_constructor_Meters::constructor_1(5)
    );
    assert!(({ (*m.borrow()).value } == 5));
    let source: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((3))),
        Rc::new(RefCell::new((4))),
    )));
    object!(
        copied,
        (
            (
                Value<p1_implicit_conversion_by_constructor_Meters>,
                Value<i64>
            )
        ),
        |copied| {
            {
                let (__return, (__arg0,)) = (
                    (copied.clone()).with(|__p| __p.0.as_pointer()),
                    ((*source.borrow()).0.as_pointer().bind_lvalue_const(),),
                );
                let __arg0 = __arg0.as_pointer();
                p1_implicit_conversion_by_constructor_Meters::constructor_1(
                    __return.clone(),
                    (__arg0.read()),
                );
            };
            {
                let (__return, (__arg0,)) = (
                    (copied.clone()).with(|__p| __p.1.as_pointer()),
                    ((*source.borrow()).1.as_pointer().bind_lvalue_const(),),
                );
                let __arg0 = __arg0.as_pointer();
                __return.write(((__arg0.read()) as i64));
            };
        }
    );
    assert!(
        ((({ (*copied.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .with(|__s| __s.value)
            == 3)
            && ((({ (*copied.borrow()).1.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .read())
                == 4_i64))
    );
    object!(
        moved,
        (
            (
                Value<p1_implicit_conversion_by_constructor_Meters>,
                Value<i64>
            )
        ),
        |moved| {
            temporary!(__tmp_1: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(
                __tmp_1 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new((6))),
                    Rc::new(RefCell::new((7)))
                )))
            ),)
            {
                (__tmp_0,) => {
                    {
                        let (__return, (__arg0,)) = (
                            (moved.clone()).with(|__p| __p.0.as_pointer()),
                            ((*__tmp_0.upgrade().deref()).0.as_pointer().bind_rvalue(),),
                        );
                        let __arg0 = __arg0.as_pointer();
                        p1_implicit_conversion_by_constructor_Meters::constructor_1(
                            __return.clone(),
                            (__arg0.read()),
                        );
                    };
                    {
                        let (__return, (__arg0,)) = (
                            (moved.clone()).with(|__p| __p.1.as_pointer()),
                            ((*__tmp_0.upgrade().deref()).1.as_pointer().bind_rvalue(),),
                        );
                        let __arg0 = __arg0.as_pointer();
                        __return.write(((__arg0.read()) as i64));
                    };
                }
            }
        }
    );
    assert!(
        ((({ (*moved.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .with(|__s| __s.value)
            == 6)
            && ((({ (*moved.borrow()).1.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .read())
                == 7_i64))
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct p2_explicit_constructor_Celsius {
    #[offset(0)]
    pub degrees: i32,
}
impl p2_explicit_constructor_Celsius {
    pub fn constructor_1(this: Ptr<Self>, mut d: i32) {
        field!(this, degrees).write(d);
    }
}
pub fn test_2() {
    object!(direct, p2_explicit_constructor_Celsius::constructor_1(3));
    assert!(({ (*direct.borrow()).degrees } == 3));
    object!(cast, p2_explicit_constructor_Celsius::constructor_1(4));
    assert!(({ (*cast.borrow()).degrees } == 4));
    object!(
        converted,
        ((Value<p2_explicit_constructor_Celsius>, Value<i32>)),
        |converted| {
            temporary!(__tmp_3: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(
                __tmp_3 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new((5))),
                    Rc::new(RefCell::new((6)))
                )))
            ),)
            {
                (__tmp_2,) => {
                    {
                        let (__return, (__arg0,)) = (
                            (converted.clone()).with(|__p| __p.0.as_pointer()),
                            ((*__tmp_2.upgrade().deref()).0.as_pointer().bind_rvalue(),),
                        );
                        let __arg0 = __arg0.as_pointer();
                        p2_explicit_constructor_Celsius::constructor_1(
                            __return.clone(),
                            (__arg0.read()),
                        );
                    };
                    {
                        let (__return, (__arg0,)) = (
                            (converted.clone()).with(|__p| __p.1.as_pointer()),
                            ((*__tmp_2.upgrade().deref()).1.as_pointer().bind_rvalue(),),
                        );
                        let __arg0 = __arg0.as_pointer();
                        __return.write((__arg0.read()));
                    };
                }
            }
        }
    );
    assert!(
        ((({ (*converted.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .with(|__s| __s.degrees)
            == 5)
            && ((({ (*converted.borrow()).1.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .read())
                == 6))
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p2_explicit_constructor_and_conversion_function_Source {
    #[offset(0)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, LvalueRef<Const<p2_explicit_constructor_and_conversion_function_Source >>)]
#[constructor(constructor_2, i32)]
#[byte_size(4)]
pub struct p2_explicit_constructor_and_conversion_function_Target {
    #[offset(0)]
    pub from: i32,
}
impl p2_explicit_constructor_and_conversion_function_Target {
    pub fn constructor_1(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<p2_explicit_constructor_and_conversion_function_Source>>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, from).write(1);
    }
    pub fn constructor_2(this: Ptr<Self>, mut f: i32) {
        field!(this, from).write(f);
    }
}
impl p2_explicit_constructor_and_conversion_function_Source {
    pub fn to_p2_explicit_constructor_and_conversion_function_Target(
        this: LvalueRef<Const<Self>>,
    ) -> p2_explicit_constructor_and_conversion_function_Target {
        let this = this.as_pointer();
        return {
            let __v: Value<p2_explicit_constructor_and_conversion_function_Target> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            p2_explicit_constructor_and_conversion_function_Target::constructor_2(
                __v.as_pointer(),
                2,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
pub fn test_3() {
    let source: Value<p2_explicit_constructor_and_conversion_function_Source> = Rc::new(
        RefCell::new(p2_explicit_constructor_and_conversion_function_Source { value: 0 }),
    );
    object!(
        direct,
        p2_explicit_constructor_and_conversion_function_Target::constructor_1(LvalueRef::bind(
            source.as_pointer()
        ))
    );
    assert!(({ (*direct.borrow()).from } == 1));
    let mut copied: p2_explicit_constructor_and_conversion_function_Target = ({
        p2_explicit_constructor_and_conversion_function_Source :: to_p2_explicit_constructor_and_conversion_function_Target ( LvalueRef::bind(source .as_pointer() ) , )
    });
    assert!((copied.from == 2));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_2() });
    ({ test_3() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}

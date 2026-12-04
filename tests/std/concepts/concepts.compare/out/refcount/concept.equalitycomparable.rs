extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static not_equal_calls_0: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct p1_3_not_equal_Meters {
    #[offset(0)]
    pub value: i32,
}
impl p1_3_not_equal_Meters {
    pub fn operator_eq(this: Ptr<Self>, other: Ptr<p1_3_not_equal_Meters>) -> bool {
        return ({ this.with(|__s| __s.value) } == { other.with(|__s| __s.value) });
    }
    pub fn operator_ne(this: Ptr<Self>, other: Ptr<p1_3_not_equal_Meters>) -> bool {
        (*not_equal_calls_0.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.value) } != { other.with(|__s| __s.value) });
    }
}
impl Cpp17EqualityComparable for p1_3_not_equal_Meters {
    comparison!(
        Cpp17EqualityComparable,
        equal,
        is_equal,
        EqualResult = bool,
        p1_3_not_equal_Meters,
        |__lhs, __rhs| {
            ({ p1_3_not_equal_Meters::operator_eq((__lhs).clone(), (__rhs).clone()) })
        }
    );
}
impl NotEqualComparable for p1_3_not_equal_Meters {
    comparison!(
        NotEqualComparable,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        p1_3_not_equal_Meters,
        |__lhs, __rhs| {
            ({ p1_3_not_equal_Meters::operator_ne((__lhs).clone(), (__rhs).clone()) })
        }
    );
}
pub fn test_1() {
    let three: Value<p1_3_not_equal_Meters> =
        Rc::new(RefCell::new(p1_3_not_equal_Meters { value: 3 }));
    let also_three: Value<p1_3_not_equal_Meters> =
        Rc::new(RefCell::new(p1_3_not_equal_Meters { value: 3 }));
    let four: Value<p1_3_not_equal_Meters> =
        Rc::new(RefCell::new(p1_3_not_equal_Meters { value: 4 }));
    assert!(({ p1_3_not_equal_Meters::operator_eq(three.as_pointer(), also_three.as_pointer(),) }));
    assert!(
        !({ p1_3_not_equal_Meters::operator_ne(three.as_pointer(), also_three.as_pointer(),) })
    );
    assert!(({ p1_3_not_equal_Meters::operator_ne(three.as_pointer(), four.as_pointer(),) }));
    assert!((not_equal_calls_0.with(|rc| *rc.borrow()) == 2));
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct p1_2_reversed_operands_Meters {
    #[offset(0)]
    pub value: i32,
}
impl p1_2_reversed_operands_Meters {
    pub fn operator_eq(this: Ptr<Self>, other: Ptr<i32>) -> bool {
        return ({ this.with(|__s| __s.value) } == { (other.read()) });
    }
}
impl Cpp17EqualityComparable<i32> for p1_2_reversed_operands_Meters {
    comparison!(
        Cpp17EqualityComparable<i32>,
        equal,
        is_equal,
        EqualResult = bool,
        i32,
        |__lhs, __rhs| {
            ({ p1_2_reversed_operands_Meters::operator_eq((__lhs).clone(), (__rhs).clone()) })
        }
    );
}
impl Cpp17EqualityComparable<p1_2_reversed_operands_Meters> for i32 {
    comparison!(
        Cpp17EqualityComparable<p1_2_reversed_operands_Meters>,
        equal,
        is_equal,
        EqualResult = bool,
        p1_2_reversed_operands_Meters,
        |__lhs, __rhs| {
            ({ p1_2_reversed_operands_Meters::operator_eq((__rhs).clone(), (__lhs).clone()) })
        }
    );
}
impl NotEqualComparable<i32> for p1_2_reversed_operands_Meters {
    comparison!(
        NotEqualComparable<i32>,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        i32,
        |__lhs, __rhs| {
            !({ p1_2_reversed_operands_Meters::operator_eq((__lhs).clone(), (__rhs).clone()) })
        }
    );
}
impl NotEqualComparable<p1_2_reversed_operands_Meters> for i32 {
    comparison!(
        NotEqualComparable<p1_2_reversed_operands_Meters>,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        p1_2_reversed_operands_Meters,
        |__lhs, __rhs| {
            !({ p1_2_reversed_operands_Meters::operator_eq((__rhs).clone(), (__lhs).clone()) })
        }
    );
}
pub fn test_2() {
    let three: Value<p1_2_reversed_operands_Meters> =
        Rc::new(RefCell::new(p1_2_reversed_operands_Meters { value: 3 }));
    assert!(
        ({
            let _other: Value<i32> = Rc::new(RefCell::new(3));
            p1_2_reversed_operands_Meters::operator_eq(three.as_pointer(), _other.as_pointer())
        })
    );
    assert!(
        ({
            let _other: Value<i32> = Rc::new(RefCell::new(3));
            p1_2_reversed_operands_Meters::operator_eq(three.as_pointer(), _other.as_pointer())
        })
    );
    assert!(
        !({
            let _other: Value<i32> = Rc::new(RefCell::new(4));
            p1_2_reversed_operands_Meters::operator_eq(three.as_pointer(), _other.as_pointer())
        })
    );
    assert!(
        !({
            let _other: Value<i32> = Rc::new(RefCell::new(4));
            p1_2_reversed_operands_Meters::operator_eq(three.as_pointer(), _other.as_pointer())
        })
    );
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct p1_different_types_Meters {
    #[offset(0)]
    pub value: i32,
}
impl p1_different_types_Meters {
    pub fn operator_eq(this: Ptr<Self>, other: Ptr<i32>) -> bool {
        return ({ this.with(|__s| __s.value) } == { (other.read()) });
    }
}
impl Cpp17EqualityComparable<i32> for p1_different_types_Meters {
    comparison!(
        Cpp17EqualityComparable<i32>,
        equal,
        is_equal,
        EqualResult = bool,
        i32,
        |__lhs, __rhs| {
            ({ p1_different_types_Meters::operator_eq((__lhs).clone(), (__rhs).clone()) })
        }
    );
}
impl Cpp17EqualityComparable<p1_different_types_Meters> for i32 {
    comparison!(
        Cpp17EqualityComparable<p1_different_types_Meters>,
        equal,
        is_equal,
        EqualResult = bool,
        p1_different_types_Meters,
        |__lhs, __rhs| {
            ({ p1_different_types_Meters::operator_eq((__rhs).clone(), (__lhs).clone()) })
        }
    );
}
impl NotEqualComparable<i32> for p1_different_types_Meters {
    comparison!(
        NotEqualComparable<i32>,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        i32,
        |__lhs, __rhs| {
            !({ p1_different_types_Meters::operator_eq((__lhs).clone(), (__rhs).clone()) })
        }
    );
}
impl NotEqualComparable<p1_different_types_Meters> for i32 {
    comparison!(
        NotEqualComparable<p1_different_types_Meters>,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        p1_different_types_Meters,
        |__lhs, __rhs| {
            !({ p1_different_types_Meters::operator_eq((__rhs).clone(), (__lhs).clone()) })
        }
    );
}
pub fn test_3() {
    let lengths: Value<Vec<p1_different_types_Meters>> = Rc::new(RefCell::new(Vec::from([
        p1_different_types_Meters { value: 1 },
        p1_different_types_Meters { value: 2 },
        p1_different_types_Meters { value: 3 },
    ])));
    let found: Value<RandomAccessIterator<p1_different_types_Meters>> = Rc::new(RefCell::new(
        ({
            let __tmp_0: Value<i32> = Rc::new(RefCell::new(2));
            {
                let __it: Value<RandomAccessIterator<p1_different_types_Meters>> =
                    Rc::new(RefCell::new(lengths.decay().begin()));
                let __last: Value<RandomAccessIterator<p1_different_types_Meters>> =
                    Rc::new(RefCell::new(lengths.decay().end()));
                while <RandomAccessIterator<p1_different_types_Meters >  as NotEqualComparable>::is_not_equal( LvalueRef::<Const<RandomAccessIterator<p1_different_types_Meters > >>::bind(__it.as_pointer()), LvalueRef::<Const<RandomAccessIterator<p1_different_types_Meters > >>::bind(__last.as_pointer()), ) && !<p1_different_types_Meters  as Cpp17EqualityComparable<i32 >>::is_equal( LvalueRef::<Const<p1_different_types_Meters >>::bind(__it.borrow().iter_deref()), LvalueRef::<Const<i32 >>::bind(__tmp_0.as_pointer().clone()), ) { __it.borrow_mut().iter_inc(); }
                __it.borrow().clone()
            }
        }),
    ));
    assert!(NotEqualComparable::is_not_equal(
        LvalueRef::<Const<RandomAccessIterator<p1_different_types_Meters>>>::bind(
            found.as_pointer()
        ),
        LvalueRef::<Const<RandomAccessIterator<p1_different_types_Meters>>>::bind(
            Rc::new(RefCell::new(lengths.decay().end())).as_pointer()
        ),
    ));
    assert!((({ (*found.borrow()).iter_deref() }).with(|__s| __s.value) == 2));
    assert!(match (Rc::new(RefCell::new(({ let __tmp_2 : Value<i32 > = Rc::new(RefCell::new(7 )); {let __it: Value<RandomAccessIterator<p1_different_types_Meters > > = Rc::new(RefCell::new(lengths .decay() .begin() )); let __last: Value<RandomAccessIterator<p1_different_types_Meters > > = Rc::new(RefCell::new(lengths .decay() .end() )); while <RandomAccessIterator<p1_different_types_Meters >  as NotEqualComparable>::is_not_equal( LvalueRef::<Const<RandomAccessIterator<p1_different_types_Meters > >>::bind(__it.as_pointer()), LvalueRef::<Const<RandomAccessIterator<p1_different_types_Meters > >>::bind(__last.as_pointer()), ) && !<p1_different_types_Meters  as Cpp17EqualityComparable<i32 >>::is_equal( LvalueRef::<Const<p1_different_types_Meters >>::bind(__it.borrow().iter_deref()), LvalueRef::<Const<i32 >>::bind(__tmp_2.as_pointer().clone()), ) { __it.borrow_mut().iter_inc(); } __it.borrow().clone()}  }) )).as_pointer(), Rc::new(RefCell::new(lengths .decay() .end() )).as_pointer(),) { (__tmp_1, __tmp_3,) => { Cpp17EqualityComparable::is_equal( LvalueRef::<Const<RandomAccessIterator<p1_different_types_Meters > >>::bind((__tmp_1 ).clone()), LvalueRef::<Const<RandomAccessIterator<p1_different_types_Meters > >>::bind((__tmp_3 ).clone()), ) } } );
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct p1_not_equal_only_Code {
    #[offset(0)]
    pub value: i32,
}
impl p1_not_equal_only_Code {
    pub fn operator_ne(this: Ptr<Self>, other: Ptr<p1_not_equal_only_Code>) -> bool {
        return ({ this.with(|__s| __s.value) } != { other.with(|__s| __s.value) });
    }
}
impl NotEqualComparable for p1_not_equal_only_Code {
    comparison!(
        NotEqualComparable,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        p1_not_equal_only_Code,
        |__lhs, __rhs| {
            ({ p1_not_equal_only_Code::operator_ne((__lhs).clone(), (__rhs).clone()) })
        }
    );
}
const _: () = assert!(!(false), "!std::equality_comparable<Code>");
pub fn test_4() {
    let a: Value<p1_not_equal_only_Code> =
        Rc::new(RefCell::new(p1_not_equal_only_Code { value: 1 }));
    let b: Value<p1_not_equal_only_Code> =
        Rc::new(RefCell::new(p1_not_equal_only_Code { value: 2 }));
    assert!(({ p1_not_equal_only_Code::operator_ne(a.as_pointer(), b.as_pointer(),) }));
    assert!(!({ p1_not_equal_only_Code::operator_ne(a.as_pointer(), a.as_pointer(),) }));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_1() });
    ({ test_2() });
    ({ test_3() });
    ({ test_4() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = not_equal_calls_0.with(|_| ());
}

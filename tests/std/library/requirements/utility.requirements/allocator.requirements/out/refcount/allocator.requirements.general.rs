extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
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
#[byte_size(1)]
pub struct p16_rebind_member_Alloc_std_pair_const_int__int___rebind_std_pair_const_int__int__ {}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyCopyable,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct p16_rebind_member_Alloc_std_pair_const_int__int__ {
    #[offset(0)]
    pub id: i32,
}
impl p16_rebind_member_Alloc_std_pair_const_int__int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, id).write(0);
    }
}
impl Cpp17EqualityComparable for p16_rebind_member_Alloc_std_pair_const_int__int__ {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<p16_rebind_member_Alloc_std_pair_const_int__int__>>,
        __rhs: LvalueRef<Const<p16_rebind_member_Alloc_std_pair_const_int__int__>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_eq_0((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_equal(
        __lhs: LvalueRef<Const<p16_rebind_member_Alloc_std_pair_const_int__int__>>,
        __rhs: LvalueRef<Const<p16_rebind_member_Alloc_std_pair_const_int__int__>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_eq_0((__lhs).clone(), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith for p16_rebind_member_Alloc_std_pair_const_int__int__ {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<p16_rebind_member_Alloc_std_pair_const_int__int__>>,
        __rhs: LvalueRef<Const<p16_rebind_member_Alloc_std_pair_const_int__int__>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(!({ operator_eq_0((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<p16_rebind_member_Alloc_std_pair_const_int__int__>>,
        __rhs: LvalueRef<Const<p16_rebind_member_Alloc_std_pair_const_int__int__>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({ operator_eq_0((__lhs).clone(), (__rhs).clone()) });
    }
}
impl Default for p16_rebind_member_Alloc_std_pair_const_int__int__ {
    fn default() -> Self {
        { p16_rebind_member_Alloc_std_pair_const_int__int__ { id: 0 } }
    }
}
pub fn operator_eq_0(
    a: Ptr<p16_rebind_member_Alloc_std_pair_const_int__int__>,
    b: Ptr<p16_rebind_member_Alloc_std_pair_const_int__int__>,
) -> bool {
    return ({ a.with(|__s| __s.id) } == { b.with(|__s| __s.id) });
}
pub fn test_1() {
    let m: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let n: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    match (Rc::new(RefCell::new(1)).as_pointer(),) {
        (__tmp_0,) => {
            ({ (*m.borrow_mut()).subscript_move(__tmp_0, |__k| cpp_move!(__k), || 0_i32) })
        }
    }
    .write(2);
    {
        (*n.borrow_mut()) = ({ std::mem::take(&mut (*m.borrow_mut())) });
    };
    assert!(
        ((match (Rc::new(RefCell::new(1)).as_pointer(),) {
            (__tmp_1,) => {
                ({ (*n.borrow_mut()).subscript_move(__tmp_1, |__k| cpp_move!(__k), || 0_i32) })
            }
        }
        .read())
            == 2)
    );
    assert!(({ ((*n.borrow()).len() == 1_usize) }));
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
#[byte_size(1)]
pub struct p18_rebind_to_container_node_Alloc_std_pair_const_int__int__ {}
pub fn test_2() {
    let m: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    match (Rc::new(RefCell::new(1)).as_pointer(),) {
        (__tmp_2,) => {
            ({ (*m.borrow_mut()).subscript_move(__tmp_2, |__k| cpp_move!(__k), || 0_i32) })
        }
    }
    .write(2);
    assert!(
        ((match (Rc::new(RefCell::new(1)).as_pointer(),) {
            (__tmp_3,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_3, |__k| cpp_move!(__k), || 0_i32) })
            }
        }
        .read())
            == 2)
    );
    assert!(({ ((*m.borrow()).len() == 1_usize) }));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_1() });
    ({ test_2() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}

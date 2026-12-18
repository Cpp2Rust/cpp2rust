#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut destroyed_0: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
pub static mut destructions_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut constructions_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn reset_3() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destructions_1)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_2)) = 0;
}
pub unsafe fn count_4() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut destructions_1));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, DefaultConstructible, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
pub struct Tracked {
    pub id: i32,
}
impl Tracked {
    pub unsafe fn constructor_1(this: *mut Self, mut id: i32) {
        (&raw mut (*this).id).write(id);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_2)).prefix_inc();
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Tracked);
        return (*this).id;
    }
    pub unsafe fn bump(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut Tracked);
        return (*(*this).id.prefix_inc());
    }
}
impl Destructible for Tracked {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Tracked);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut destructions_1)).postfix_inc())
                as usize] = (*this).id;
    }
}
operators!(
    Tracked,
    is_less = |__lhs, __rhs| {
        ({
            let _left: *const Tracked = __lhs;
            operator_lt_5(LvalueRef::bind(_left), LvalueRef::bind(__rhs))
        })
    },
    addition = |__return, __lhs, __rhs| -> i32 {
        __return.write(
            ({
                let _left: *const Tracked = __lhs;
                operator_add_6(LvalueRef::bind(_left), LvalueRef::bind(__rhs))
            }),
        );
    },
);
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, CopyConstructible, Movable,
)]
#[memberwise(copy_assign)]
pub struct Source {
    pub id: i32,
}
impl Source {
    pub unsafe fn to_Tracked(this: LvalueRef<Const<Self>>, __return: *mut Tracked) {
        let this = (this.as_ptr() as *const Source);
        Tracked::constructor_1(__return, (*this).id);
        return;
    }
}
impl Destructible for Source {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Source);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut destructions_1)).postfix_inc())
                as usize] = -(*this).id;
    }
}
operators!(
    Source,
    is_less = |__lhs, __rhs| {
        {
            temporary!(__tmp_0: Tracked = ZeroInitialization::zero_init());
            temporary!(__tmp_1: Tracked = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_0,
                    Source::to_Tracked(LvalueRef::bind(&raw const (*__lhs)), &raw mut __tmp_0,)
                );
                temporary!(
                    __tmp_1,
                    Source::to_Tracked(LvalueRef::bind(&raw const (*__rhs)), &raw mut __tmp_1,)
                );
                operator_lt_5(LvalueRef::bind(&mut __tmp_0), LvalueRef::bind(&mut __tmp_1))
            })
        }
    },
    addition = |__return, __lhs, __rhs| -> i32 {
        __return.write({
            temporary!(__tmp_2: Tracked = ZeroInitialization::zero_init());
            temporary!(__tmp_3: Tracked = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_2,
                    Source::to_Tracked(LvalueRef::bind(&raw const (*__lhs)), &raw mut __tmp_2,)
                );
                temporary!(
                    __tmp_3,
                    Source::to_Tracked(LvalueRef::bind(&raw const (*__rhs)), &raw mut __tmp_3,)
                );
                operator_add_6(LvalueRef::bind(&mut __tmp_2), LvalueRef::bind(&mut __tmp_3))
            })
        });
    },
);
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, CopyConstructible, Movable,
)]
#[memberwise(copy_assign)]
pub struct Plain {
    pub id: i32,
}
impl Destructible for Plain {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Plain);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut destructions_1)).postfix_inc())
                as usize] = (*this).id;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone,
    VaArg,
    CppRecord,
    TriviallyDefaultConstructible,
    Destructible,
    Memberwise,
    CopyConstructible,
    MoveConstructible,
    Swappable,
)]
#[memberwise(move_assign, copy_assign)]
pub struct Nested {
    pub inner: Plain,
    pub other: i32,
}
pub unsafe fn operator_lt_5(
    left: LvalueRef<Const<Tracked>>,
    right: LvalueRef<Const<Tracked>>,
) -> bool {
    let left = (left.as_ptr() as *const Tracked);
    let right = (right.as_ptr() as *const Tracked);
    return (((*left).id) < ((*right).id));
}
pub unsafe fn operator_add_6(
    left: LvalueRef<Const<Tracked>>,
    right: LvalueRef<Const<Tracked>>,
) -> i32 {
    let left = (left.as_ptr() as *const Tracked);
    let right = (right.as_ptr() as *const Tracked);
    return (((*left).id) + ((*right).id));
}
pub unsafe fn make_7(__return: *mut Tracked, mut id: i32) {
    Tracked::constructor_1(__return, id);
    return;
}
pub unsafe fn make_plain_8(__return: *mut Plain, mut id: i32) {
    __return.write(Plain { id: id });
    return;
}
pub unsafe fn make_nested_9(__return: *mut Nested, mut id: i32) {
    __return.write(Nested {
        inner: Plain { id: id },
        other: 0,
    });
    return;
}
pub unsafe fn plain_id_of_10(plain: LvalueRef<Const<Plain>>) -> i32 {
    let plain = (plain.as_ptr() as *const Plain);
    return (*plain).id;
}
pub unsafe fn id_of_11(tracked: LvalueRef<Const<Tracked>>) -> i32 {
    let tracked = (tracked.as_ptr() as *const Tracked);
    return (*tracked).id;
}
pub unsafe fn identity_12(tracked: LvalueRef<Const<Tracked>>) -> LvalueRef<Const<Tracked>> {
    let tracked = (tracked.as_ptr() as *const Tracked);
    return LvalueRef::bind(tracked);
}
pub unsafe fn same_13(value: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
    let value = (value.as_ptr() as *const i32);
    return LvalueRef::bind(value);
}
pub unsafe fn test_14() {
    reset_3();
    let mut seen: i32 = {
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        (*(({
            temporary!(__tmp_4 = 5);
            same_13(LvalueRef::bind(&mut __tmp_4))
        })
        .as_ptr() as *const i32))
    };
    assert!(((seen) == (5)));
    {
        temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
        seen = (*(({
            temporary!(__tmp_5 = (2.5_f64 as i32));
            same_13(LvalueRef::bind(&mut __tmp_5))
        })
        .as_ptr() as *const i32))
    };
    assert!(((seen) == (2)));
    let mut alive: bool = {
        temporary!(__tmp_6: Tracked = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_6, Tracked::constructor_1(&raw mut __tmp_6, 1));
            id_of_11(LvalueRef::bind(&mut __tmp_6))
        }) == (1))
            && ((count_4()) == (0))
    };
    assert!((alive));
    assert!(
        (((count_4()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1)))
    );
    {
        object!(local, Tracked::constructor_1(7));
        {
            temporary!(__tmp_7: Tracked = ZeroInitialization::zero_init());
            alive = (({
                temporary!(__tmp_7 = local.clone());
                id_of_11(LvalueRef::bind(&mut __tmp_7))
            }) == (7))
                && ((count_4()) == (1))
        };
        assert!(
            (((alive) && ((count_4()) == (2)))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                    == (7)))
        );
    }
}
pub unsafe fn test_15() {
    reset_3();
    let mut id: i32 = {
        temporary!(__tmp_8: Tracked = ZeroInitialization::zero_init());
        (*temporary!(__tmp_8, Tracked::constructor_1(&raw mut __tmp_8, 1))).id
    };
    assert!((((id) == (1)) && ((count_4()) == (1))));
    let mut alive: bool = {
        temporary!(__tmp_9: Tracked = ZeroInitialization::zero_init());
        ((Tracked::get(LvalueRef::bind(
            &(*(temporary!(__tmp_9, make_7(&raw mut __tmp_9, 2,)))),
        ))) == (2))
            && ((count_4()) == (1))
    };
    assert!((alive));
    assert!(
        (((count_4()) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (2)))
    );
    let mut bumped: i32 = {
        temporary!(__tmp_10: Tracked = ZeroInitialization::zero_init());
        Tracked::bump(LvalueRef::bind(
            &mut (*(temporary!(__tmp_10, make_7(&raw mut __tmp_10, 3,)))),
        ))
    };
    assert!(
        ((((bumped) == (4)) && ((count_4()) == (3)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(2) as usize])
                == (4)))
    );
    let mut plain: i32 = {
        temporary!(__tmp_11: Plain = ZeroInitialization::zero_init());
        (*temporary!(__tmp_11 = Plain { id: 5 })).id
    };
    assert!(
        ((((plain) == (5)) && ((count_4()) == (4)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(3) as usize])
                == (5)))
    );
    let mut inner: i32 = {
        temporary!(__tmp_12: Nested = ZeroInitialization::zero_init());
        (*temporary!(__tmp_12, make_nested_9(&raw mut __tmp_12, 6,)))
            .inner
            .id
    };
    assert!(
        ((((inner) == (6)) && ((count_4()) == (5)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(4) as usize])
                == (6)))
    );
}
pub unsafe fn test_16() {
    reset_3();
    let mut id: i32 = {
        temporary!(__tmp_13: [ Tracked ; 2] = ZeroInitialization::zero_init());
        (*temporary!(__tmp_13, {
            Tracked::constructor_1(&raw mut (*&raw mut __tmp_13)[0], 1);
            Tracked::constructor_1(&raw mut (*&raw mut __tmp_13)[1], 2);
        }))[(1) as usize]
            .id
    };
    assert!((((id) == (2)) && ((count_4()) == (2))));
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize]) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (1)))
    );
    let mut alive: bool = {
        temporary!(__tmp_14: [ Tracked ; 2] = ZeroInitialization::zero_init());
        (((*((*(temporary!(__tmp_14, {
            Tracked::constructor_1(&raw mut (*&raw mut __tmp_14)[0], 3);
            Tracked::constructor_1(&raw mut (*&raw mut __tmp_14)[1], 4);
        })))
        .as_mut_ptr()
        .offset((1) as isize)))
        .id) == (4))
            && ((count_4()) == (2))
    };
    assert!(((alive) && ((count_4()) == (4))));
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(2) as usize]) == (4))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(3) as usize])
                == (3)))
    );
}
pub unsafe fn sum_of_17(list: ParameterObject<CxxInitializerList<Tracked>>) -> i32 {
    let list = (list.as_ptr() as *mut CxxInitializerList<Tracked>);
    let mut sum: i32 = 0;
    {
        let mut __begin1: *const Tracked = CxxInitializerList::begin((list).bind_lvalue_const());
        let mut __end1: *const Tracked = CxxInitializerList::end((list).bind_lvalue_const());
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let tracked: *const Tracked = &(*__begin1);
            sum += (*tracked).id;
        }
    }
    return sum;
}
pub unsafe fn test_18() {
    reset_3();
    let mut alive: bool = {
        temporary!(__tmp_16: [ Tracked ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_15: CxxInitializerList<Tracked> = ZeroInitialization::zero_init());
        (({
            temporary!(
                __tmp_15 = CxxInitializerList::new(
                    (temporary!(__tmp_16, {
                        Tracked::constructor_1(&raw mut (*&raw mut __tmp_16)[0], 1);
                        Tracked::constructor_1(&raw mut (*&raw mut __tmp_16)[1], 2);
                    }) as *const Tracked),
                    2
                )
            );
            sum_of_17(ParameterObject::bind(&mut __tmp_15))
        }) == (3))
            && ((count_4()) == (0))
    };
    assert!((alive));
    assert!(
        ((((count_4()) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (2)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (1)))
    );
}
pub unsafe fn test_19() {
    reset_3();
    assert!(((::std::mem::size_of::<Tracked>()) == (::std::mem::size_of::<Tracked>())));
    object!(declared, (Tracked), |declared| make_7(declared, 4,));
    assert!(
        ((((declared.id) == (4))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_2)) == (1)))
            && ((count_4()) == (0)))
    );
}
pub unsafe fn test_20() {
    reset_3();
    {
        temporary!(__tmp_17: Tracked = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_17, Tracked::constructor_1(&raw mut __tmp_17, 1));
        }
    };
    assert!(((count_4()) == (1)));
    {
        temporary!(__tmp_18: Tracked = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_18, make_7(&raw mut __tmp_18, 2,));
        }
    };
    assert!(((count_4()) == (2)));
    {
        temporary!(__tmp_19: Tracked = ZeroInitialization::zero_init());
        &({
            temporary!(__tmp_19, make_7(&raw mut __tmp_19, 3,));
        })
    };
    assert!(
        (((count_4()) == (3))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(2) as usize])
                == (3)))
    );
    {
        temporary!(__tmp_20: Plain = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_20 = Plain { id: 4 });
        }
    };
    assert!(
        (((count_4()) == (4))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(3) as usize])
                == (4)))
    );
    {
        temporary!(__tmp_21: Plain = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_21, make_plain_8(&raw mut __tmp_21, 5,));
        }
    };
    assert!(
        (((count_4()) == (5))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(4) as usize])
                == (5)))
    );
}
pub unsafe fn by_value_21(tracked: ParameterObject<Tracked>) -> i32 {
    let tracked = (tracked.as_ptr() as *mut Tracked);
    return (*tracked).id;
}
pub unsafe fn test_22() {
    reset_3();
    {
        object!(first, Tracked::constructor_1(1));
        object!(second, (Tracked), |second| make_7(second, 2,));
        object!(converted, Tracked::constructor_1(4));
        assert!(((((count_4()) == (0)) && ((first.id) == (1))) && ((second.id) == (2))));
        assert!(((converted.id) == (4)));
    }
    assert!(((count_4()) == (3)));
    reset_3();
    let mut id: i32 = {
        temporary!(__tmp_22: Tracked = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_22, Tracked::constructor_1(&raw mut __tmp_22, 3));
            by_value_21(ParameterObject::bind(&mut __tmp_22))
        })
    };
    assert!((((id) == (3)) && ((count_4()) == (1))));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone, VaArg, CppRecord, DefaultInitializable, Memberwise, CopyConstructible, Swappable,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, *const libc::c_char )]
pub struct p4_pointer_into_argument_temporary_Text {
    pub chars: CxxVector<libc::c_char>,
}
impl p4_pointer_into_argument_temporary_Text {
    pub unsafe fn constructor_1(this: *mut Self, mut chars: *const libc::c_char) {
        {
            temporary!(__tmp_23: *const libc::c_char = ZeroInitialization::zero_init());
            temporary!(__tmp_24: *const libc::c_char = ZeroInitialization::zero_init());
            {
                Constructor::constructor((&raw mut (*this).chars), ());
                let mut __pos = CxxVector::<libc::c_char, CxxAllocator<libc::c_char>>::end(
                    (&raw mut (*this).chars).bind_lvalue(),
                );
                CxxVector::<libc::c_char, CxxAllocator<libc::c_char>>::insert_iterators(
                    (&raw mut (*this).chars).bind_lvalue(),
                    ParameterObject::bind(&raw mut __pos),
                    (temporary!(__tmp_23 = chars)).bind_parameter_object(),
                    (temporary!(__tmp_24 = chars.offset((6) as isize))).bind_parameter_object(),
                    |__dst, __src| {
                        let (__return, (__arg0,)) = (__dst, (__src,));
                        let __arg0 = (__arg0.as_ptr() as *const libc::c_char);
                        __return.write((*__arg0));
                    },
                );
            }
        };
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const p4_pointer_into_argument_temporary_Text);
        return CxxVector::data_const((&(*this).chars).bind_lvalue_const());
    }
}
pub unsafe fn data_of_23(
    text: LvalueRef<Const<p4_pointer_into_argument_temporary_Text>>,
) -> *const libc::c_char {
    let text = (text.as_ptr() as *const p4_pointer_into_argument_temporary_Text);
    return p4_pointer_into_argument_temporary_Text::data(LvalueRef::bind(&raw const (*text)));
}
pub unsafe fn make_24(__return: *mut p4_pointer_into_argument_temporary_Text) {
    p4_pointer_into_argument_temporary_Text::constructor_1(__return, c"hello".as_ptr());
    return;
}
pub unsafe fn test_25() {
    let mut first: libc::c_char = {
        temporary!(__tmp_25: p4_pointer_into_argument_temporary_Text = ZeroInitialization::zero_init());
        (*({
            temporary!(__tmp_25, make_24(&raw mut __tmp_25,));
            data_of_23(LvalueRef::bind(&mut __tmp_25))
        }))
    };
    assert!(((first as i32) == (('h' as libc::c_char) as i32)));
}
pub unsafe fn test_26() {
    reset_3();
    let mut alive: bool = {
        temporary!(__tmp_26: Tracked = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_26, Tracked::constructor_1(&raw mut __tmp_26, 1));
            id_of_11(LvalueRef::bind(&mut __tmp_26))
        }) == (1))
            && ((count_4()) == (0))
    };
    assert!((alive));
    assert!(
        (((count_4()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1)))
    );
    let mut sum: i32 = {
        temporary!(__tmp_27: Plain = ZeroInitialization::zero_init());
        temporary!(__tmp_28: Plain = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_27 = Plain { id: 2 });
            plain_id_of_10(LvalueRef::bind(&mut __tmp_27))
        }) + ({
            temporary!(__tmp_28, make_plain_8(&raw mut __tmp_28, 3,));
            plain_id_of_10(LvalueRef::bind(&mut __tmp_28))
        }))
    };
    assert!((((sum) == (5)) && ((count_4()) == (3))));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, DefaultConstructible, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, libc::c_char)]
pub struct p4_pointer_into_conditional_temporary_Text {
    pub chars: [libc::c_char; 2],
}
impl p4_pointer_into_conditional_temporary_Text {
    pub unsafe fn constructor_1(this: *mut Self, mut first: libc::c_char) {
        (&raw mut (*this).chars).write([first, (0 as libc::c_char)]);
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const p4_pointer_into_conditional_temporary_Text);
        return (*this).chars.as_ptr();
    }
}
impl Destructible for p4_pointer_into_conditional_temporary_Text {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p4_pointer_into_conditional_temporary_Text);
        (*this).chars[(0) as usize] = (0 as libc::c_char);
    }
}
pub unsafe fn data_of_27(
    text: LvalueRef<Const<p4_pointer_into_conditional_temporary_Text>>,
) -> *const libc::c_char {
    let text = (text.as_ptr() as *const p4_pointer_into_conditional_temporary_Text);
    return p4_pointer_into_conditional_temporary_Text::data(LvalueRef::bind(&raw const (*text)));
}
pub unsafe fn make_28(
    __return: *mut p4_pointer_into_conditional_temporary_Text,
    mut first: libc::c_char,
) {
    p4_pointer_into_conditional_temporary_Text::constructor_1(__return, first);
    return;
}
pub unsafe fn test_29(mut flag: bool) {
    let mut other: *const libc::c_char = c"x".as_ptr();
    let mut first: libc::c_char = {
        temporary!(__tmp_29: p4_pointer_into_conditional_temporary_Text = ZeroInitialization::zero_init());
        (*(if flag {
            ({
                temporary!(__tmp_29, make_28(&raw mut __tmp_29, ('h' as libc::c_char),));
                data_of_27(LvalueRef::bind(&mut __tmp_29))
            })
        } else {
            other
        }))
    };
    assert!(((first as i32) == (('h' as libc::c_char) as i32)));
}
pub unsafe fn test_30(mut flag: bool) {
    reset_3();
    let mut alive: bool = {
        temporary!(__tmp_30: Tracked = ZeroInitialization::zero_init());
        ((if flag {
            ({
                temporary!(__tmp_30, Tracked::constructor_1(&raw mut __tmp_30, 1));
                id_of_11(LvalueRef::bind(&mut __tmp_30))
            })
        } else {
            0
        }) == (1))
            && ((count_4()) == (0))
    };
    assert!((alive));
    assert!(
        (((count_4()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1)))
    );
}
pub unsafe fn test_31(mut flag: bool) {
    reset_3();
    let mut taken: bool = {
        temporary!(__tmp_31: Tracked = ZeroInitialization::zero_init());
        (flag)
            && (({
                temporary!(__tmp_31, Tracked::constructor_1(&raw mut __tmp_31, 1));
                id_of_11(LvalueRef::bind(&mut __tmp_31))
            }) == (1))
    };
    assert!(((!(taken)) && ((count_4()) == (0))));
    let mut seen: i32 = {
        temporary!(__tmp_32: Tracked = ZeroInitialization::zero_init());
        temporary!(__tmp_33: Tracked = ZeroInitialization::zero_init());
        if flag {
            ({
                temporary!(__tmp_32, Tracked::constructor_1(&raw mut __tmp_32, 2));
                id_of_11(LvalueRef::bind(&mut __tmp_32))
            })
        } else {
            ({
                temporary!(__tmp_33, Tracked::constructor_1(&raw mut __tmp_33, 3));
                id_of_11(LvalueRef::bind(&mut __tmp_33))
            })
        }
    };
    assert!(
        ((((seen) == (3)) && ((count_4()) == (1)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (3)))
    );
    let mut skipped: bool = {
        temporary!(__tmp_34: Tracked = ZeroInitialization::zero_init());
        (!(flag))
            || (({
                temporary!(__tmp_34, Tracked::constructor_1(&raw mut __tmp_34, 4));
                id_of_11(LvalueRef::bind(&mut __tmp_34))
            }) == (4))
    };
    assert!(
        (((skipped) && ((count_4()) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_2)) == (1)))
    );
}
pub unsafe fn test_32() {
    reset_3();
    let mut seen: i32 = {
        temporary!(__tmp_35: Tracked = ZeroInitialization::zero_init());
        {
            &({
                temporary!(__tmp_35, Tracked::constructor_1(&raw mut __tmp_35, 1));
                id_of_11(LvalueRef::bind(&mut __tmp_35))
            });
            count_4()
        }
    };
    assert!((((seen) == (0)) && ((count_4()) == (1))));
}
pub unsafe fn test_33() {
    reset_3();
    let mut iterations: i32 = 0;
    'loop_: while {
        temporary!(__tmp_36: Tracked = ZeroInitialization::zero_init());
        (({
            temporary!(
                __tmp_36,
                Tracked::constructor_1(&raw mut __tmp_36, iterations)
            );
            id_of_11(LvalueRef::bind(&mut __tmp_36))
        }) < (3))
    } {
        assert!(((count_4()) == ((iterations) + (1))));
        iterations.prefix_inc();
    }
    assert!((((iterations) == (3)) && ((count_4()) == (4))));
}
pub unsafe fn test_34() {
    reset_3();
    let mut id: i32 = {
        temporary!(__tmp_37: Tracked = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_37, Tracked::constructor_1(&raw mut __tmp_37, 1));
            id_of_11(LvalueRef::bind(&mut __tmp_37))
        })
    };
    let mut seen: i32 = count_4();
    assert!((((id) == (1)) && ((seen) == (1))));
}
pub unsafe fn test_35() {
    reset_3();
    if {
        temporary!(__tmp_38: Tracked = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_38, Tracked::constructor_1(&raw mut __tmp_38, 1));
            id_of_11(LvalueRef::bind(&mut __tmp_38))
        }) == (1))
    } {
        assert!(((count_4()) == (1)));
    } else {
        assert!((false));
    }
}
pub unsafe fn test_36() {
    reset_3();
    {
        let mut i: i32 = {
            temporary!(__tmp_39: Tracked = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_39, Tracked::constructor_1(&raw mut __tmp_39, 0));
                id_of_11(LvalueRef::bind(&mut __tmp_39))
            })
        };
        'loop_: while {
            temporary!(__tmp_40: Tracked = ZeroInitialization::zero_init());
            ((i) < ({
                temporary!(__tmp_40, Tracked::constructor_1(&raw mut __tmp_40, 2));
                id_of_11(LvalueRef::bind(&mut __tmp_40))
            }))
        } {
            'for_body: {
                assert!(((count_4()) == (((2) * (i)) + (2))));
            }
            {
                temporary!(__tmp_41: Tracked = ZeroInitialization::zero_init());
                i += ({
                    temporary!(__tmp_41, Tracked::constructor_1(&raw mut __tmp_41, 1));
                    id_of_11(LvalueRef::bind(&mut __tmp_41))
                })
            };
        }
    }
    assert!(((count_4()) == (6)));
}
pub unsafe fn alive_in_return_37() -> bool {
    return {
        temporary!(__tmp_42: Tracked = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_42, Tracked::constructor_1(&raw mut __tmp_42, 1));
            id_of_11(LvalueRef::bind(&mut __tmp_42))
        }) == (1))
            && ((count_4()) == (0))
    };
}
pub unsafe fn test_38() {
    reset_3();
    assert!((alive_in_return_37()));
    assert!(((count_4()) == (1)));
}
pub unsafe fn seen_by_39(tracked: LvalueRef<Const<Tracked>>) -> i32 {
    let tracked = (tracked.as_ptr() as *const Tracked);
    return count_4();
}
pub unsafe fn test_40() {
    reset_3();
    let mut alive: bool = {
        temporary!(__tmp_43: Tracked = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_43, Tracked::constructor_1(&raw mut __tmp_43, 1));
            seen_by_39(LvalueRef::bind(&mut __tmp_43))
        }) == (0))
            && ((count_4()) == (0))
    };
    assert!((alive));
    assert!(((count_4()) == (1)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
pub struct p4_mem_initializer_Wrapper {
    pub id: i32,
    pub seen: i32,
}
impl p4_mem_initializer_Wrapper {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p4_mem_initializer_Wrapper {
    fn default() -> Self {
        unsafe {
            p4_mem_initializer_Wrapper {
                id: {
                    temporary!(__tmp_44: Tracked = ZeroInitialization::zero_init());
                    ({
                        temporary!(__tmp_44, Tracked::constructor_1(&raw mut __tmp_44, 1));
                        id_of_11(LvalueRef::bind(&mut __tmp_44))
                    })
                },
                seen: count_4(),
            }
        }
    }
}
pub unsafe fn test_41() {
    reset_3();
    let mut wrapper: p4_mem_initializer_Wrapper = <p4_mem_initializer_Wrapper>::default();
    assert!((((wrapper.id) == (1)) && ((wrapper.seen) == (1))));
}
pub unsafe fn test_42() {
    reset_3();
    switch!(match {
        temporary!(__tmp_45: Tracked = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_45, Tracked::constructor_1(&raw mut __tmp_45, 1));
            id_of_11(LvalueRef::bind(&mut __tmp_45))
        })
    } {
        __v if __v == 1 => {
            assert!(((count_4()) == (1)));
            break;
        }
        _ => {
            assert!((false));
        }
    });
    {
        let mut id: i32 = {
            temporary!(__tmp_46: Tracked = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_46, Tracked::constructor_1(&raw mut __tmp_46, 2));
                id_of_11(LvalueRef::bind(&mut __tmp_46))
            })
        };
        if (id != 0) {
            assert!((((id) == (2)) && ((count_4()) == (2))));
        }
    }
    {
        let mut id: i32 = {
            temporary!(__tmp_47: Tracked = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_47, Tracked::constructor_1(&raw mut __tmp_47, 3));
                id_of_11(LvalueRef::bind(&mut __tmp_47))
            })
        };
        if ((id) == (3)) {
            assert!(((count_4()) == (3)));
        }
    }
    let mut iterations: i32 = 0;
    let mut __do_while = true;
    'loop_: while __do_while
        || ({
            temporary!(__tmp_48: Tracked = ZeroInitialization::zero_init());
            (({
                temporary!(
                    __tmp_48,
                    Tracked::constructor_1(&raw mut __tmp_48, iterations)
                );
                id_of_11(LvalueRef::bind(&mut __tmp_48))
            }) < (2))
        })
    {
        __do_while = false;
        iterations.prefix_inc();
    }
    assert!((((iterations) == (2)) && ((count_4()) == (5))));
}
pub unsafe fn test_43() {
    let mut round: i32 = 0_i32;
    goto_block!({
        '__entry: {
            reset_3();
            round = 0;
        }
        'again: {
            let mut alive: bool = {
                temporary!(__tmp_49: Tracked = ZeroInitialization::zero_init());
                (({
                    temporary!(__tmp_49, Tracked::constructor_1(&raw mut __tmp_49, round));
                    id_of_11(LvalueRef::bind(&mut __tmp_49))
                }) == (round))
                    && ((count_4()) == (round))
            };
            assert!((alive));
            if ((*round.prefix_inc()) < (2)) {
                goto!('again);
            }
            assert!(((count_4()) == (2)));
        }
    });
}
pub unsafe fn test_44() {
    reset_3();
    let mut values: [i32; 2] = {
        temporary!(__tmp_50: Tracked = ZeroInitialization::zero_init());
        [
            ({
                temporary!(__tmp_50, Tracked::constructor_1(&raw mut __tmp_50, 1));
                id_of_11(LvalueRef::bind(&mut __tmp_50))
            }),
            count_4(),
        ]
    };
    assert!(
        ((((values[(0) as usize]) == (1)) && ((values[(1) as usize]) == (0)))
            && ((count_4()) == (1)))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
pub struct p4_default_member_initializer_of_constructor_Defaults {
    pub id: i32,
    pub seen: i32,
}
impl p4_default_member_initializer_of_constructor_Defaults {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p4_default_member_initializer_of_constructor_Defaults {
    fn default() -> Self {
        unsafe {
            p4_default_member_initializer_of_constructor_Defaults {
                id: {
                    temporary!(__tmp_51: Tracked = ZeroInitialization::zero_init());
                    ({
                        temporary!(__tmp_51, Tracked::constructor_1(&raw mut __tmp_51, 1));
                        id_of_11(LvalueRef::bind(&mut __tmp_51))
                    })
                },
                seen: count_4(),
            }
        }
    }
}
pub unsafe fn test_45() {
    reset_3();
    let mut defaults: p4_default_member_initializer_of_constructor_Defaults =
        <p4_default_member_initializer_of_constructor_Defaults>::default();
    assert!(((((defaults.id) == (1)) && ((defaults.seen) == (1))) && ((count_4()) == (1))));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, LvalueRef<Const<Tracked >>)]
pub struct p4_array_initializer_default_arguments_Element {
    pub seen: i32,
}
impl p4_array_initializer_default_arguments_Element {
    pub unsafe fn constructor_1(this: *mut Self, tracked: LvalueRef<Const<Tracked>>) {
        let tracked = (tracked.as_ptr() as *const Tracked);
        (&raw mut (*this).seen).write(count_4());
    }
}
impl Constructor<()> for p4_array_initializer_default_arguments_Element {
    unsafe fn constructor(this: *mut Self, _: ()) {
        {
            temporary!(__tmp_52: Tracked = ZeroInitialization::zero_init());
            p4_array_initializer_default_arguments_Element::constructor_1(
                this,
                LvalueRef::bind(temporary!(
                    __tmp_52,
                    Tracked::constructor_1(&raw mut __tmp_52, 1)
                )),
            )
        };
    }
}
pub unsafe fn test_46() {
    reset_3();
    let mut elements: [p4_array_initializer_default_arguments_Element; 2] =
        ZeroInitialization::zero_init();
    {
        temporary!(__tmp_53: Tracked = ZeroInitialization::zero_init());
        temporary!(__tmp_54: Tracked = ZeroInitialization::zero_init());
        {
            p4_array_initializer_default_arguments_Element::constructor_1(
                &raw mut (*&raw mut elements)[0],
                LvalueRef::bind(temporary!(
                    __tmp_53,
                    Tracked::constructor_1(&raw mut __tmp_53, 1)
                )),
            );
            p4_array_initializer_default_arguments_Element::constructor_1(
                &raw mut (*&raw mut elements)[1],
                LvalueRef::bind(temporary!(
                    __tmp_54,
                    Tracked::constructor_1(&raw mut __tmp_54, 1)
                )),
            );
        }
    };
    assert!(
        ((((elements[(0) as usize].seen) == (0)) && ((elements[(1) as usize].seen) == (0)))
            && ((count_4()) == (2)))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, LvalueRef<Const<Tracked >>)]
pub struct p4_constructor_argument_Wrapper {
    pub id: i32,
    pub seen: i32,
}
impl p4_constructor_argument_Wrapper {
    pub unsafe fn constructor_1(this: *mut Self, tracked: LvalueRef<Const<Tracked>>) {
        let tracked = (tracked.as_ptr() as *const Tracked);
        (&raw mut (*this).id).write((*tracked).id);
        (&raw mut (*this).seen).write(count_4());
    }
}
pub unsafe fn test_47() {
    reset_3();
    object!(direct, (p4_constructor_argument_Wrapper), |direct| {
        temporary!(__tmp_55: Tracked = ZeroInitialization::zero_init());
        p4_constructor_argument_Wrapper::constructor_1(
            direct,
            LvalueRef::bind(temporary!(
                __tmp_55,
                Tracked::constructor_1(&raw mut __tmp_55, 1)
            )),
        )
    });
    assert!(((((direct.id) == (1)) && ((direct.seen) == (0))) && ((count_4()) == (1))));
    object!(copied, (p4_constructor_argument_Wrapper), |copied| {
        temporary!(__tmp_56: Tracked = ZeroInitialization::zero_init());
        p4_constructor_argument_Wrapper::constructor_1(
            copied,
            LvalueRef::bind(temporary!(
                __tmp_56,
                Tracked::constructor_1(&raw mut __tmp_56, 2)
            )),
        )
    });
    assert!(((((copied.id) == (2)) && ((copied.seen) == (1))) && ((count_4()) == (2))));
}
pub unsafe fn test_48() {
    reset_3();
    let mut run: FnPtr<fn() -> bool> = FnPtr::<fn() -> bool>::new(|| -> bool {
        unsafe {
            return {
                temporary!(__tmp_57: Tracked = ZeroInitialization::zero_init());
                (({
                    temporary!(__tmp_57, Tracked::constructor_1(&raw mut __tmp_57, 1));
                    id_of_11(LvalueRef::bind(&mut __tmp_57))
                }) == (1))
                    && ((count_4()) == (0))
            };
        }
    });
    let mut inner: bool = (run.call()) && ((count_4()) == (1));
    assert!((inner));
}
pub unsafe fn test_49() {
    reset_3();
    let mut id: FnPtr<fn(LvalueRef<Const<Tracked>>) -> i32> =
        FnPtr::<fn(LvalueRef<Const<Tracked>>) -> i32>::new(
            |tracked: LvalueRef<Const<Tracked>>| -> i32 {
                unsafe {
                    let tracked = (tracked.as_ptr() as *const Tracked);
                    return (*tracked).id;
                }
            },
        );
    let mut alive: bool = {
        temporary!(__tmp_58: Tracked = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_58, Tracked::constructor_1(&raw mut __tmp_58, 1));
            id.call(LvalueRef::bind(&mut __tmp_58))
        }) == (1))
            && ((count_4()) == (0))
    };
    assert!((alive));
    assert!(((count_4()) == (1)));
}
pub unsafe fn test_50() {
    reset_3();
    let mut sum: i32 = {
        temporary!(__tmp_59: Tracked = ZeroInitialization::zero_init());
        temporary!(__tmp_60: Tracked = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_59, Tracked::constructor_1(&raw mut __tmp_59, 1));
            temporary!(__tmp_60, Tracked::constructor_1(&raw mut __tmp_60, 2));
            operator_add_6(
                LvalueRef::bind(&mut __tmp_59),
                LvalueRef::bind(&mut __tmp_60),
            )
        })
    };
    assert!((((sum) == (3)) && ((count_4()) == (2))));
    reset_3();
    let mut alive: bool = {
        temporary!(__tmp_62: Tracked = ZeroInitialization::zero_init());
        temporary!(__tmp_64: Tracked = ZeroInitialization::zero_init());
        (((*((match (
            (temporary!(__tmp_62, Tracked::constructor_1(&raw mut __tmp_62, 1)) as *const Tracked),
            (temporary!(__tmp_64, Tracked::constructor_1(&raw mut __tmp_64, 2)) as *const Tracked),
        ) {
            (__tmp_61, __tmp_63) => {
                let __a: *const _ = (__tmp_61);
                let __b: *const _ = (__tmp_63);
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b.bind_lvalue_const()
                } else {
                    __a.bind_lvalue_const()
                }
            }
        })
        .as_ptr() as *const Tracked))
            .id)
            == (2))
            && ((count_4()) == (0))
    };
    assert!((alive));
    assert!(((count_4()) == (2)));
    reset_3();
    {
        object!(values, (CxxVector<Tracked>), |values| {
            DefaultConstructible::default_constructor((values))
        });
        CxxVector::reserve((&mut values).bind_lvalue(), (1_usize));
        {
            temporary!(__tmp_65: Tracked = ZeroInitialization::zero_init());
            CxxVector::push_back_rvalue(
                (&mut values).bind_lvalue(),
                (temporary!(__tmp_65, Tracked::constructor_1(&raw mut __tmp_65, 3))).bind_rvalue(),
            )
        };
        assert!(
            (((count_4()) == (1))
                && (((*((CxxVector::element((&mut values).bind_lvalue(), (0_usize)).bind_lvalue())
                    .as_ptr() as *mut Tracked))
                    .id) == (3)))
        );
        object!(numbers, (CxxVector<i32>), |numbers| {
            DefaultConstructible::default_constructor((numbers))
        });
        CxxVector::push_back_rvalue((&mut numbers).bind_lvalue(), (&mut (5)).bind_rvalue());
        assert!(
            ((*((CxxVector::element((&mut numbers).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
                as *mut i32))
                == (5))
        );
    }
    assert!(((count_4()) == (2)));
}
pub unsafe fn test_51(mut flag: bool) {
    reset_3();
    let mut late: bool = {
        temporary!(__tmp_66: Tracked = ZeroInitialization::zero_init());
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_2)) == (0))
            && (({
                temporary!(__tmp_66, Tracked::constructor_1(&raw mut __tmp_66, 1));
                id_of_11(LvalueRef::bind(&mut __tmp_66))
            }) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_2)) == (1))
    };
    assert!((late));
    let mut seen: i32 = {
        temporary!(__tmp_67: Tracked = ZeroInitialization::zero_init());
        if flag {
            ({
                temporary!(__tmp_67, Tracked::constructor_1(&raw mut __tmp_67, 2));
                id_of_11(LvalueRef::bind(&mut __tmp_67))
            })
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_2))
        }
    };
    assert!(
        ((((seen) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_2)) == (1)))
            && ((count_4()) == (1)))
    );
}
pub unsafe fn test_52(mut flag: bool) {
    reset_3();
    let mut id: i32 = {
        temporary!(__tmp_68: Tracked = ZeroInitialization::zero_init());
        (*temporary!(
            __tmp_68,
            if flag {
                make_7(&raw mut __tmp_68, 1);
            } else {
                make_7(&raw mut __tmp_68, 2);
            }
        ))
        .id
    };
    assert!(
        ((((id) == (1)) && ((count_4()) == (1)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1)))
    );
    let mut plain: i32 = {
        temporary!(__tmp_69: Plain = ZeroInitialization::zero_init());
        (*temporary!(
            __tmp_69,
            if flag {
                make_plain_8(&raw mut __tmp_69, 3);
            } else {
                (&raw mut __tmp_69).write(Plain { id: 4 });
            }
        ))
        .id
    };
    assert!(
        ((((plain) == (3)) && ((count_4()) == (2)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (3)))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_member_function_and_pointer_arguments_Receiver {}
impl p4_member_function_and_pointer_arguments_Receiver {
    pub unsafe fn id_of(this: LvalueRef<Const<Self>>, tracked: LvalueRef<Const<Tracked>>) -> i32 {
        let this = (this.as_ptr() as *const p4_member_function_and_pointer_arguments_Receiver);
        let tracked = (tracked.as_ptr() as *const Tracked);
        return (*tracked).id;
    }
}
pub unsafe fn test_53() {
    reset_3();
    let mut receiver: p4_member_function_and_pointer_arguments_Receiver =
        <p4_member_function_and_pointer_arguments_Receiver>::default();
    let mut alive: bool = {
        temporary!(__tmp_70: Tracked = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_70, Tracked::constructor_1(&raw mut __tmp_70, 1));
            p4_member_function_and_pointer_arguments_Receiver::id_of(
                LvalueRef::bind(&raw const receiver),
                LvalueRef::bind(&mut __tmp_70),
            )
        }) == (1))
            && ((count_4()) == (0))
    };
    assert!(((alive) && ((count_4()) == (1))));
    let mut pointer: Option<unsafe fn(LvalueRef<Const<Tracked>>) -> i32> = Some(id_of_11);
    {
        temporary!(__tmp_71: Tracked = ZeroInitialization::zero_init());
        alive = (({
            temporary!(__tmp_71, Tracked::constructor_1(&raw mut __tmp_71, 2));
            (pointer).unwrap()(LvalueRef::bind(&mut __tmp_71))
        }) == (2))
            && ((count_4()) == (1))
    };
    assert!(((alive) && ((count_4()) == (2))));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, LvalueRef<Const<Tracked >>)]
pub struct p4_new_expression_argument_Wrapper {
    pub seen: i32,
}
impl p4_new_expression_argument_Wrapper {
    pub unsafe fn constructor_1(this: *mut Self, tracked: LvalueRef<Const<Tracked>>) {
        let tracked = (tracked.as_ptr() as *const Tracked);
        (&raw mut (*this).seen).write(count_4());
    }
}
pub unsafe fn test_54() {
    reset_3();
    let mut wrapper: *mut p4_new_expression_argument_Wrapper = {
        let __p: *mut p4_new_expression_argument_Wrapper =
            Box::leak(Box::new(<p4_new_expression_argument_Wrapper>::zero_init()));
        {
            temporary!(__tmp_72: Tracked = ZeroInitialization::zero_init());
            p4_new_expression_argument_Wrapper::constructor_1(
                __p,
                LvalueRef::bind(temporary!(
                    __tmp_72,
                    Tracked::constructor_1(&raw mut __tmp_72, 1)
                )),
            )
        };
        __p
    };
    assert!(((((*wrapper).seen) == (0)) && ((count_4()) == (1))));
    {
        let __p = wrapper;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
}
pub unsafe fn once_55() -> bool {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut alive_56));
}
pub unsafe fn test_57() {
    reset_3();
    assert!(((once_55()) && ((count_4()) == (1))));
    assert!(
        (((once_55()) && ((count_4()) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_2)) == (1)))
    );
}
static mut alive_56: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe {
    {
        temporary!(__tmp_73: Tracked = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_73, Tracked::constructor_1(&raw mut __tmp_73, 1));
            id_of_11(LvalueRef::bind(&mut __tmp_73))
        }) == (1))
            && ((count_4()) == (0))
    }
});
pub static mut alive_58: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe {
    {
        temporary!(__tmp_74: Tracked = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_74, Tracked::constructor_1(&raw mut __tmp_74, 1));
            id_of_11(LvalueRef::bind(&mut __tmp_74))
        }) == (1))
            && ((count_4()) == (0))
    }
});
pub static mut seen_59: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { count_4() });
pub unsafe fn test_60() {
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut alive_58))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut seen_59)) == (1)))
    );
}
pub unsafe fn test_61() {
    reset_3();
    let mut alive: bool = {
        temporary!(__tmp_76: Source = ZeroInitialization::zero_init());
        temporary!(__tmp_75: Tracked = ZeroInitialization::zero_init());
        (({
            temporary!(
                __tmp_75,
                Source::to_Tracked(
                    LvalueRef::bind(&(*(temporary!(__tmp_76 = Source { id: 1 })))),
                    &raw mut __tmp_75,
                )
            );
            id_of_11(LvalueRef::bind(&mut __tmp_75))
        }) == (1))
            && ((count_4()) == (0))
    };
    assert!(((alive) && ((count_4()) == (2))));
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize]) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (-1_i32)))
    );
    {
        temporary!(__tmp_77: Tracked = ZeroInitialization::zero_init());
        alive = (({
            temporary!(__tmp_77, Tracked::constructor_1(&raw mut __tmp_77, 2));
            id_of_11(LvalueRef::bind(&mut __tmp_77))
        }) == (2))
            && ((count_4()) == (2))
    };
    assert!(
        (((alive) && ((count_4()) == (3)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(2) as usize])
                == (2)))
    );
}
pub unsafe fn test_62() {
    reset_3();
    object!(target, Tracked::constructor_1(0));
    {
        temporary!(__tmp_78: Tracked = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_78, make_7(&raw mut __tmp_78, 1,));
            assign!(target = __tmp_78)
        })
    };
    assert!(
        ((((target.id) == (1)) && ((count_4()) == (1)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1)))
    );
    {
        temporary!(__tmp_79: Tracked = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_79, Tracked::constructor_1(&raw mut __tmp_79, 2));
            assign!(target = __tmp_79)
        })
    };
    assert!(
        ((((target.id) == (2)) && ((count_4()) == (2)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (2)))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, LvalueRef<Const<Tracked >>)]
pub struct p4_return_order_Snapshot {
    pub seen: i32,
}
impl p4_return_order_Snapshot {
    pub unsafe fn constructor_1(this: *mut Self, tracked: LvalueRef<Const<Tracked>>) {
        let tracked = (tracked.as_ptr() as *const Tracked);
        (&raw mut (*this).seen).write(count_4());
    }
}
pub unsafe fn build_63() -> p4_return_order_Snapshot {
    object!(local, Tracked::constructor_1(1));
    return {
        temporary!(__tmp_80: Tracked = ZeroInitialization::zero_init());
        {
            let mut __v: p4_return_order_Snapshot = ZeroInitialization::zero_init();
            p4_return_order_Snapshot::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_80,
                    Tracked::constructor_1(&raw mut __tmp_80, 2)
                )),
            );
            __v
        }
    };
}
pub unsafe fn test_64() {
    reset_3();
    let mut snapshot: p4_return_order_Snapshot = build_63();
    assert!((((snapshot.seen) == (0)) && ((count_4()) == (2))));
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize]) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (1)))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone,
    VaArg,
    CppRecord,
    DefaultInitializable,
    Memberwise,
    CopyConstructible,
    MoveConstructible,
    Swappable,
)]
#[memberwise(move_assign, copy_assign)]
pub struct p4_contextual_conversion_Truthy {
    pub tracked: Tracked,
}
impl p4_contextual_conversion_Truthy {
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const p4_contextual_conversion_Truthy);
        return ((count_4()) == (0));
    }
}
pub unsafe fn test_65() {
    reset_3();
    if {
        temporary!(__tmp_81: p4_contextual_conversion_Truthy = ZeroInitialization::zero_init());
        p4_contextual_conversion_Truthy::to_bool(LvalueRef::bind(
            &(*(temporary!(__tmp_81, {
                Tracked::constructor_1(&raw mut (*&raw mut __tmp_81).tracked, 1);
            }))),
        ))
    } {
        assert!(((count_4()) == (1)));
    } else {
        assert!((false));
    }
}
pub unsafe fn test_66() {
    reset_3();
    let mut id: i32 = {
        temporary!(__tmp_82: FnPtr<fn() -> i32 > = ZeroInitialization::zero_init());
        (*temporary!(
            __tmp_82 = lambda!(
                {
                    let tracked: Tracked = {
                        let mut __v: Tracked = ZeroInitialization::zero_init();
                        Tracked::constructor_1(&raw mut __v, 1);
                        __v
                    };
                },
                || -> i32 {
                    return tracked.id;
                }
            )
        ))
        .call()
    };
    assert!((((id) == (1)) && ((count_4()) == (1))));
    let mut alive: bool = {
        temporary!(__tmp_83: FnPtr<fn() -> bool > = ZeroInitialization::zero_init());
        ((*temporary!(
            __tmp_83 = lambda!(
                {
                    let tracked: Tracked = {
                        let mut __v: Tracked = ZeroInitialization::zero_init();
                        Tracked::constructor_1(&raw mut __v, 2);
                        __v
                    };
                },
                || -> bool {
                    return ((count_4()) == (1));
                }
            )
        ))
        .call())
            && ((count_4()) == (1))
    };
    assert!(
        (((alive) && ((count_4()) == (2)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (2)))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, LvalueRef<Const<Tracked >>)]
pub struct p5_default_argument_of_array_element_Element {
    pub seen: i32,
}
impl p5_default_argument_of_array_element_Element {
    pub unsafe fn constructor_1(this: *mut Self, tracked: LvalueRef<Const<Tracked>>) {
        let tracked = (tracked.as_ptr() as *const Tracked);
        (&raw mut (*this).seen).write(count_4());
    }
}
impl Constructor<()> for p5_default_argument_of_array_element_Element {
    unsafe fn constructor(this: *mut Self, _: ()) {
        {
            temporary!(__tmp_84: Tracked = ZeroInitialization::zero_init());
            p5_default_argument_of_array_element_Element::constructor_1(
                this,
                LvalueRef::bind(temporary!(
                    __tmp_84,
                    Tracked::constructor_1(&raw mut __tmp_84, 1)
                )),
            )
        };
    }
}
pub unsafe fn test_67() {
    reset_3();
    let mut elements: [p5_default_argument_of_array_element_Element; 2] =
        ZeroInitialization::zero_init();
    {
        temporary!(__tmp_86: Tracked = ZeroInitialization::zero_init());
        for __tmp_85 in 0..2 {
            p5_default_argument_of_array_element_Element::constructor_1(
                &raw mut (*&raw mut elements)[__tmp_85],
                LvalueRef::bind(temporary!(
                    __tmp_86,
                    Tracked::constructor_1(&raw mut __tmp_86, 1)
                )),
            );
        }
    };
    assert!(
        ((((elements[(0) as usize].seen) == (0)) && ((elements[(1) as usize].seen) == (1)))
            && ((count_4()) == (2)))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, LvalueRef<Const<Tracked >>)]
pub struct p5_default_argument_of_new_array_Element {
    pub seen: i32,
}
impl p5_default_argument_of_new_array_Element {
    pub unsafe fn constructor_1(this: *mut Self, tracked: LvalueRef<Const<Tracked>>) {
        let tracked = (tracked.as_ptr() as *const Tracked);
        (&raw mut (*this).seen).write(count_4());
    }
}
impl Constructor<()> for p5_default_argument_of_new_array_Element {
    unsafe fn constructor(this: *mut Self, _: ()) {
        {
            temporary!(__tmp_87: Tracked = ZeroInitialization::zero_init());
            p5_default_argument_of_new_array_Element::constructor_1(
                this,
                LvalueRef::bind(temporary!(
                    __tmp_87,
                    Tracked::constructor_1(&raw mut __tmp_87, 1)
                )),
            )
        };
    }
}
pub unsafe fn test_68() {
    reset_3();
    let mut elements: *mut p5_default_argument_of_new_array_Element = {
        let __n = (2_usize) as usize;
        let __p: &mut [p5_default_argument_of_new_array_Element] = Box::leak(
            (0..__n)
                .map(|_| <p5_default_argument_of_new_array_Element>::zero_init())
                .collect::<Box<[p5_default_argument_of_new_array_Element]>>(),
        );
        for __i in 0..__n {
            {
                temporary!(__tmp_88: Tracked = ZeroInitialization::zero_init());
                p5_default_argument_of_new_array_Element::constructor_1(
                    &raw mut __p[__i],
                    LvalueRef::bind(temporary!(
                        __tmp_88,
                        Tracked::constructor_1(&raw mut __tmp_88, 1)
                    )),
                )
            };
        }
        __p
    }
    .as_mut_ptr();
    assert!(
        (((((*elements.offset((0) as isize)).seen) == (0))
            && (((*elements.offset((1) as isize)).seen) == (1)))
            && ((count_4()) == (2)))
    );
    {
        let __p = elements;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<p5_default_argument_of_new_array_Element>(),
            )))
        }
    };
}
pub unsafe fn test_69() {
    reset_3();
    {
        temporary!(__tmp_89: Tracked = ZeroInitialization::zero_init());
        let bound: *const Tracked =
            temporary!(__tmp_89, Tracked::constructor_1(&raw mut __tmp_89, 1));
        assert!((((count_4()) == (0)) && (((*bound).id) == (1))));
    }
    assert!(
        (((count_4()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1)))
    );
}
pub unsafe fn test_70() {
    reset_3();
    {
        temporary!(__tmp_90: Tracked = ZeroInitialization::zero_init());
        let constant: *const Tracked =
            &(*(temporary!(__tmp_90, Tracked::constructor_1(&raw mut __tmp_90, 1))));
        temporary!(__tmp_91: Tracked = ZeroInitialization::zero_init());
        let dynamic: *const Tracked =
            &(*(temporary!(__tmp_91, Tracked::constructor_1(&raw mut __tmp_91, 2))));
        temporary!(__tmp_92: Tracked = ZeroInitialization::zero_init());
        let reinterpreted: *const Tracked =
            &(*(temporary!(__tmp_92, Tracked::constructor_1(&raw mut __tmp_92, 3))));
        temporary!(__tmp_93: Tracked = ZeroInitialization::zero_init());
        let explicit_conversion: *const Tracked =
            &(*(temporary!(__tmp_93, Tracked::constructor_1(&raw mut __tmp_93, 4))));
        assert!(((count_4()) == (0)));
        assert!(((((*constant).id) == (1)) && (((*dynamic).id) == (2))));
        assert!(((((*reinterpreted).id) == (3)) && (((*explicit_conversion).id) == (4))));
    }
    assert!(((count_4()) == (4)));
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize]) == (4))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (3)))
    );
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(2) as usize]) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(3) as usize])
                == (1)))
    );
}
pub unsafe fn test_71() {
    reset_3();
    {
        temporary!(__tmp_94: [ Tracked ; 2] = ZeroInitialization::zero_init());
        let mut list: CxxInitializerList<Tracked> = CxxInitializerList::new(
            (temporary!(__tmp_94, {
                Tracked::constructor_1(&raw mut (*&raw mut __tmp_94)[0], 1);
                Tracked::constructor_1(&raw mut (*&raw mut __tmp_94)[1], 2);
            }) as *const Tracked),
            2,
        );
        assert!(
            (((count_4()) == (0))
                && ((CxxInitializerList::size((&mut list).bind_lvalue_const())) == (2_usize)))
        );
    }
    assert!(
        ((((count_4()) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (2)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (1)))
    );
}
pub unsafe fn test_72() {
    reset_3();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                temporary!(__tmp_95: Tracked = ZeroInitialization::zero_init());
                let bound: *const Tracked =
                    temporary!(__tmp_95, Tracked::constructor_1(&raw mut __tmp_95, i));
                assert!((((count_4()) == (i)) && (((*bound).id) == (i))));
            }
            i.prefix_inc();
        }
    }
    assert!(((count_4()) == (2)));
}
pub unsafe fn leave_early_73() -> i32 {
    temporary!(__tmp_96: Tracked = ZeroInitialization::zero_init());
    let bound: *const Tracked = temporary!(__tmp_96, Tracked::constructor_1(&raw mut __tmp_96, 2));
    if (((*bound).id) == (2)) {
        return count_4();
    }
    return -1_i32;
}
pub unsafe fn test_74() {
    goto_block!({
        '__entry: {
            reset_3();
            'loop_: while true {
                temporary!(__tmp_97: Tracked = ZeroInitialization::zero_init());
                let bound: *const Tracked =
                    temporary!(__tmp_97, Tracked::constructor_1(&raw mut __tmp_97, 1));
                if (((*bound).id) == (1)) {
                    break;
                };
            }
            assert!(((count_4()) == (1)));
            assert!((((leave_early_73()) == (1)) && ((count_4()) == (2))));
            {
                temporary!(__tmp_98: Tracked = ZeroInitialization::zero_init());
                let bound: *const Tracked =
                    temporary!(__tmp_98, Tracked::constructor_1(&raw mut __tmp_98, 3));
                if (((*bound).id) == (3)) {
                    goto!('out);
                }
            }
        }
        'out: {
            assert!(
                (((count_4()) == (3))
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))
                        [(2) as usize])
                        == (3)))
            );
        }
    });
}
pub unsafe fn test_75() {
    reset_3();
    {
        temporary!(__tmp_99: Tracked = ZeroInitialization::zero_init());
        let bound: *const Tracked =
            temporary!(__tmp_99, Tracked::constructor_1(&raw mut __tmp_99, 1));
        if (((*bound).id) == (1)) {
            assert!(((count_4()) == (0)));
        }
    }
    assert!(((count_4()) == (1)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p6_1_converted_initializer_Bits {
    pub field: i32,
}
pub unsafe fn test_76() {
    reset_3();
    {
        temporary!(__tmp_100: Tracked = ZeroInitialization::zero_init());
        let converted: *const Tracked = {
            temporary!(__tmp_101: Source = ZeroInitialization::zero_init());
            temporary!(
                __tmp_100,
                Source::to_Tracked(
                    LvalueRef::bind(&(*(temporary!(__tmp_101 = Source { id: 1 })))),
                    &raw mut __tmp_100,
                )
            )
        };
        assert!(
            ((((count_4()) == (1))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))
                    [(0) as usize])
                    == (-1_i32)))
                && (((*converted).id) == (1)))
        );
        temporary!(__tmp_102: Tracked = ZeroInitialization::zero_init());
        let constructed: *const Tracked =
            temporary!(__tmp_102, Tracked::constructor_1(&raw mut __tmp_102, 2));
        temporary!(__tmp_103: Tracked = ZeroInitialization::zero_init());
        let listed: *const Tracked =
            temporary!(__tmp_103, Tracked::constructor_1(&raw mut __tmp_103, 3));
        temporary!(__tmp_104: f64 = ZeroInitialization::zero_init());
        let widened: *const f64 = temporary!(__tmp_104 = 4_f64);
        let mut narrow: i32 = 5;
        temporary!(__tmp_105: i64 = ZeroInitialization::zero_init());
        let copied: *const i64 = temporary!(__tmp_105 = (narrow as i64));
        narrow = 6;
        let mut bits: p6_1_converted_initializer_Bits =
            p6_1_converted_initializer_Bits { field: 7 };
        temporary!(__tmp_106: i32 = ZeroInitialization::zero_init());
        let field: *const i32 = temporary!(__tmp_106 = bits.field);
        bits.field = 1;
        assert!(
            ((((count_4()) == (1)) && (((*constructed).id) == (2))) && (((*listed).id) == (3)))
        );
        assert!(((((*widened) == (4_f64)) && ((*copied) == (5_i64))) && ((*field) == (7))));
    }
    assert!(((count_4()) == (4)));
    assert!(
        (((((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize]) == (3))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(2) as usize])
                == (2)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(3) as usize])
                == (1)))
    );
}
pub unsafe fn test_77() {
    reset_3();
    {
        temporary!(__tmp_107: Tracked = ZeroInitialization::zero_init());
        let __decomp_78: *const Tracked = temporary!(__tmp_107, make_7(&raw mut __tmp_107, 1,));
        object!(
            __decomp_79,
            (Tracked),
            |__decomp_79| make_7(__decomp_79, 2,)
        );
        assert!(
            ((((count_4()) == (0)) && (((*__decomp_78).id) == (1))) && ((__decomp_79.id) == (2)))
        );
    }
    assert!(
        ((((count_4()) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (2)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (1)))
    );
}
pub unsafe fn test_80() {
    reset_3();
    {
        temporary!(__tmp_108: Tracked = ZeroInitialization::zero_init());
        let id: *const i32 =
            &(*(temporary!(__tmp_108, Tracked::constructor_1(&raw mut __tmp_108, 1)))).id;
        assert!((((count_4()) == (0)) && ((*id) == (1))));
    }
    assert!(
        (((count_4()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1)))
    );
}
pub unsafe fn test_81(mut flag: bool) {
    reset_3();
    {
        temporary!(__tmp_109: Tracked = ZeroInitialization::zero_init());
        let parenthesized: *const Tracked =
            temporary!(__tmp_109, Tracked::constructor_1(&raw mut __tmp_109, 1));
        temporary!(__tmp_110: [ Tracked ; 2] = ZeroInitialization::zero_init());
        let element: *const Tracked = &(*(temporary!(__tmp_110, {
            Tracked::constructor_1(&raw mut (*&raw mut __tmp_110)[0], 2);
            Tracked::constructor_1(&raw mut (*&raw mut __tmp_110)[1], 3);
        })))[(0) as usize];
        temporary!(__tmp_111: Tracked = ZeroInitialization::zero_init());
        let member: *const i32 =
            &(*(&mut (*(temporary!(__tmp_111, Tracked::constructor_1(&raw mut __tmp_111, 4))))
                as *mut Tracked)
                .wrapping_byte_offset(
                    (DataMemberPointer::from_offset(::std::mem::offset_of!(Tracked, id) as isize))
                        .offset(),
                )
                .cast::<i32>());
        temporary!(__tmp_112: Tracked = ZeroInitialization::zero_init());
        let cast: *const Tracked =
            &(*(temporary!(__tmp_112, Tracked::constructor_1(&raw mut __tmp_112, 5))));
        temporary!(__tmp_113: Tracked = ZeroInitialization::zero_init());
        temporary!(__tmp_114: Tracked = ZeroInitialization::zero_init());
        let chosen: *mut Tracked = &mut (*if flag {
            (temporary!(__tmp_113, Tracked::constructor_1(&raw mut __tmp_113, 6)) as *mut Tracked)
        } else {
            (temporary!(__tmp_114, Tracked::constructor_1(&raw mut __tmp_114, 7)) as *mut Tracked)
        });
        temporary!(__tmp_115: Tracked = ZeroInitialization::zero_init());
        let last: *mut Tracked = &mut (*({
            0;
            temporary!(__tmp_115, Tracked::constructor_1(&raw mut __tmp_115, 8))
        }));
        assert!(((count_4()) == (0)));
        assert!(
            (((((*parenthesized).id) == (1)) && (((*element).id) == (2))) && ((*member) == (4)))
        );
        assert!((((((*cast).id) == (5)) && (((*chosen).id) == (6))) && (((*last).id) == (8))));
    }
    assert!(((count_4()) == (7)));
    assert!(
        (((((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize]) == (8))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (6)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(2) as usize])
                == (5)))
    );
    assert!(
        (((((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(3) as usize]) == (4))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(4) as usize])
                == (3)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(5) as usize])
                == (2)))
    );
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(6) as usize]) == (1)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p6_recursive_extension_Holder {
    pub tracked: *const Tracked,
}
pub unsafe fn test_82() {
    reset_3();
    {
        temporary!(__tmp_117: Tracked = ZeroInitialization::zero_init());
        temporary!(__tmp_116: p6_recursive_extension_Holder = ZeroInitialization::zero_init());
        let holder: *const p6_recursive_extension_Holder = temporary!(
            __tmp_116 = p6_recursive_extension_Holder {
                tracked: temporary!(__tmp_117, Tracked::constructor_1(&raw mut __tmp_117, 1)),
            }
        );
        assert!((((count_4()) == (0)) && (((*(*holder).tracked).id) == (1))));
    }
    assert!(((count_4()) == (1)));
}
pub unsafe fn test_83() {
    reset_3();
    let mut alive: bool = {
        temporary!(__tmp_118: Tracked = ZeroInitialization::zero_init());
        (((*(({
            temporary!(__tmp_118, Tracked::constructor_1(&raw mut __tmp_118, 1));
            identity_12(LvalueRef::bind(&mut __tmp_118))
        })
        .as_ptr() as *const Tracked))
            .id)
            == (1))
            && ((count_4()) == (0))
    };
    assert!((alive));
    assert!(
        (((count_4()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1)))
    );
}
pub unsafe fn take_84(tracked: RvalueRef<Tracked>) -> i32 {
    let tracked = (tracked.as_ptr() as *mut Tracked);
    return (*tracked).id;
}
pub unsafe fn test_85() {
    reset_3();
    let mut alive: bool = {
        temporary!(__tmp_119: Tracked = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_119, Tracked::constructor_1(&raw mut __tmp_119, 1));
            take_84(RvalueRef::bind(&mut __tmp_119))
        }) == (1))
            && ((count_4()) == (0))
    };
    assert!(((alive) && ((count_4()) == (1))));
    {
        temporary!(__tmp_120: Tracked = ZeroInitialization::zero_init());
        alive = ((take_84(RvalueRef::bind(
            &mut (*(temporary!(__tmp_120, Tracked::constructor_1(&raw mut __tmp_120, 2)))),
        ))) == (2))
            && ((count_4()) == (1))
    };
    assert!(((alive) && ((count_4()) == (2))));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p6_10_parenthesized_aggregate_Holder {
    pub tracked: *const Tracked,
}
pub unsafe fn test_86() {
    reset_3();
    {
        temporary!(__tmp_121: p6_10_parenthesized_aggregate_Holder = ZeroInitialization::zero_init());
        let holder: *const p6_10_parenthesized_aggregate_Holder = {
            temporary!(__tmp_122: Tracked = ZeroInitialization::zero_init());
            temporary!(
                __tmp_121 = p6_10_parenthesized_aggregate_Holder {
                    tracked: temporary!(__tmp_122, Tracked::constructor_1(&raw mut __tmp_122, 1)),
                }
            )
        };
        assert!(((count_4()) == (1)));
    }
    assert!(((count_4()) == (1)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p6_12_new_initializer_Holder {
    pub id: i32,
    pub tracked: *const Tracked,
}
pub unsafe fn test_87() {
    reset_3();
    let mut holder: *mut p6_12_new_initializer_Holder = {
        temporary!(__tmp_123: Tracked = ZeroInitialization::zero_init());
        (Box::leak(Box::new(p6_12_new_initializer_Holder {
            id: 1,
            tracked: temporary!(__tmp_123, Tracked::constructor_1(&raw mut __tmp_123, 2)),
        })) as *mut p6_12_new_initializer_Holder)
    };
    assert!((((count_4()) == (1)) && (((*holder).id) == (1))));
    {
        let __p = holder;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone,
    VaArg,
    CppRecord,
    DefaultInitializable,
    Memberwise,
    CopyConstructible,
    MoveConstructible,
    Swappable,
)]
#[memberwise(move_assign, copy_assign)]
pub struct p7_range_initializer_Holder {
    pub tracked: Tracked,
    pub values: [i32; 2],
}
impl p7_range_initializer_Holder {
    pub unsafe fn self_(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<p7_range_initializer_Holder>> {
        let this = (this.as_ptr() as *const p7_range_initializer_Holder);
        return LvalueRef::bind(&(*this));
    }
}
pub unsafe fn test_88() {
    reset_3();
    let mut sum: i32 = 0;
    {
        temporary!(__tmp_124: p7_range_initializer_Holder = ZeroInitialization::zero_init());
        let __range1: *const [i32; 2] = &(*((p7_range_initializer_Holder::self_(LvalueRef::bind(
            &(*(temporary!(__tmp_124, {
                Tracked::constructor_1(&raw mut (*&raw mut __tmp_124).tracked, 1);
                (&raw mut (*&raw mut __tmp_124).values).write([2, 3]);
            }))),
        )))
        .as_ptr()
            as *const p7_range_initializer_Holder))
            .values;
        let mut __begin1: *const i32 = (*__range1).as_ptr();
        let mut __end1: *const i32 = (*__range1).as_ptr().offset((2_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut value: i32 = (*__begin1);
            assert!(((count_4()) == (0)));
            sum += value;
        }
    }
    assert!(
        ((((sum) == (5)) && ((count_4()) == (1)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1)))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone,
    VaArg,
    CppRecord,
    DefaultInitializable,
    Memberwise,
    CopyConstructible,
    MoveConstructible,
    Swappable,
)]
#[memberwise(move_assign, copy_assign)]
pub struct p7_reference_argument_extended_Holder {
    pub tracked: Tracked,
    pub values: [i32; 2],
}
pub unsafe fn values_in_89(
    holder: LvalueRef<Const<p7_reference_argument_extended_Holder>>,
) -> *const [i32; 2] {
    let holder = (holder.as_ptr() as *const p7_reference_argument_extended_Holder);
    return &(*holder).values;
}
pub unsafe fn test_90() {
    reset_3();
    let mut sum: i32 = 0;
    {
        temporary!(__tmp_125: p7_reference_argument_extended_Holder = ZeroInitialization::zero_init());
        let __range1: *const [i32; 2] = ({
            temporary!(__tmp_125, {
                Tracked::constructor_1(&raw mut (*&raw mut __tmp_125).tracked, 1);
                (&raw mut (*&raw mut __tmp_125).values).write([2, 3]);
            });
            values_in_89(LvalueRef::bind(&mut __tmp_125))
        });
        let mut __begin1: *const i32 = (*__range1).as_ptr();
        let mut __end1: *const i32 = (*__range1).as_ptr().offset((2_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut value: i32 = (*__begin1);
            assert!(((count_4()) == (0)));
            sum += value;
        }
    }
    assert!((((sum) == (5)) && ((count_4()) == (1))));
}
pub unsafe fn test_91() {
    reset_3();
    let mut sum: i32 = 0;
    {
        temporary!(__tmp_127: [ Tracked ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_126: CxxInitializerList<Tracked> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<Tracked> = temporary!(
            __tmp_126 = CxxInitializerList::new(
                (temporary!(__tmp_127, {
                    Tracked::constructor_1(&raw mut (*&raw mut __tmp_127)[0], 1);
                    Tracked::constructor_1(&raw mut (*&raw mut __tmp_127)[1], 2);
                }) as *const Tracked),
                2
            )
        );
        let mut __begin1: *const Tracked =
            CxxInitializerList::begin((__range1).bind_lvalue_const());
        let mut __end1: *const Tracked = CxxInitializerList::end((__range1).bind_lvalue_const());
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let tracked: *const Tracked = &(*__begin1);
            assert!(((count_4()) == (0)));
            sum += (*tracked).id;
        }
    }
    assert!((((sum) == (3)) && ((count_4()) == (2))));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone,
    VaArg,
    CppRecord,
    DefaultInitializable,
    Memberwise,
    CopyConstructible,
    MoveConstructible,
    Swappable,
)]
#[memberwise(move_assign, copy_assign)]
pub struct p7_parameter_object_not_extended_Holder {
    pub tracked: Tracked,
}
pub unsafe fn values_of_92(
    holder: ParameterObject<p7_parameter_object_not_extended_Holder>,
) -> *const [i32; 2] {
    let holder = (holder.as_ptr() as *mut p7_parameter_object_not_extended_Holder);
    return &(*std::cell::LazyCell::force_mut(&mut *&raw mut values_93));
}
pub unsafe fn test_94() {
    reset_3();
    let mut sum: i32 = 0;
    {
        let __range1: *const [i32; 2] = {
            temporary!(__tmp_128: p7_parameter_object_not_extended_Holder = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_128, {
                    Tracked::constructor_1(&raw mut (*&raw mut __tmp_128).tracked, 1);
                });
                values_of_92(ParameterObject::bind(&mut __tmp_128))
            })
        };
        let mut __begin1: *const i32 = (*__range1).as_ptr();
        let mut __end1: *const i32 = (*__range1).as_ptr().offset((2_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut value: i32 = (*__begin1);
            assert!(((count_4()) == (1)));
            sum += value;
        }
    }
    assert!((((sum) == (5)) && ((count_4()) == (1))));
}
static mut values_93: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [2, 3] });
pub unsafe fn test_95() {
    reset_3();
    let mut seen: i32 = {
        temporary!(__tmp_130: Tracked = ZeroInitialization::zero_init());
        temporary!(__tmp_129: Tracked = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_129,
                Tracked::constructor_1(
                    &raw mut __tmp_129,
                    (({
                        temporary!(__tmp_130, Tracked::constructor_1(&raw mut __tmp_130, 1));
                        id_of_11(LvalueRef::bind(&mut __tmp_130))
                    }) + (1))
                )
            );
            id_of_11(LvalueRef::bind(&mut __tmp_129))
        })
    };
    assert!((((seen) == (2)) && ((count_4()) == (2))));
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize]) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (1)))
    );
}
pub unsafe fn test_96(mut flag: bool) {
    reset_3();
    let mut both: bool = {
        temporary!(__tmp_131: Tracked = ZeroInitialization::zero_init());
        temporary!(__tmp_132: Tracked = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_131, Tracked::constructor_1(&raw mut __tmp_131, 1));
            id_of_11(LvalueRef::bind(&mut __tmp_131))
        }) == (1))
            && ((if flag {
                ({
                    temporary!(__tmp_132, Tracked::constructor_1(&raw mut __tmp_132, 2));
                    id_of_11(LvalueRef::bind(&mut __tmp_132))
                })
            } else {
                0
            }) == (2))
    };
    assert!(((both) && ((count_4()) == (2))));
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize]) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (1)))
    );
}
pub unsafe fn test_97() {
    reset_3();
    {
        object!(first, Tracked::constructor_1(1));
        temporary!(__tmp_133: Tracked = ZeroInitialization::zero_init());
        let bound: *const Tracked =
            temporary!(__tmp_133, Tracked::constructor_1(&raw mut __tmp_133, 2));
        object!(last, Tracked::constructor_1(3));
        assert!((((*bound).id) == (2)));
    }
    assert!(((count_4()) == (3)));
    assert!(
        (((((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize]) == (3))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (2)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(2) as usize])
                == (1)))
    );
}
pub static mut order_98: std::cell::LazyCell<[i32; 4]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 4] });
pub static mut next_99: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, DefaultConstructible, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
pub struct p8_extended_order_with_statics_Static {
    pub id: i32,
}
impl p8_extended_order_with_statics_Static {
    pub unsafe fn constructor_1(this: *mut Self, mut id: i32) {
        (&raw mut (*this).id).write(id);
    }
}
impl Destructible for p8_extended_order_with_statics_Static {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p8_extended_order_with_statics_Static);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut order_98))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut next_99)).postfix_inc()) as usize] =
            (*this).id;
        if (((*this).id) == (1)) {
            assert!(
                (((((*std::cell::LazyCell::force_mut(&mut *&raw mut next_99)) == (4))
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_98))
                        [(0) as usize])
                        == (4)))
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_98))
                        [(1) as usize])
                        == (3)))
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_98))
                        [(2) as usize])
                        == (2)))
            );
        }
    }
}
pub static mut first_100: std::cell::LazyCell<p8_extended_order_with_statics_Static> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: p8_extended_order_with_statics_Static = {
                let mut __v: p8_extended_order_with_statics_Static =
                    ZeroInitialization::zero_init();
                p8_extended_order_with_statics_Static::constructor_1(&raw mut __v, 1);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut first_100),
                ))
            });
            __static
        }
    });
static mut __tmp_134: std::cell::LazyCell<p8_extended_order_with_statics_Static> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: p8_extended_order_with_statics_Static = {
                let mut __v: p8_extended_order_with_statics_Static =
                    ZeroInitialization::zero_init();
                p8_extended_order_with_statics_Static::constructor_1(&raw mut __v, 2);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut __tmp_134),
                ))
            });
            __static
        }
    });
pub static mut bound_101: std::cell::LazyCell<*const p8_extended_order_with_statics_Static> =
    std::cell::LazyCell::new(|| unsafe {
        std::cell::LazyCell::force_mut(&mut *&raw mut __tmp_134)
    });
pub static mut last_102: std::cell::LazyCell<p8_extended_order_with_statics_Static> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: p8_extended_order_with_statics_Static = {
                let mut __v: p8_extended_order_with_statics_Static =
                    ZeroInitialization::zero_init();
                p8_extended_order_with_statics_Static::constructor_1(&raw mut __v, 3);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut last_102),
                ))
            });
            __static
        }
    });
pub unsafe fn bind_local_103() {
    assert!((((*(*std::cell::LazyCell::force_mut(&mut *&raw mut local_104))).id) == (4)));
}
pub unsafe fn test_105() {
    assert!(
        ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut first_100)).id) == (1))
            && (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut bound_101))).id) == (2)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut last_102)).id) == (3)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut next_99)) == (0)))
    );
    bind_local_103();
}
static mut __tmp_135: std::cell::LazyCell<p8_extended_order_with_statics_Static> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: p8_extended_order_with_statics_Static = {
                let mut __v: p8_extended_order_with_statics_Static =
                    ZeroInitialization::zero_init();
                p8_extended_order_with_statics_Static::constructor_1(&raw mut __v, 4);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut __tmp_135),
                ))
            });
            __static
        }
    });
static mut local_104: std::cell::LazyCell<*const p8_extended_order_with_statics_Static> =
    std::cell::LazyCell::new(|| unsafe {
        std::cell::LazyCell::force_mut(&mut *&raw mut __tmp_135)
    });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_14();
    test_15();
    test_16();
    test_18();
    test_19();
    test_20();
    test_22();
    test_25();
    test_26();
    test_29(true);
    test_30(true);
    test_31(false);
    test_32();
    test_33();
    test_34();
    test_35();
    test_36();
    test_38();
    test_40();
    test_41();
    test_42();
    test_43();
    test_44();
    test_45();
    test_46();
    test_47();
    test_48();
    test_49();
    test_50();
    test_51(false);
    test_52(true);
    test_53();
    test_54();
    test_57();
    test_60();
    test_61();
    test_62();
    test_64();
    test_65();
    test_66();
    test_67();
    test_68();
    test_69();
    test_70();
    test_71();
    test_72();
    test_74();
    test_75();
    test_76();
    test_77();
    test_80();
    test_81(true);
    test_82();
    test_83();
    test_85();
    test_86();
    test_87();
    test_88();
    test_90();
    test_91();
    test_94();
    test_95();
    test_96(true);
    test_97();
    test_105();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const destroyed_0);
    std::cell::LazyCell::force(&*&raw const destructions_1);
    std::cell::LazyCell::force(&*&raw const constructions_2);
    std::cell::LazyCell::force(&*&raw const alive_58);
    std::cell::LazyCell::force(&*&raw const seen_59);
    std::cell::LazyCell::force(&*&raw const order_98);
    std::cell::LazyCell::force(&*&raw const next_99);
    std::cell::LazyCell::force(&*&raw const first_100);
    std::cell::LazyCell::force(&*&raw const bound_101);
    std::cell::LazyCell::force(&*&raw const last_102);
}

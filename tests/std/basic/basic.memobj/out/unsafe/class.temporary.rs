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
    pub unsafe fn get(this: *const Self) -> i32 {
        return (*this).id;
    }
    pub unsafe fn bump(this: *mut Self) -> i32 {
        return (*(*this).id.prefix_inc());
    }
}
impl Destructible for Tracked {
    unsafe fn destroy(this: *mut Self) {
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
            operator_lt_5(_left, __rhs)
        })
    },
    addition = |__return, __lhs, __rhs| -> i32 {
        __return.write(
            ({
                let _left: *const Tracked = __lhs;
                operator_add_6(_left, __rhs)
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
    pub unsafe fn to_Tracked(this: *const Self, __return: *mut Tracked) {
        {
            let mut __tmp_0: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_0_dtor = None;
            {
                Tracked::constructor_1(&raw mut __tmp_0, (*this).id);
                __tmp_0_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_0, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            }
        };
        return;
    }
}
impl Destructible for Source {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut destructions_1)).postfix_inc())
                as usize] = -(*this).id;
    }
}
operators!(
    Source,
    is_less = |__lhs, __rhs| {
        {
            let mut __tmp_1: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_1_dtor = None;
            let mut __tmp_2: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_2_dtor = None;
            ({
                Source::to_Tracked(&raw const (*__lhs), &raw mut __tmp_1);
                __tmp_1_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_1, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                Source::to_Tracked(&raw const (*__rhs), &raw mut __tmp_2);
                __tmp_2_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_2, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                operator_lt_5(&mut __tmp_1, &mut __tmp_2)
            })
        }
    },
    addition = |__return, __lhs, __rhs| -> i32 {
        __return.write({
            let mut __tmp_3: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_3_dtor = None;
            let mut __tmp_4: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_4_dtor = None;
            ({
                Source::to_Tracked(&raw const (*__lhs), &raw mut __tmp_3);
                __tmp_3_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_3, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                Source::to_Tracked(&raw const (*__rhs), &raw mut __tmp_4);
                __tmp_4_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_4, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                operator_add_6(&mut __tmp_3, &mut __tmp_4)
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
    unsafe fn destroy(this: *mut Self) {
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
    #[destroy]
    pub inner: Plain,
    pub other: i32,
}
pub unsafe fn operator_lt_5(left: *const Tracked, right: *const Tracked) -> bool {
    return (((*left).id) < ((*right).id));
}
pub unsafe fn operator_add_6(left: *const Tracked, right: *const Tracked) -> i32 {
    return (((*left).id) + ((*right).id));
}
pub unsafe fn make_7(__return: *mut Tracked, mut id: i32) {
    {
        let mut __tmp_5: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_5_dtor = None;
        {
            Tracked::constructor_1(&raw mut __tmp_5, id);
            __tmp_5_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_5, |__p| unsafe {
                Destructible::destroy(__p)
            }));
        }
    };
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
pub unsafe fn plain_id_of_10(plain: *const Plain) -> i32 {
    return (*plain).id;
}
pub unsafe fn id_of_11(tracked: *const Tracked) -> i32 {
    return (*tracked).id;
}
pub unsafe fn identity_12(tracked: *const Tracked) -> *const Tracked {
    return tracked;
}
pub unsafe fn same_13(value: *const i32) -> *const i32 {
    return value;
}
pub unsafe fn test_14() {
    reset_3();
    let mut seen: i32 = {
        let mut __tmp_6: i32;
        (*({
            __tmp_6 = 5;
            same_13(&mut __tmp_6)
        }))
    };
    assert!(((seen) == (5)));
    {
        let mut __tmp_7: i32;
        seen = (*({
            __tmp_7 = (2.5_f64 as i32);
            same_13(&mut __tmp_7)
        }))
    };
    assert!(((seen) == (2)));
    let mut alive: bool = {
        let mut __tmp_8: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_8_dtor = None;
        (({
            Tracked::constructor_1(&raw mut __tmp_8, 1);
            __tmp_8_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_8, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            id_of_11(&mut __tmp_8)
        }) == (1))
            && ((count_4()) == (0))
    };
    assert!(alive);
    assert!(
        ((count_4()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1))
    );
    {
        object!(local, Tracked::constructor_1(7));
        {
            let mut __tmp_9: Tracked;
            let mut __tmp_9_dtor = None;
            alive = (({
                __tmp_9 = local.clone();
                __tmp_9_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_9, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                id_of_11(&mut __tmp_9)
            }) == (7))
                && ((count_4()) == (1))
        };
        assert!(
            ((alive) && ((count_4()) == (2)))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                    == (7))
        );
    }
}
pub unsafe fn test_15() {
    reset_3();
    let mut id: i32 = {
        let mut __tmp_10: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_11: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_11_dtor = None;
        let mut __tmp_10_dtor = None;
        (*{
            {
                Tracked::constructor_1(&raw mut __tmp_11, 1);
                __tmp_11_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_11, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_10_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_10, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            &mut __tmp_10
        })
        .id
    };
    assert!(((id) == (1)) && ((count_4()) == (1)));
    let mut alive: bool = {
        let mut __tmp_12: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_12_dtor = None;
        ((Tracked::get(
            &(*({
                make_7(&raw mut __tmp_12, 2);
                __tmp_12_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_12, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                &mut __tmp_12
            })),
        )) == (2))
            && ((count_4()) == (1))
    };
    assert!(alive);
    assert!(
        ((count_4()) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (2))
    );
    let mut bumped: i32 = {
        let mut __tmp_13: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_13_dtor = None;
        Tracked::bump(
            &mut (*({
                make_7(&raw mut __tmp_13, 3);
                __tmp_13_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_13, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                &mut __tmp_13
            })),
        )
    };
    assert!(
        (((bumped) == (4)) && ((count_4()) == (3)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(2) as usize])
                == (4))
    );
    let mut plain: i32 = {
        let mut __tmp_14: Plain;
        let mut __tmp_14_dtor = None;
        (*{
            __tmp_14 = Plain { id: 5 };
            __tmp_14_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_14, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            &mut __tmp_14
        })
        .id
    };
    assert!(
        (((plain) == (5)) && ((count_4()) == (4)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(3) as usize])
                == (5))
    );
    let mut inner: i32 = {
        let mut __tmp_15: Nested = ZeroInitialization::zero_init();
        let mut __tmp_15_dtor = None;
        (*{
            make_nested_9(&raw mut __tmp_15, 6);
            __tmp_15_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_15, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            &mut __tmp_15
        })
        .inner
        .id
    };
    assert!(
        (((inner) == (6)) && ((count_4()) == (5)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(4) as usize])
                == (6))
    );
}
pub unsafe fn test_16() {
    reset_3();
    let mut id: i32 = {
        let mut __tmp_16: [Tracked; 2] = ZeroInitialization::zero_init();
        let mut __tmp_17: [Tracked; 2] = ZeroInitialization::zero_init();
        let mut __tmp_18: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_18_dtor = None;
        let mut __tmp_19: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_19_dtor = None;
        let mut __tmp_17_dtor = None;
        let mut __tmp_16_dtor = None;
        (*{
            {
                {
                    {
                        Tracked::constructor_1(&raw mut __tmp_18, 1);
                        __tmp_18_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_18, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                    {
                        Tracked::constructor_1(&raw mut __tmp_19, 2);
                        __tmp_19_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_19, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                };
                __tmp_17_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_17, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_16_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_16, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            &mut __tmp_16
        })[(1) as usize]
            .id
    };
    assert!(((id) == (2)) && ((count_4()) == (2)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize]) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (1))
    );
    let mut alive: bool = {
        let mut __tmp_20: [Tracked; 2] = ZeroInitialization::zero_init();
        let mut __tmp_21: [Tracked; 2] = ZeroInitialization::zero_init();
        let mut __tmp_22: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_22_dtor = None;
        let mut __tmp_23: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_23_dtor = None;
        let mut __tmp_21_dtor = None;
        let mut __tmp_20_dtor = None;
        (((*((*({
            {
                {
                    {
                        Tracked::constructor_1(&raw mut __tmp_22, 3);
                        __tmp_22_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_22, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                    {
                        Tracked::constructor_1(&raw mut __tmp_23, 4);
                        __tmp_23_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_23, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                };
                __tmp_21_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_21, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_20_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_20, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            &mut __tmp_20
        }))
        .as_mut_ptr()
        .offset((1) as isize)))
        .id) == (4))
            && ((count_4()) == (2))
    };
    assert!((alive) && ((count_4()) == (4)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(2) as usize]) == (4))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(3) as usize])
                == (3))
    );
}
pub unsafe fn sum_of_17(list: ParameterObject<CxxInitializerList<Tracked>>) -> i32 {
    let list = (list.as_ptr() as *mut CxxInitializerList<Tracked>);
    let mut sum: i32 = 0;
    'loop_: for __begin1 in Iterator::new(
        CxxInitializerList::begin((list).bind_lvalue_const()),
        CxxInitializerList::end((list).bind_lvalue_const()),
    ) {
        let tracked: *const Tracked = &(*(*__begin1));
        sum += (*tracked).id;
    }
    return sum;
}
pub unsafe fn test_18() {
    reset_3();
    let mut alive: bool = {
        let mut __tmp_25: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_25_dtor = None;
        let mut __tmp_26: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_26_dtor = None;
        let mut __tmp_24: CxxInitializerList<Tracked>;
        (({
            __tmp_24 = CxxInitializerList::new({
                let mut __v: [Tracked; 2] = ZeroInitialization::zero_init();
                {
                    {
                        Tracked::constructor_1(&raw mut __tmp_25, 1);
                        __tmp_25_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_25, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                    {
                        Tracked::constructor_1(&raw mut __tmp_26, 2);
                        __tmp_26_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_26, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                };
                __v
            });
            sum_of_17(ParameterObject::bind(&mut __tmp_24))
        }) == (3))
            && ((count_4()) == (0))
    };
    assert!(alive);
    assert!(
        (((count_4()) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (2)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (1))
    );
}
pub unsafe fn test_19() {
    reset_3();
    assert!(((::std::mem::size_of::<Tracked>()) == (::std::mem::size_of::<Tracked>())));
    object!(declared, Tracked, |declared| {
        let mut __tmp_27: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_27_dtor = None;
        {
            make_7(&raw mut __tmp_27, 4);
            __tmp_27_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_27, |__p| unsafe {
                Destructible::destroy(__p)
            }));
        }
    });
    assert!(
        (((declared.id) == (4))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_2)) == (1)))
            && ((count_4()) == (0))
    );
}
pub unsafe fn test_20() {
    reset_3();
    {
        let mut __tmp_28: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_28_dtor = None;
        {
            Tracked::constructor_1(&raw mut __tmp_28, 1);
            __tmp_28_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_28, |__p| unsafe {
                Destructible::destroy(__p)
            }));
        }
    };
    assert!(((count_4()) == (1)));
    {
        let mut __tmp_29: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_29_dtor = None;
        {
            make_7(&raw mut __tmp_29, 2);
            __tmp_29_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_29, |__p| unsafe {
                Destructible::destroy(__p)
            }));
        }
    };
    assert!(((count_4()) == (2)));
    {
        let mut __tmp_30: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_30_dtor = None;
        &({
            make_7(&raw mut __tmp_30, 3);
            __tmp_30_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_30, |__p| unsafe {
                Destructible::destroy(__p)
            }));
        })
    };
    assert!(
        ((count_4()) == (3))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(2) as usize])
                == (3))
    );
    {
        let mut __tmp_31: Plain;
        let mut __tmp_31_dtor = None;
        {
            __tmp_31 = Plain { id: 4 };
            __tmp_31_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_31, |__p| unsafe {
                Destructible::destroy(__p)
            }));
        }
    };
    assert!(
        ((count_4()) == (4))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(3) as usize])
                == (4))
    );
    {
        let mut __tmp_32: Plain = ZeroInitialization::zero_init();
        let mut __tmp_32_dtor = None;
        {
            make_plain_8(&raw mut __tmp_32, 5);
            __tmp_32_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_32, |__p| unsafe {
                Destructible::destroy(__p)
            }));
        }
    };
    assert!(
        ((count_4()) == (5))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(4) as usize])
                == (5))
    );
}
pub unsafe fn by_value_21(tracked: ParameterObject<Tracked>) -> i32 {
    let tracked = (tracked.as_ptr() as *mut Tracked);
    return (*tracked).id;
}
pub unsafe fn test_22() {
    reset_3();
    {
        object!(first, Tracked, |first| {
            let mut __tmp_33: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_33_dtor = None;
            {
                Tracked::constructor_1(&raw mut __tmp_33, 1);
                __tmp_33_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_33, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            }
        });
        object!(second, Tracked, |second| {
            let mut __tmp_34: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_34_dtor = None;
            {
                make_7(&raw mut __tmp_34, 2);
                __tmp_34_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_34, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            }
        });
        object!(converted, Tracked::constructor_1(4));
        assert!((((count_4()) == (0)) && ((first.id) == (1))) && ((second.id) == (2)));
        assert!(((converted.id) == (4)));
    }
    assert!(((count_4()) == (3)));
    reset_3();
    let mut id: i32 = {
        let mut __tmp_35: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_36: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_36_dtor = None;
        let mut __tmp_35_dtor = None;
        ({
            {
                Tracked::constructor_1(&raw mut __tmp_36, 3);
                __tmp_36_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_36, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_35_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_35, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            by_value_21(ParameterObject::bind(&mut __tmp_35))
        })
    };
    assert!(((id) == (3)) && ((count_4()) == (1)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone, VaArg, CppRecord, DefaultInitializable, Memberwise, CopyConstructible, Swappable,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, Pointer<Const<libc::c_char >>)]
pub struct p4_pointer_into_argument_temporary_Text {
    pub chars: Vec<libc::c_char>,
}
impl p4_pointer_into_argument_temporary_Text {
    pub unsafe fn constructor_1(this: *mut Self, chars: Pointer<Const<libc::c_char>>) {
        let mut chars = (chars.as_ptr() as *const libc::c_char);
        (&raw mut (*this).chars).write(
            std::slice::from_raw_parts(
                chars,
                (0..).take_while(|&i| *chars.add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
    }
    pub unsafe fn data(this: *const Self) -> *const libc::c_char {
        return (*this).chars.as_ptr();
    }
}
pub unsafe fn data_of_23(
    text: *const p4_pointer_into_argument_temporary_Text,
) -> *const libc::c_char {
    return p4_pointer_into_argument_temporary_Text::data(&raw const (*text));
}
pub unsafe fn make_24(__return: *mut p4_pointer_into_argument_temporary_Text) {
    {
        let mut __tmp_37: p4_pointer_into_argument_temporary_Text = ZeroInitialization::zero_init();
        {
            p4_pointer_into_argument_temporary_Text::constructor_1(
                &raw mut __tmp_37,
                Pointer::bind(c"hello".as_ptr()),
            );
        }
    };
    return;
}
pub unsafe fn test_25() {
    let mut first: libc::c_char = {
        let mut __tmp_38: p4_pointer_into_argument_temporary_Text = ZeroInitialization::zero_init();
        (*({
            make_24(&raw mut __tmp_38);
            data_of_23(&mut __tmp_38)
        }))
    };
    assert!(((first as i32) == (('h' as libc::c_char) as i32)));
}
pub unsafe fn test_26() {
    reset_3();
    let mut alive: bool = {
        let mut __tmp_39: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_40: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_40_dtor = None;
        let mut __tmp_39_dtor = None;
        (({
            {
                Tracked::constructor_1(&raw mut __tmp_40, 1);
                __tmp_40_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_40, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_39_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_39, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            id_of_11(&mut __tmp_39)
        }) == (1))
            && ((count_4()) == (0))
    };
    assert!(alive);
    assert!(
        ((count_4()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1))
    );
    let mut sum: i32 = {
        let mut __tmp_41: Plain;
        let mut __tmp_41_dtor = None;
        let mut __tmp_42: Plain = ZeroInitialization::zero_init();
        let mut __tmp_42_dtor = None;
        (({
            __tmp_41 = Plain { id: 2 };
            __tmp_41_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_41, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            plain_id_of_10(&mut __tmp_41)
        }) + ({
            make_plain_8(&raw mut __tmp_42, 3);
            __tmp_42_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_42, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            plain_id_of_10(&mut __tmp_42)
        }))
    };
    assert!(((sum) == (5)) && ((count_4()) == (3)));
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
    pub unsafe fn data(this: *const Self) -> *const libc::c_char {
        return (*this).chars.as_ptr();
    }
}
impl Destructible for p4_pointer_into_conditional_temporary_Text {
    unsafe fn destroy(this: *mut Self) {
        (*this).chars[(0) as usize] = (0 as libc::c_char);
    }
}
pub unsafe fn data_of_27(
    text: *const p4_pointer_into_conditional_temporary_Text,
) -> *const libc::c_char {
    return p4_pointer_into_conditional_temporary_Text::data(&raw const (*text));
}
pub unsafe fn make_28(
    __return: *mut p4_pointer_into_conditional_temporary_Text,
    mut first: libc::c_char,
) {
    {
        let mut __tmp_43: p4_pointer_into_conditional_temporary_Text =
            ZeroInitialization::zero_init();
        let mut __tmp_43_dtor = None;
        {
            p4_pointer_into_conditional_temporary_Text::constructor_1(&raw mut __tmp_43, first);
            __tmp_43_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_43, |__p| unsafe {
                Destructible::destroy(__p)
            }));
        }
    };
    return;
}
pub unsafe fn test_29(mut flag: bool) {
    let mut other: *const libc::c_char = c"x".as_ptr();
    let mut first: libc::c_char = {
        let mut __tmp_44: p4_pointer_into_conditional_temporary_Text =
            ZeroInitialization::zero_init();
        let mut __tmp_44_dtor = None;
        (*(if flag {
            ({
                make_28(&raw mut __tmp_44, ('h' as libc::c_char));
                __tmp_44_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_44, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                data_of_27(&mut __tmp_44)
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
        let mut __tmp_45: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_46: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_46_dtor = None;
        let mut __tmp_45_dtor = None;
        ((if flag {
            ({
                {
                    Tracked::constructor_1(&raw mut __tmp_46, 1);
                    __tmp_46_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_46, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_45_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_45, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                id_of_11(&mut __tmp_45)
            })
        } else {
            0
        }) == (1))
            && ((count_4()) == (0))
    };
    assert!(alive);
    assert!(
        ((count_4()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1))
    );
}
pub unsafe fn test_31(mut flag: bool) {
    reset_3();
    let mut taken: bool = {
        let mut __tmp_47: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_48: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_48_dtor = None;
        let mut __tmp_47_dtor = None;
        (flag)
            && (({
                {
                    Tracked::constructor_1(&raw mut __tmp_48, 1);
                    __tmp_48_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_48, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_47_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_47, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                id_of_11(&mut __tmp_47)
            }) == (1))
    };
    assert!((!(taken)) && ((count_4()) == (0)));
    let mut seen: i32 = {
        let mut __tmp_49: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_50: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_50_dtor = None;
        let mut __tmp_49_dtor = None;
        let mut __tmp_51: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_52: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_52_dtor = None;
        let mut __tmp_51_dtor = None;
        if flag {
            ({
                {
                    Tracked::constructor_1(&raw mut __tmp_50, 2);
                    __tmp_50_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_50, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_49_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_49, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                id_of_11(&mut __tmp_49)
            })
        } else {
            ({
                {
                    Tracked::constructor_1(&raw mut __tmp_52, 3);
                    __tmp_52_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_52, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_51_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_51, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                id_of_11(&mut __tmp_51)
            })
        }
    };
    assert!(
        (((seen) == (3)) && ((count_4()) == (1)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (3))
    );
    let mut skipped: bool = {
        let mut __tmp_53: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_54: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_54_dtor = None;
        let mut __tmp_53_dtor = None;
        (!(flag))
            || (({
                {
                    Tracked::constructor_1(&raw mut __tmp_54, 4);
                    __tmp_54_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_54, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_53_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_53, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                id_of_11(&mut __tmp_53)
            }) == (4))
    };
    assert!(
        ((skipped) && ((count_4()) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_2)) == (1))
    );
}
pub unsafe fn test_32() {
    reset_3();
    let mut seen: i32 = {
        let mut __tmp_55: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_56: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_56_dtor = None;
        let mut __tmp_55_dtor = None;
        {
            &({
                {
                    Tracked::constructor_1(&raw mut __tmp_56, 1);
                    __tmp_56_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_56, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_55_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_55, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                id_of_11(&mut __tmp_55)
            });
            count_4()
        }
    };
    assert!(((seen) == (0)) && ((count_4()) == (1)));
}
pub unsafe fn test_33() {
    reset_3();
    let mut iterations: i32 = 0;
    'loop_: while {
        let mut __tmp_57: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_58: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_58_dtor = None;
        let mut __tmp_57_dtor = None;
        (({
            {
                Tracked::constructor_1(&raw mut __tmp_58, iterations);
                __tmp_58_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_58, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_57_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_57, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            id_of_11(&mut __tmp_57)
        }) < (3))
    } {
        assert!(((count_4()) == ((iterations) + (1))));
        iterations.prefix_inc();
    }
    assert!(((iterations) == (3)) && ((count_4()) == (4)));
}
pub unsafe fn test_34() {
    reset_3();
    let mut id: i32 = {
        let mut __tmp_59: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_60: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_60_dtor = None;
        let mut __tmp_59_dtor = None;
        ({
            {
                Tracked::constructor_1(&raw mut __tmp_60, 1);
                __tmp_60_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_60, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_59_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_59, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            id_of_11(&mut __tmp_59)
        })
    };
    let mut seen: i32 = count_4();
    assert!(((id) == (1)) && ((seen) == (1)));
}
pub unsafe fn test_35() {
    reset_3();
    if {
        let mut __tmp_61: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_62: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_62_dtor = None;
        let mut __tmp_61_dtor = None;
        (({
            {
                Tracked::constructor_1(&raw mut __tmp_62, 1);
                __tmp_62_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_62, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_61_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_61, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            id_of_11(&mut __tmp_61)
        }) == (1))
    } {
        assert!(((count_4()) == (1)));
    } else {
        assert!(false);
    }
}
pub unsafe fn test_36() {
    reset_3();
    {
        let mut i: i32 = {
            let mut __tmp_63: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_64: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_64_dtor = None;
            let mut __tmp_63_dtor = None;
            ({
                {
                    Tracked::constructor_1(&raw mut __tmp_64, 0);
                    __tmp_64_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_64, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_63_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_63, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                id_of_11(&mut __tmp_63)
            })
        };
        'loop_: while {
            let mut __tmp_65: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_66: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_66_dtor = None;
            let mut __tmp_65_dtor = None;
            ((i) < ({
                {
                    Tracked::constructor_1(&raw mut __tmp_66, 2);
                    __tmp_66_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_66, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_65_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_65, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                id_of_11(&mut __tmp_65)
            }))
        } {
            'for_body: {
                assert!(((count_4()) == (((2) * (i)) + (2))));
            }
            {
                let mut __tmp_67: Tracked = ZeroInitialization::zero_init();
                let mut __tmp_68: Tracked = ZeroInitialization::zero_init();
                let mut __tmp_68_dtor = None;
                let mut __tmp_67_dtor = None;
                i += ({
                    {
                        Tracked::constructor_1(&raw mut __tmp_68, 1);
                        __tmp_68_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_68, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                    __tmp_67_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_67, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                    id_of_11(&mut __tmp_67)
                })
            };
        }
    }
    assert!(((count_4()) == (6)));
}
pub unsafe fn alive_in_return_37() -> bool {
    return {
        let mut __tmp_69: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_70: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_70_dtor = None;
        let mut __tmp_69_dtor = None;
        (({
            {
                Tracked::constructor_1(&raw mut __tmp_70, 1);
                __tmp_70_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_70, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_69_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_69, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            id_of_11(&mut __tmp_69)
        }) == (1))
            && ((count_4()) == (0))
    };
}
pub unsafe fn test_38() {
    reset_3();
    assert!(alive_in_return_37());
    assert!(((count_4()) == (1)));
}
pub unsafe fn seen_by_39(tracked: *const Tracked) -> i32 {
    return count_4();
}
pub unsafe fn test_40() {
    reset_3();
    let mut alive: bool = {
        let mut __tmp_71: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_72: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_72_dtor = None;
        let mut __tmp_71_dtor = None;
        (({
            {
                Tracked::constructor_1(&raw mut __tmp_72, 1);
                __tmp_72_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_72, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_71_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_71, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            seen_by_39(&mut __tmp_71)
        }) == (0))
            && ((count_4()) == (0))
    };
    assert!(alive);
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
                    let mut __tmp_73: Tracked = ZeroInitialization::zero_init();
                    let mut __tmp_74: Tracked = ZeroInitialization::zero_init();
                    let mut __tmp_74_dtor = None;
                    let mut __tmp_73_dtor = None;
                    ({
                        {
                            Tracked::constructor_1(&raw mut __tmp_74, 1);
                            __tmp_74_dtor =
                                Some(std::mem::DropGuard::new(&raw mut __tmp_74, |__p| unsafe {
                                    Destructible::destroy(__p)
                                }));
                        };
                        __tmp_73_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_73, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                        id_of_11(&mut __tmp_73)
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
    assert!(((wrapper.id) == (1)) && ((wrapper.seen) == (1)));
}
pub unsafe fn test_42() {
    reset_3();
    switch!(match {
        let mut __tmp_75: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_76: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_76_dtor = None;
        let mut __tmp_75_dtor = None;
        ({
            {
                Tracked::constructor_1(&raw mut __tmp_76, 1);
                __tmp_76_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_76, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_75_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_75, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            id_of_11(&mut __tmp_75)
        })
    } {
        __v if __v == 1 => {
            assert!(((count_4()) == (1)));
            break;
        }
        _ => {
            assert!(false);
        }
    });
    {
        let mut id: i32 = {
            let mut __tmp_77: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_78: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_78_dtor = None;
            let mut __tmp_77_dtor = None;
            ({
                {
                    Tracked::constructor_1(&raw mut __tmp_78, 2);
                    __tmp_78_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_78, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_77_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_77, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                id_of_11(&mut __tmp_77)
            })
        };
        if (id != 0) {
            assert!(((id) == (2)) && ((count_4()) == (2)));
        }
    }
    {
        let mut id: i32 = {
            let mut __tmp_79: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_80: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_80_dtor = None;
            let mut __tmp_79_dtor = None;
            ({
                {
                    Tracked::constructor_1(&raw mut __tmp_80, 3);
                    __tmp_80_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_80, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_79_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_79, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                id_of_11(&mut __tmp_79)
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
            let mut __tmp_81: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_82: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_82_dtor = None;
            let mut __tmp_81_dtor = None;
            (({
                {
                    Tracked::constructor_1(&raw mut __tmp_82, iterations);
                    __tmp_82_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_82, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_81_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_81, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                id_of_11(&mut __tmp_81)
            }) < (2))
        })
    {
        __do_while = false;
        iterations.prefix_inc();
    }
    assert!(((iterations) == (2)) && ((count_4()) == (5)));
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
                let mut __tmp_83: Tracked = ZeroInitialization::zero_init();
                let mut __tmp_84: Tracked = ZeroInitialization::zero_init();
                let mut __tmp_84_dtor = None;
                let mut __tmp_83_dtor = None;
                (({
                    {
                        Tracked::constructor_1(&raw mut __tmp_84, round);
                        __tmp_84_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_84, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                    __tmp_83_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_83, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                    id_of_11(&mut __tmp_83)
                }) == (round))
                    && ((count_4()) == (round))
            };
            assert!(alive);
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
        let mut __tmp_85: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_86: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_86_dtor = None;
        let mut __tmp_85_dtor = None;
        [
            ({
                {
                    Tracked::constructor_1(&raw mut __tmp_86, 1);
                    __tmp_86_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_86, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_85_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_85, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                id_of_11(&mut __tmp_85)
            }),
            count_4(),
        ]
    };
    assert!(
        (((values[(0) as usize]) == (1)) && ((values[(1) as usize]) == (0)))
            && ((count_4()) == (1))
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
                    let mut __tmp_87: Tracked = ZeroInitialization::zero_init();
                    let mut __tmp_88: Tracked = ZeroInitialization::zero_init();
                    let mut __tmp_88_dtor = None;
                    let mut __tmp_87_dtor = None;
                    ({
                        {
                            Tracked::constructor_1(&raw mut __tmp_88, 1);
                            __tmp_88_dtor =
                                Some(std::mem::DropGuard::new(&raw mut __tmp_88, |__p| unsafe {
                                    Destructible::destroy(__p)
                                }));
                        };
                        __tmp_87_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_87, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                        id_of_11(&mut __tmp_87)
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
    assert!((((defaults.id) == (1)) && ((defaults.seen) == (1))) && ((count_4()) == (1)));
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
            let mut __tmp_89: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_90: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_90_dtor = None;
            let mut __tmp_89_dtor = None;
            p4_array_initializer_default_arguments_Element::constructor_1(
                this,
                LvalueRef::bind({
                    {
                        Tracked::constructor_1(&raw mut __tmp_90, 1);
                        __tmp_90_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_90, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                    __tmp_89_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_89, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                    &mut __tmp_89
                }),
            )
        };
    }
}
pub unsafe fn test_46() {
    reset_3();
    let mut elements: [p4_array_initializer_default_arguments_Element; 2] =
        ZeroInitialization::zero_init();
    {
        let mut __tmp_91: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_92: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_92_dtor = None;
        let mut __tmp_91_dtor = None;
        let mut __tmp_93: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_94: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_94_dtor = None;
        let mut __tmp_93_dtor = None;
        {
            p4_array_initializer_default_arguments_Element::constructor_1(
                &raw mut (*&raw mut elements)[0],
                LvalueRef::bind({
                    {
                        Tracked::constructor_1(&raw mut __tmp_92, 1);
                        __tmp_92_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_92, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                    __tmp_91_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_91, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                    &mut __tmp_91
                }),
            );
            p4_array_initializer_default_arguments_Element::constructor_1(
                &raw mut (*&raw mut elements)[1],
                LvalueRef::bind({
                    {
                        Tracked::constructor_1(&raw mut __tmp_94, 1);
                        __tmp_94_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_94, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                    __tmp_93_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_93, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                    &mut __tmp_93
                }),
            );
        }
    };
    assert!(
        (((elements[(0) as usize].seen) == (0)) && ((elements[(1) as usize].seen) == (0)))
            && ((count_4()) == (2))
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
    object!(direct, p4_constructor_argument_Wrapper, |direct| {
        let mut __tmp_95: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_96: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_96_dtor = None;
        let mut __tmp_95_dtor = None;
        p4_constructor_argument_Wrapper::constructor_1(
            direct,
            LvalueRef::bind({
                {
                    Tracked::constructor_1(&raw mut __tmp_96, 1);
                    __tmp_96_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_96, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_95_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_95, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                &mut __tmp_95
            }),
        )
    });
    assert!((((direct.id) == (1)) && ((direct.seen) == (0))) && ((count_4()) == (1)));
    object!(copied, p4_constructor_argument_Wrapper, |copied| {
        let mut __tmp_97: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_98: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_98_dtor = None;
        let mut __tmp_97_dtor = None;
        p4_constructor_argument_Wrapper::constructor_1(
            copied,
            LvalueRef::bind({
                {
                    Tracked::constructor_1(&raw mut __tmp_98, 2);
                    __tmp_98_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_98, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_97_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_97, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                &mut __tmp_97
            }),
        )
    });
    assert!((((copied.id) == (2)) && ((copied.seen) == (1))) && ((count_4()) == (2)));
}
pub unsafe fn test_48() {
    reset_3();
    let mut run: FnPtr<fn() -> bool> = FnPtr::<fn() -> bool>::new(|| -> bool {
        unsafe {
            return {
                let mut __tmp_99: Tracked = ZeroInitialization::zero_init();
                let mut __tmp_100: Tracked = ZeroInitialization::zero_init();
                let mut __tmp_100_dtor = None;
                let mut __tmp_99_dtor = None;
                (({
                    {
                        Tracked::constructor_1(&raw mut __tmp_100, 1);
                        __tmp_100_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_100, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                    __tmp_99_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_99, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                    id_of_11(&mut __tmp_99)
                }) == (1))
                    && ((count_4()) == (0))
            };
        }
    });
    let mut inner: bool = (run.call()) && ((count_4()) == (1));
    assert!(inner);
}
pub unsafe fn test_49() {
    reset_3();
    let mut id: FnPtr<fn(*const Tracked) -> i32> =
        FnPtr::<fn(*const Tracked) -> i32>::new(|tracked: *const Tracked| -> i32 {
            unsafe {
                return (*tracked).id;
            }
        });
    let mut alive: bool = {
        let mut __tmp_101: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_102: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_102_dtor = None;
        let mut __tmp_101_dtor = None;
        (({
            {
                Tracked::constructor_1(&raw mut __tmp_102, 1);
                __tmp_102_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_102, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_101_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_101, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            id.call(&mut __tmp_101)
        }) == (1))
            && ((count_4()) == (0))
    };
    assert!(alive);
    assert!(((count_4()) == (1)));
}
pub unsafe fn test_50() {
    reset_3();
    let mut sum: i32 = {
        let mut __tmp_103: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_104: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_104_dtor = None;
        let mut __tmp_103_dtor = None;
        let mut __tmp_105: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_106: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_106_dtor = None;
        let mut __tmp_105_dtor = None;
        ({
            {
                Tracked::constructor_1(&raw mut __tmp_104, 1);
                __tmp_104_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_104, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_103_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_103, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            {
                Tracked::constructor_1(&raw mut __tmp_106, 2);
                __tmp_106_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_106, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_105_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_105, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            operator_add_6(&mut __tmp_103, &mut __tmp_105)
        })
    };
    assert!(((sum) == (3)) && ((count_4()) == (2)));
    reset_3();
    let mut alive: bool = {
        let mut __tmp_108: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_109: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_109_dtor = None;
        let mut __tmp_108_dtor = None;
        let mut __tmp_111: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_112: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_112_dtor = None;
        let mut __tmp_111_dtor = None;
        (((*match (
            ({
                {
                    Tracked::constructor_1(&raw mut __tmp_109, 1);
                    __tmp_109_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_109, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_108_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_108, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                &mut __tmp_108
            } as *const Tracked),
            ({
                {
                    Tracked::constructor_1(&raw mut __tmp_112, 2);
                    __tmp_112_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_112, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_111_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_111, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                &mut __tmp_111
            } as *const Tracked),
        ) {
            (__tmp_107, __tmp_110) => {
                let __a: *const _ = __tmp_107;
                let __b: *const _ = __tmp_110;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            }
        })
        .id) == (2))
            && ((count_4()) == (0))
    };
    assert!(alive);
    assert!(((count_4()) == (2)));
    reset_3();
    {
        object!(values, CxxVector<Tracked>, |values| {
            DefaultConstructible::default_constructor((values))
        });
        CxxVector::reserve((&mut values).bind_lvalue(), 1_usize);
        {
            let mut __tmp_113: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_114: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_114_dtor = None;
            let mut __tmp_113_dtor = None;
            CxxVector::push_back_rvalue(
                (&mut values).bind_lvalue(),
                ({
                    {
                        Tracked::constructor_1(&raw mut __tmp_114, 3);
                        __tmp_114_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_114, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                    __tmp_113_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_113, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                    &mut __tmp_113
                })
                .bind_rvalue(),
            )
        };
        assert!(
            ((count_4()) == (1))
                && (((*CxxVector::element((&mut values).bind_lvalue(), 0_usize)).id) == (3))
        );
        object!(numbers, CxxVector<i32>, |numbers| {
            DefaultConstructible::default_constructor((numbers))
        });
        {
            let mut __tmp_115: i32;
            CxxVector::push_back_rvalue(
                (&mut numbers).bind_lvalue(),
                ({
                    __tmp_115 = 5;
                    &mut __tmp_115
                })
                .bind_rvalue(),
            )
        };
        assert!(((*CxxVector::element((&mut numbers).bind_lvalue(), 0_usize)) == (5)));
    }
    assert!(((count_4()) == (2)));
}
pub unsafe fn test_51(mut flag: bool) {
    reset_3();
    let mut late: bool = {
        let mut __tmp_116: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_117: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_117_dtor = None;
        let mut __tmp_116_dtor = None;
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_2)) == (0))
            && (({
                {
                    Tracked::constructor_1(&raw mut __tmp_117, 1);
                    __tmp_117_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_117, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_116_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_116, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                id_of_11(&mut __tmp_116)
            }) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_2)) == (1))
    };
    assert!(late);
    let mut seen: i32 = {
        let mut __tmp_118: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_119: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_119_dtor = None;
        let mut __tmp_118_dtor = None;
        if flag {
            ({
                {
                    Tracked::constructor_1(&raw mut __tmp_119, 2);
                    __tmp_119_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_119, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_118_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_118, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                id_of_11(&mut __tmp_118)
            })
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_2))
        }
    };
    assert!(
        (((seen) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_2)) == (1)))
            && ((count_4()) == (1))
    );
}
pub unsafe fn test_52(mut flag: bool) {
    reset_3();
    let mut id: i32 = {
        let mut __tmp_120: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_121: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_121_dtor = None;
        let mut __tmp_122: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_122_dtor = None;
        let mut __tmp_120_dtor = None;
        (*{
            if flag {
                {
                    make_7(&raw mut __tmp_121, 1);
                    __tmp_121_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_121, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
            } else {
                {
                    make_7(&raw mut __tmp_122, 2);
                    __tmp_122_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_122, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
            };
            __tmp_120_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_120, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            &mut __tmp_120
        })
        .id
    };
    assert!(
        (((id) == (1)) && ((count_4()) == (1)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1))
    );
    let mut plain: i32 = {
        let mut __tmp_123: Plain = ZeroInitialization::zero_init();
        let mut __tmp_124: Plain = ZeroInitialization::zero_init();
        let mut __tmp_124_dtor = None;
        let mut __tmp_123_dtor = None;
        (*{
            if flag {
                {
                    make_plain_8(&raw mut __tmp_124, 3);
                    __tmp_124_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_124, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
            } else {
                (&raw mut __tmp_123).write(Plain { id: 4 });
            };
            __tmp_123_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_123, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            &mut __tmp_123
        })
        .id
    };
    assert!(
        (((plain) == (3)) && ((count_4()) == (2)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (3))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_member_function_and_pointer_arguments_Receiver {}
impl p4_member_function_and_pointer_arguments_Receiver {
    pub unsafe fn id_of(this: *const Self, tracked: *const Tracked) -> i32 {
        return (*tracked).id;
    }
}
pub unsafe fn test_53() {
    reset_3();
    let mut receiver: p4_member_function_and_pointer_arguments_Receiver =
        <p4_member_function_and_pointer_arguments_Receiver>::default();
    let mut alive: bool = {
        let mut __tmp_125: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_126: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_126_dtor = None;
        let mut __tmp_125_dtor = None;
        (({
            {
                Tracked::constructor_1(&raw mut __tmp_126, 1);
                __tmp_126_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_126, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_125_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_125, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            p4_member_function_and_pointer_arguments_Receiver::id_of(
                &raw const receiver,
                &mut __tmp_125,
            )
        }) == (1))
            && ((count_4()) == (0))
    };
    assert!((alive) && ((count_4()) == (1)));
    let mut pointer: Option<unsafe fn(*const Tracked) -> i32> = Some(id_of_11);
    {
        let mut __tmp_127: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_128: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_128_dtor = None;
        let mut __tmp_127_dtor = None;
        alive = (({
            {
                Tracked::constructor_1(&raw mut __tmp_128, 2);
                __tmp_128_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_128, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_127_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_127, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            (pointer).unwrap()(&mut __tmp_127)
        }) == (2))
            && ((count_4()) == (1))
    };
    assert!((alive) && ((count_4()) == (2)));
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
            let mut __tmp_129: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_130: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_130_dtor = None;
            let mut __tmp_129_dtor = None;
            p4_new_expression_argument_Wrapper::constructor_1(
                __p,
                LvalueRef::bind({
                    {
                        Tracked::constructor_1(&raw mut __tmp_130, 1);
                        __tmp_130_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_130, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                    __tmp_129_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_129, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                    &mut __tmp_129
                }),
            )
        };
        __p
    };
    assert!((((*wrapper).seen) == (0)) && ((count_4()) == (1)));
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
    assert!((once_55()) && ((count_4()) == (1)));
    assert!(
        ((once_55()) && ((count_4()) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_2)) == (1))
    );
}
static mut alive_56: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __tmp_131: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_132: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_132_dtor = None;
        let mut __tmp_131_dtor = None;
        (({
            {
                Tracked::constructor_1(&raw mut __tmp_132, 1);
                __tmp_132_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_132, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_131_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_131, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            id_of_11(&mut __tmp_131)
        }) == (1))
            && ((count_4()) == (0))
    }
});
pub static mut alive_58: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __tmp_133: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_134: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_134_dtor = None;
        let mut __tmp_133_dtor = None;
        (({
            {
                Tracked::constructor_1(&raw mut __tmp_134, 1);
                __tmp_134_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_134, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_133_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_133, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            id_of_11(&mut __tmp_133)
        }) == (1))
            && ((count_4()) == (0))
    }
});
pub static mut seen_59: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { count_4() });
pub unsafe fn test_60() {
    assert!(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut alive_58))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut seen_59)) == (1))
    );
}
pub unsafe fn test_61() {
    reset_3();
    let mut alive: bool = {
        let mut __tmp_135: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_136: Source;
        let mut __tmp_136_dtor = None;
        let mut __tmp_135_dtor = None;
        (({
            Source::to_Tracked(
                &(*({
                    __tmp_136 = Source { id: 1 };
                    __tmp_136_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_136, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                    &mut __tmp_136
                })),
                &raw mut __tmp_135,
            );
            __tmp_135_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_135, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            id_of_11(&mut __tmp_135)
        }) == (1))
            && ((count_4()) == (0))
    };
    assert!((alive) && ((count_4()) == (2)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize]) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (-1_i32))
    );
    {
        let mut __tmp_137: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_137_dtor = None;
        alive = (({
            Tracked::constructor_1(&raw mut __tmp_137, 2);
            __tmp_137_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_137, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            id_of_11(&mut __tmp_137)
        }) == (2))
            && ((count_4()) == (2))
    };
    assert!(
        ((alive) && ((count_4()) == (3)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(2) as usize])
                == (2))
    );
}
pub unsafe fn test_62() {
    reset_3();
    object!(target, Tracked::constructor_1(0));
    {
        let mut __tmp_138: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_138_dtor = None;
        ({
            make_7(&raw mut __tmp_138, 1);
            __tmp_138_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_138, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            assign!(target = __tmp_138)
        })
    };
    assert!(
        (((target.id) == (1)) && ((count_4()) == (1)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1))
    );
    {
        let mut __tmp_139: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_139_dtor = None;
        ({
            Tracked::constructor_1(&raw mut __tmp_139, 2);
            __tmp_139_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_139, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            assign!(target = __tmp_139)
        })
    };
    assert!(
        (((target.id) == (2)) && ((count_4()) == (2)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (2))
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
        let mut __tmp_140: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_141: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_141_dtor = None;
        let mut __tmp_140_dtor = None;
        {
            let mut __v: p4_return_order_Snapshot = ZeroInitialization::zero_init();
            p4_return_order_Snapshot::constructor_1(
                &raw mut __v,
                LvalueRef::bind({
                    {
                        Tracked::constructor_1(&raw mut __tmp_141, 2);
                        __tmp_141_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_141, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                    __tmp_140_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_140, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                    &mut __tmp_140
                }),
            );
            __v
        }
    };
}
pub unsafe fn test_64() {
    reset_3();
    let mut snapshot: p4_return_order_Snapshot = build_63();
    assert!(((snapshot.seen) == (0)) && ((count_4()) == (2)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize]) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (1))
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
    #[destroy]
    pub tracked: Tracked,
}
impl p4_contextual_conversion_Truthy {
    pub unsafe fn to_bool(this: *const Self) -> bool {
        return ((count_4()) == (0));
    }
}
pub unsafe fn test_65() {
    reset_3();
    if {
        let mut __tmp_142: p4_contextual_conversion_Truthy = ZeroInitialization::zero_init();
        let mut __tmp_143: p4_contextual_conversion_Truthy = ZeroInitialization::zero_init();
        let mut __tmp_144: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_144_dtor = None;
        let mut __tmp_143_dtor = None;
        let mut __tmp_142_dtor = None;
        p4_contextual_conversion_Truthy::to_bool(
            &(*({
                {
                    {
                        {
                            Tracked::constructor_1(&raw mut __tmp_144, 1);
                            __tmp_144_dtor =
                                Some(std::mem::DropGuard::new(&raw mut __tmp_144, |__p| unsafe {
                                    Destructible::destroy(__p)
                                }));
                        };
                    };
                    __tmp_143_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_143, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_142_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_142, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                &mut __tmp_142
            })),
        )
    } {
        assert!(((count_4()) == (1)));
    } else {
        assert!(false);
    }
}
pub unsafe fn test_66() {
    reset_3();
    let mut id: i32 = {
        let mut __tmp_145: FnPtr<fn() -> i32>;
        (*{
            __tmp_145 = lambda!(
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
            );
            &mut __tmp_145
        })
        .call()
    };
    assert!(((id) == (1)) && ((count_4()) == (1)));
    let mut alive: bool = {
        let mut __tmp_146: FnPtr<fn() -> bool>;
        ((*{
            __tmp_146 = lambda!(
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
            );
            &mut __tmp_146
        })
        .call())
            && ((count_4()) == (1))
    };
    assert!(
        ((alive) && ((count_4()) == (2)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (2))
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
            let mut __tmp_147: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_148: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_148_dtor = None;
            let mut __tmp_147_dtor = None;
            p5_default_argument_of_array_element_Element::constructor_1(
                this,
                LvalueRef::bind({
                    {
                        Tracked::constructor_1(&raw mut __tmp_148, 1);
                        __tmp_148_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_148, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                    __tmp_147_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_147, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                    &mut __tmp_147
                }),
            )
        };
    }
}
pub unsafe fn test_67() {
    reset_3();
    let mut elements: [p5_default_argument_of_array_element_Element; 2] =
        ZeroInitialization::zero_init();
    {
        let mut __tmp_150: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_151: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_151_dtor = None;
        let mut __tmp_150_dtor = None;
        for __tmp_149 in 0..2 {
            p5_default_argument_of_array_element_Element::constructor_1(
                &raw mut (*&raw mut elements)[__tmp_149],
                LvalueRef::bind({
                    {
                        Tracked::constructor_1(&raw mut __tmp_151, 1);
                        __tmp_151_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_151, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                    __tmp_150_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_150, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                    &mut __tmp_150
                }),
            );
        }
    };
    assert!(
        (((elements[(0) as usize].seen) == (0)) && ((elements[(1) as usize].seen) == (1)))
            && ((count_4()) == (2))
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
            let mut __tmp_152: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_153: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_153_dtor = None;
            let mut __tmp_152_dtor = None;
            p5_default_argument_of_new_array_Element::constructor_1(
                this,
                LvalueRef::bind({
                    {
                        Tracked::constructor_1(&raw mut __tmp_153, 1);
                        __tmp_153_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_153, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                    __tmp_152_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_152, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                    &mut __tmp_152
                }),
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
                let mut __tmp_154: Tracked = ZeroInitialization::zero_init();
                let mut __tmp_155: Tracked = ZeroInitialization::zero_init();
                let mut __tmp_155_dtor = None;
                let mut __tmp_154_dtor = None;
                p5_default_argument_of_new_array_Element::constructor_1(
                    &raw mut __p[__i],
                    LvalueRef::bind({
                        {
                            Tracked::constructor_1(&raw mut __tmp_155, 1);
                            __tmp_155_dtor =
                                Some(std::mem::DropGuard::new(&raw mut __tmp_155, |__p| unsafe {
                                    Destructible::destroy(__p)
                                }));
                        };
                        __tmp_154_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_154, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                        &mut __tmp_154
                    }),
                )
            };
        }
        __p
    }
    .as_mut_ptr();
    assert!(
        ((((*elements.offset((0) as isize)).seen) == (0))
            && (((*elements.offset((1) as isize)).seen) == (1)))
            && ((count_4()) == (2))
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
        let mut __tmp_156: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_156_dtor = None;
        let bound: *const Tracked = {
            let mut __tmp_157: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_157_dtor = None;
            {
                {
                    Tracked::constructor_1(&raw mut __tmp_157, 1);
                    __tmp_157_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_157, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_156_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_156, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                &mut __tmp_156
            }
        };
        assert!(((count_4()) == (0)) && (((*bound).id) == (1)));
    }
    assert!(
        ((count_4()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1))
    );
}
pub unsafe fn test_70() {
    reset_3();
    {
        let mut __tmp_158: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_158_dtor = None;
        let constant: *const Tracked = {
            let mut __tmp_159: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_159_dtor = None;
            &(*({
                {
                    Tracked::constructor_1(&raw mut __tmp_159, 1);
                    __tmp_159_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_159, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_158_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_158, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                &mut __tmp_158
            }))
        };
        let mut __tmp_160: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_160_dtor = None;
        let dynamic: *const Tracked = {
            let mut __tmp_161: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_161_dtor = None;
            &(*({
                {
                    Tracked::constructor_1(&raw mut __tmp_161, 2);
                    __tmp_161_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_161, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_160_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_160, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                &mut __tmp_160
            }))
        };
        let mut __tmp_162: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_162_dtor = None;
        let reinterpreted: *const Tracked = {
            let mut __tmp_163: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_163_dtor = None;
            &(*({
                {
                    Tracked::constructor_1(&raw mut __tmp_163, 3);
                    __tmp_163_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_163, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_162_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_162, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                &mut __tmp_162
            }))
        };
        let mut __tmp_164: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_164_dtor = None;
        let explicit_conversion: *const Tracked = {
            let mut __tmp_165: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_165_dtor = None;
            &(*({
                {
                    Tracked::constructor_1(&raw mut __tmp_165, 4);
                    __tmp_165_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_165, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_164_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_164, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                &mut __tmp_164
            }))
        };
        assert!(((count_4()) == (0)));
        assert!((((*constant).id) == (1)) && (((*dynamic).id) == (2)));
        assert!((((*reinterpreted).id) == (3)) && (((*explicit_conversion).id) == (4)));
    }
    assert!(((count_4()) == (4)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize]) == (4))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (3))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(2) as usize]) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(3) as usize])
                == (1))
    );
}
pub unsafe fn test_71() {
    reset_3();
    {
        let mut list: CxxInitializerList<Tracked> = {
            let mut __tmp_166: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_166_dtor = None;
            let mut __tmp_167: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_167_dtor = None;
            CxxInitializerList::new({
                let mut __v: [Tracked; 2] = ZeroInitialization::zero_init();
                {
                    {
                        Tracked::constructor_1(&raw mut __tmp_166, 1);
                        __tmp_166_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_166, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                    {
                        Tracked::constructor_1(&raw mut __tmp_167, 2);
                        __tmp_167_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_167, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                };
                __v
            })
        };
        assert!(
            ((count_4()) == (0))
                && ((CxxInitializerList::size((&mut list).bind_lvalue_const())) == (2_usize))
        );
    }
    assert!(
        (((count_4()) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (2)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (1))
    );
}
pub unsafe fn test_72() {
    reset_3();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                let mut __tmp_168: Tracked = ZeroInitialization::zero_init();
                let mut __tmp_168_dtor = None;
                let bound: *const Tracked = {
                    let mut __tmp_169: Tracked = ZeroInitialization::zero_init();
                    let mut __tmp_169_dtor = None;
                    {
                        {
                            Tracked::constructor_1(&raw mut __tmp_169, i);
                            __tmp_169_dtor =
                                Some(std::mem::DropGuard::new(&raw mut __tmp_169, |__p| unsafe {
                                    Destructible::destroy(__p)
                                }));
                        };
                        __tmp_168_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_168, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                        &mut __tmp_168
                    }
                };
                assert!(((count_4()) == (i)) && (((*bound).id) == (i)));
            }
            i.prefix_inc();
        }
    }
    assert!(((count_4()) == (2)));
}
pub unsafe fn leave_early_73() -> i32 {
    let mut __tmp_170: Tracked = ZeroInitialization::zero_init();
    let mut __tmp_170_dtor = None;
    let bound: *const Tracked = {
        let mut __tmp_171: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_171_dtor = None;
        {
            {
                Tracked::constructor_1(&raw mut __tmp_171, 2);
                __tmp_171_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_171, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_170_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_170, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            &mut __tmp_170
        }
    };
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
                let mut __tmp_172: Tracked = ZeroInitialization::zero_init();
                let mut __tmp_172_dtor = None;
                let bound: *const Tracked = {
                    let mut __tmp_173: Tracked = ZeroInitialization::zero_init();
                    let mut __tmp_173_dtor = None;
                    {
                        {
                            Tracked::constructor_1(&raw mut __tmp_173, 1);
                            __tmp_173_dtor =
                                Some(std::mem::DropGuard::new(&raw mut __tmp_173, |__p| unsafe {
                                    Destructible::destroy(__p)
                                }));
                        };
                        __tmp_172_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_172, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                        &mut __tmp_172
                    }
                };
                if (((*bound).id) == (1)) {
                    break;
                };
            }
            assert!(((count_4()) == (1)));
            assert!(((leave_early_73()) == (1)) && ((count_4()) == (2)));
            {
                let mut __tmp_174: Tracked = ZeroInitialization::zero_init();
                let mut __tmp_174_dtor = None;
                let bound: *const Tracked = {
                    let mut __tmp_175: Tracked = ZeroInitialization::zero_init();
                    let mut __tmp_175_dtor = None;
                    {
                        {
                            Tracked::constructor_1(&raw mut __tmp_175, 3);
                            __tmp_175_dtor =
                                Some(std::mem::DropGuard::new(&raw mut __tmp_175, |__p| unsafe {
                                    Destructible::destroy(__p)
                                }));
                        };
                        __tmp_174_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_174, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                        &mut __tmp_174
                    }
                };
                if (((*bound).id) == (3)) {
                    goto!('out);
                }
            }
        }
        'out: {
            assert!(
                ((count_4()) == (3))
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))
                        [(2) as usize])
                        == (3))
            );
        }
    });
}
pub unsafe fn test_75() {
    reset_3();
    {
        let mut __tmp_176: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_176_dtor = None;
        let bound: *const Tracked = {
            let mut __tmp_177: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_177_dtor = None;
            {
                {
                    Tracked::constructor_1(&raw mut __tmp_177, 1);
                    __tmp_177_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_177, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_176_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_176, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                &mut __tmp_176
            }
        };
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
        let mut __tmp_178: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_178_dtor = None;
        let converted: *const Tracked = {
            let mut __tmp_179: Source;
            let mut __tmp_179_dtor = None;
            {
                Source::to_Tracked(
                    &(*({
                        __tmp_179 = Source { id: 1 };
                        __tmp_179_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_179, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                        &mut __tmp_179
                    })),
                    &raw mut __tmp_178,
                );
                __tmp_178_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_178, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                &mut __tmp_178
            }
        };
        assert!(
            (((count_4()) == (1))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                    == (-1_i32)))
                && (((*converted).id) == (1))
        );
        let mut __tmp_180: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_180_dtor = None;
        let constructed: *const Tracked = {
            Tracked::constructor_1(&raw mut __tmp_180, 2);
            __tmp_180_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_180, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            &mut __tmp_180
        };
        let mut __tmp_181: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_181_dtor = None;
        let listed: *const Tracked = {
            Tracked::constructor_1(&raw mut __tmp_181, 3);
            __tmp_181_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_181, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            &mut __tmp_181
        };
        let mut __tmp_182: f64;
        let widened: *const f64 = {
            __tmp_182 = 4_f64;
            &mut __tmp_182
        };
        let mut narrow: i32 = 5;
        let mut __tmp_183: i64;
        let copied: *const i64 = {
            __tmp_183 = (narrow as i64);
            &mut __tmp_183
        };
        narrow = 6;
        let mut bits: p6_1_converted_initializer_Bits =
            p6_1_converted_initializer_Bits { field: 7 };
        let mut __tmp_184: i32;
        let field: *const i32 = {
            __tmp_184 = bits.field;
            &mut __tmp_184
        };
        bits.field = 1;
        assert!((((count_4()) == (1)) && (((*constructed).id) == (2))) && (((*listed).id) == (3)));
        assert!((((*widened) == (4_f64)) && ((*copied) == (5_i64))) && ((*field) == (7)));
    }
    assert!(((count_4()) == (4)));
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize]) == (3))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(2) as usize])
                == (2)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(3) as usize])
                == (1))
    );
}
pub unsafe fn test_77() {
    reset_3();
    {
        let mut __tmp_185: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_185_dtor = None;
        let __decomp_78: *const Tracked = {
            make_7(&raw mut __tmp_185, 1);
            __tmp_185_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_185, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            &mut __tmp_185
        };
        object!(__decomp_79, Tracked, |__decomp_79| {
            let mut __tmp_186: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_186_dtor = None;
            {
                make_7(&raw mut __tmp_186, 2);
                __tmp_186_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_186, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            }
        });
        assert!(
            (((count_4()) == (0)) && (((*__decomp_78).id) == (1))) && ((__decomp_79.id) == (2))
        );
    }
    assert!(
        (((count_4()) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (2)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (1))
    );
}
pub unsafe fn test_80() {
    reset_3();
    {
        let mut __tmp_187: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_187_dtor = None;
        let id: *const i32 = {
            let mut __tmp_188: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_188_dtor = None;
            &(*({
                {
                    Tracked::constructor_1(&raw mut __tmp_188, 1);
                    __tmp_188_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_188, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_187_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_187, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                &mut __tmp_187
            }))
            .id
        };
        assert!(((count_4()) == (0)) && ((*id) == (1)));
    }
    assert!(
        ((count_4()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1))
    );
}
pub unsafe fn test_81(mut flag: bool) {
    reset_3();
    {
        let mut __tmp_189: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_189_dtor = None;
        let parenthesized: *const Tracked = {
            let mut __tmp_190: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_190_dtor = None;
            {
                {
                    Tracked::constructor_1(&raw mut __tmp_190, 1);
                    __tmp_190_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_190, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_189_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_189, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                &mut __tmp_189
            }
        };
        let mut __tmp_191: [Tracked; 2] = ZeroInitialization::zero_init();
        let mut __tmp_191_dtor = None;
        let element: *const Tracked = {
            let mut __tmp_192: [Tracked; 2] = ZeroInitialization::zero_init();
            let mut __tmp_193: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_193_dtor = None;
            let mut __tmp_194: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_194_dtor = None;
            let mut __tmp_192_dtor = None;
            &(*({
                {
                    {
                        {
                            Tracked::constructor_1(&raw mut __tmp_193, 2);
                            __tmp_193_dtor =
                                Some(std::mem::DropGuard::new(&raw mut __tmp_193, |__p| unsafe {
                                    Destructible::destroy(__p)
                                }));
                        };
                        {
                            Tracked::constructor_1(&raw mut __tmp_194, 3);
                            __tmp_194_dtor =
                                Some(std::mem::DropGuard::new(&raw mut __tmp_194, |__p| unsafe {
                                    Destructible::destroy(__p)
                                }));
                        };
                    };
                    __tmp_192_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_192, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_191_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_191, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                &mut __tmp_191
            }))[(0) as usize]
        };
        let mut __tmp_195: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_195_dtor = None;
        let member: *const i32 = {
            let mut __tmp_196: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_196_dtor = None;
            &(*(&mut (*({
                {
                    Tracked::constructor_1(&raw mut __tmp_196, 4);
                    __tmp_196_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_196, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_195_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_195, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                &mut __tmp_195
            })) as *mut Tracked)
                .wrapping_byte_offset(
                    (DataMemberPointer::from_offset(::std::mem::offset_of!(Tracked, id) as isize))
                        .offset(),
                )
                .cast::<i32>())
        };
        let mut __tmp_197: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_197_dtor = None;
        let cast: *const Tracked = {
            let mut __tmp_198: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_198_dtor = None;
            &(*({
                {
                    Tracked::constructor_1(&raw mut __tmp_198, 5);
                    __tmp_198_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_198, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_197_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_197, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                &mut __tmp_197
            }))
        };
        let mut __tmp_199: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_199_dtor = None;
        let mut __tmp_201: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_201_dtor = None;
        let chosen: *mut Tracked = {
            let mut __tmp_200: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_200_dtor = None;
            let mut __tmp_202: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_202_dtor = None;
            &mut (*if flag {
                ({
                    {
                        Tracked::constructor_1(&raw mut __tmp_200, 6);
                        __tmp_200_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_200, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                    __tmp_199_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_199, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                    &mut __tmp_199
                } as *mut Tracked)
            } else {
                ({
                    {
                        Tracked::constructor_1(&raw mut __tmp_202, 7);
                        __tmp_202_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_202, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                    __tmp_201_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_201, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                    &mut __tmp_201
                } as *mut Tracked)
            })
        };
        let mut __tmp_203: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_203_dtor = None;
        let last: *mut Tracked = {
            let mut __tmp_204: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_204_dtor = None;
            &mut (*({
                0;
                {
                    {
                        Tracked::constructor_1(&raw mut __tmp_204, 8);
                        __tmp_204_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_204, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                    __tmp_203_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_203, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                    &mut __tmp_203
                }
            }))
        };
        assert!(((count_4()) == (0)));
        assert!(((((*parenthesized).id) == (1)) && (((*element).id) == (2))) && ((*member) == (4)));
        assert!(((((*cast).id) == (5)) && (((*chosen).id) == (6))) && (((*last).id) == (8)));
    }
    assert!(((count_4()) == (7)));
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize]) == (8))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (6)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(2) as usize])
                == (5))
    );
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(3) as usize]) == (4))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(4) as usize])
                == (3)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(5) as usize])
                == (2))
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
        let mut __tmp_206: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_206_dtor = None;
        let mut __tmp_205: p6_recursive_extension_Holder;
        let holder: *const p6_recursive_extension_Holder = {
            let mut __tmp_207: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_207_dtor = None;
            {
                __tmp_205 = p6_recursive_extension_Holder {
                    tracked: {
                        {
                            Tracked::constructor_1(&raw mut __tmp_207, 1);
                            __tmp_207_dtor =
                                Some(std::mem::DropGuard::new(&raw mut __tmp_207, |__p| unsafe {
                                    Destructible::destroy(__p)
                                }));
                        };
                        __tmp_206_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_206, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                        &mut __tmp_206
                    },
                };
                &mut __tmp_205
            }
        };
        assert!(((count_4()) == (0)) && (((*(*holder).tracked).id) == (1)));
    }
    assert!(((count_4()) == (1)));
}
pub unsafe fn test_83() {
    reset_3();
    let mut alive: bool = {
        let mut __tmp_208: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_209: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_209_dtor = None;
        let mut __tmp_208_dtor = None;
        (((*({
            {
                Tracked::constructor_1(&raw mut __tmp_209, 1);
                __tmp_209_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_209, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_208_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_208, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            identity_12(&mut __tmp_208)
        }))
        .id) == (1))
            && ((count_4()) == (0))
    };
    assert!(alive);
    assert!(
        ((count_4()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1))
    );
}
pub unsafe fn take_84(tracked: *mut Tracked) -> i32 {
    return (*tracked).id;
}
pub unsafe fn test_85() {
    reset_3();
    let mut alive: bool = {
        let mut __tmp_210: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_211: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_211_dtor = None;
        let mut __tmp_210_dtor = None;
        (({
            {
                Tracked::constructor_1(&raw mut __tmp_211, 1);
                __tmp_211_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_211, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_210_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_210, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            take_84(&mut __tmp_210)
        }) == (1))
            && ((count_4()) == (0))
    };
    assert!((alive) && ((count_4()) == (1)));
    {
        let mut __tmp_212: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_213: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_213_dtor = None;
        let mut __tmp_212_dtor = None;
        alive = ((take_84(
            &mut (*({
                {
                    Tracked::constructor_1(&raw mut __tmp_213, 2);
                    __tmp_213_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_213, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_212_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_212, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                &mut __tmp_212
            })),
        )) == (2))
            && ((count_4()) == (1))
    };
    assert!((alive) && ((count_4()) == (2)));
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
        let mut __tmp_214: p6_10_parenthesized_aggregate_Holder;
        let holder: *const p6_10_parenthesized_aggregate_Holder = {
            let mut __tmp_215: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_216: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_216_dtor = None;
            let mut __tmp_215_dtor = None;
            {
                __tmp_214 = p6_10_parenthesized_aggregate_Holder {
                    tracked: {
                        {
                            Tracked::constructor_1(&raw mut __tmp_216, 1);
                            __tmp_216_dtor =
                                Some(std::mem::DropGuard::new(&raw mut __tmp_216, |__p| unsafe {
                                    Destructible::destroy(__p)
                                }));
                        };
                        __tmp_215_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_215, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                        &mut __tmp_215
                    },
                };
                &mut __tmp_214
            }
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
        let mut __tmp_217: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_218: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_218_dtor = None;
        let mut __tmp_217_dtor = None;
        (Box::leak(Box::new(p6_12_new_initializer_Holder {
            id: 1,
            tracked: {
                {
                    Tracked::constructor_1(&raw mut __tmp_218, 2);
                    __tmp_218_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_218, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_217_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_217, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                &mut __tmp_217
            },
        })) as *mut p6_12_new_initializer_Holder)
    };
    assert!(((count_4()) == (1)) && (((*holder).id) == (1)));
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
    #[destroy]
    pub tracked: Tracked,
    pub values: [i32; 2],
}
impl p7_range_initializer_Holder {
    pub unsafe fn self_(this: *const Self) -> *const p7_range_initializer_Holder {
        return &(*this);
    }
}
pub unsafe fn test_88() {
    reset_3();
    let mut sum: i32 = 0;
    let mut __tmp_219: p7_range_initializer_Holder = ZeroInitialization::zero_init();
    let mut __tmp_219_dtor = None;
    let __range1: *const [i32; 2] = {
        let mut __tmp_220: p7_range_initializer_Holder = ZeroInitialization::zero_init();
        let mut __tmp_221: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_221_dtor = None;
        let mut __tmp_220_dtor = None;
        &(*p7_range_initializer_Holder::self_(
            &(*({
                {
                    {
                        {
                            Tracked::constructor_1(&raw mut __tmp_221, 1);
                            __tmp_221_dtor =
                                Some(std::mem::DropGuard::new(&raw mut __tmp_221, |__p| unsafe {
                                    Destructible::destroy(__p)
                                }));
                        };
                        (&raw mut (*&raw mut __tmp_220).values).write([2, 3]);
                    };
                    __tmp_220_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_220, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_219_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_219, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                &mut __tmp_219
            })),
        ))
        .values
    };
    'loop_: for __begin1 in Iterator::new(
        (*__range1).as_ptr(),
        (*__range1).as_ptr().offset((2_i64) as isize),
    ) {
        let mut value: i32 = (*(*__begin1));
        assert!(((count_4()) == (0)));
        sum += value;
    }
    assert!(
        (((sum) == (5)) && ((count_4()) == (1)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1))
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
    #[destroy]
    pub tracked: Tracked,
    pub values: [i32; 2],
}
pub unsafe fn values_in_89(
    holder: *const p7_reference_argument_extended_Holder,
) -> *const [i32; 2] {
    return &(*holder).values;
}
pub unsafe fn test_90() {
    reset_3();
    let mut sum: i32 = 0;
    let __range1: *const [i32; 2] = {
        let mut __tmp_222: p7_reference_argument_extended_Holder = ZeroInitialization::zero_init();
        let mut __tmp_223: p7_reference_argument_extended_Holder = ZeroInitialization::zero_init();
        let mut __tmp_224: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_224_dtor = None;
        let mut __tmp_223_dtor = None;
        let mut __tmp_222_dtor = None;
        ({
            {
                {
                    {
                        Tracked::constructor_1(&raw mut __tmp_224, 1);
                        __tmp_224_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_224, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                    (&raw mut (*&raw mut __tmp_223).values).write([2, 3]);
                };
                __tmp_223_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_223, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_222_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_222, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            values_in_89(&mut __tmp_222)
        })
    };
    'loop_: for __begin1 in Iterator::new(
        (*__range1).as_ptr(),
        (*__range1).as_ptr().offset((2_i64) as isize),
    ) {
        let mut value: i32 = (*(*__begin1));
        assert!(((count_4()) == (0)));
        sum += value;
    }
    assert!(((sum) == (5)) && ((count_4()) == (1)));
}
pub unsafe fn test_91() {
    reset_3();
    let mut sum: i32 = 0;
    let mut __tmp_225: CxxInitializerList<Tracked>;
    let __range1: *mut CxxInitializerList<Tracked> = {
        let mut __tmp_226: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_226_dtor = None;
        let mut __tmp_227: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_227_dtor = None;
        {
            __tmp_225 = CxxInitializerList::new({
                let mut __v: [Tracked; 2] = ZeroInitialization::zero_init();
                {
                    {
                        Tracked::constructor_1(&raw mut __tmp_226, 1);
                        __tmp_226_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_226, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                    {
                        Tracked::constructor_1(&raw mut __tmp_227, 2);
                        __tmp_227_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_227, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                };
                __v
            });
            &mut __tmp_225
        }
    };
    'loop_: for __begin1 in Iterator::new(
        CxxInitializerList::begin((__range1).bind_lvalue_const()),
        CxxInitializerList::end((__range1).bind_lvalue_const()),
    ) {
        let tracked: *const Tracked = &(*(*__begin1));
        assert!(((count_4()) == (0)));
        sum += (*tracked).id;
    }
    assert!(((sum) == (3)) && ((count_4()) == (2)));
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
    #[destroy]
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
    let __range1: *const [i32; 2] = {
        let mut __tmp_228: p7_parameter_object_not_extended_Holder =
            ZeroInitialization::zero_init();
        let mut __tmp_229: p7_parameter_object_not_extended_Holder =
            ZeroInitialization::zero_init();
        let mut __tmp_230: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_230_dtor = None;
        let mut __tmp_229_dtor = None;
        let mut __tmp_228_dtor = None;
        ({
            {
                {
                    {
                        Tracked::constructor_1(&raw mut __tmp_230, 1);
                        __tmp_230_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_230, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                };
                __tmp_229_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_229, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_228_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_228, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            values_of_92(ParameterObject::bind(&mut __tmp_228))
        })
    };
    'loop_: for __begin1 in Iterator::new(
        (*__range1).as_ptr(),
        (*__range1).as_ptr().offset((2_i64) as isize),
    ) {
        let mut value: i32 = (*(*__begin1));
        assert!(((count_4()) == (1)));
        sum += value;
    }
    assert!(((sum) == (5)) && ((count_4()) == (1)));
}
static mut values_93: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [2, 3] });
pub unsafe fn test_95() {
    reset_3();
    let mut seen: i32 = {
        let mut __tmp_231: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_232: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_233: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_234: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_234_dtor = None;
        let mut __tmp_233_dtor = None;
        let mut __tmp_232_dtor = None;
        let mut __tmp_231_dtor = None;
        ({
            {
                Tracked::constructor_1(
                    &raw mut __tmp_232,
                    (({
                        {
                            Tracked::constructor_1(&raw mut __tmp_234, 1);
                            __tmp_234_dtor =
                                Some(std::mem::DropGuard::new(&raw mut __tmp_234, |__p| unsafe {
                                    Destructible::destroy(__p)
                                }));
                        };
                        __tmp_233_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_233, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                        id_of_11(&mut __tmp_233)
                    }) + (1)),
                );
                __tmp_232_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_232, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_231_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_231, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            id_of_11(&mut __tmp_231)
        })
    };
    assert!(((seen) == (2)) && ((count_4()) == (2)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize]) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (1))
    );
}
pub unsafe fn test_96(mut flag: bool) {
    reset_3();
    let mut both: bool = {
        let mut __tmp_235: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_236: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_236_dtor = None;
        let mut __tmp_235_dtor = None;
        let mut __tmp_237: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_238: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_238_dtor = None;
        let mut __tmp_237_dtor = None;
        (({
            {
                Tracked::constructor_1(&raw mut __tmp_236, 1);
                __tmp_236_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_236, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            __tmp_235_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_235, |__p| unsafe {
                Destructible::destroy(__p)
            }));
            id_of_11(&mut __tmp_235)
        }) == (1))
            && ((if flag {
                ({
                    {
                        Tracked::constructor_1(&raw mut __tmp_238, 2);
                        __tmp_238_dtor =
                            Some(std::mem::DropGuard::new(&raw mut __tmp_238, |__p| unsafe {
                                Destructible::destroy(__p)
                            }));
                    };
                    __tmp_237_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_237, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                    id_of_11(&mut __tmp_237)
                })
            } else {
                0
            }) == (2))
    };
    assert!((both) && ((count_4()) == (2)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize]) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (1))
    );
}
pub unsafe fn test_97() {
    reset_3();
    {
        object!(first, Tracked::constructor_1(1));
        let mut __tmp_239: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_239_dtor = None;
        let bound: *const Tracked = {
            let mut __tmp_240: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_240_dtor = None;
            {
                {
                    Tracked::constructor_1(&raw mut __tmp_240, 2);
                    __tmp_240_dtor =
                        Some(std::mem::DropGuard::new(&raw mut __tmp_240, |__p| unsafe {
                            Destructible::destroy(__p)
                        }));
                };
                __tmp_239_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_239, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
                &mut __tmp_239
            }
        };
        object!(last, Tracked::constructor_1(3));
        assert!((((*bound).id) == (2)));
    }
    assert!(((count_4()) == (3)));
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize]) == (3))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (2)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(2) as usize])
                == (1))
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
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut order_98))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut next_99)).postfix_inc()) as usize] =
            (*this).id;
        if (((*this).id) == (1)) {
            assert!(
                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut next_99)) == (4))
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_98))
                        [(0) as usize])
                        == (4)))
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_98))
                        [(1) as usize])
                        == (3)))
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_98))[(2) as usize])
                        == (2))
            );
        }
    }
}
pub static mut first_100: std::cell::LazyCell<p8_extended_order_with_statics_Static> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: p8_extended_order_with_statics_Static =
                    ZeroInitialization::zero_init();
                p8_extended_order_with_statics_Static::constructor_1(&raw mut __v, 1);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut first_100))
            });
            __static
        }
    });
static mut __tmp_241: std::cell::LazyCell<p8_extended_order_with_statics_Static> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: p8_extended_order_with_statics_Static =
                    ZeroInitialization::zero_init();
                p8_extended_order_with_statics_Static::constructor_1(&raw mut __v, 2);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut __tmp_241))
            });
            __static
        }
    });
pub static mut bound_101: std::cell::LazyCell<*const p8_extended_order_with_statics_Static> =
    std::cell::LazyCell::new(|| unsafe {
        std::cell::LazyCell::force_mut(&mut *&raw mut __tmp_241)
    });
pub static mut last_102: std::cell::LazyCell<p8_extended_order_with_statics_Static> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: p8_extended_order_with_statics_Static =
                    ZeroInitialization::zero_init();
                p8_extended_order_with_statics_Static::constructor_1(&raw mut __v, 3);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut last_102))
            });
            __static
        }
    });
pub unsafe fn bind_local_103() {
    assert!((((*(*std::cell::LazyCell::force_mut(&mut *&raw mut local_104))).id) == (4)));
}
pub unsafe fn test_105() {
    assert!(
        (((((*std::cell::LazyCell::force_mut(&mut *&raw mut first_100)).id) == (1))
            && (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut bound_101))).id) == (2)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut last_102)).id) == (3)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut next_99)) == (0))
    );
    bind_local_103();
}
static mut __tmp_242: std::cell::LazyCell<p8_extended_order_with_statics_Static> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: p8_extended_order_with_statics_Static =
                    ZeroInitialization::zero_init();
                p8_extended_order_with_statics_Static::constructor_1(&raw mut __v, 4);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut __tmp_242))
            });
            __static
        }
    });
static mut local_104: std::cell::LazyCell<*const p8_extended_order_with_statics_Static> =
    std::cell::LazyCell::new(|| unsafe {
        std::cell::LazyCell::force_mut(&mut *&raw mut __tmp_242)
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

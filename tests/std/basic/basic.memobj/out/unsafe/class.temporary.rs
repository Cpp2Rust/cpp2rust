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
        Tracked::constructor_1(__return, (*this).id);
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
            let mut __tmp_0: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_1: Tracked = ZeroInitialization::zero_init();
            ({
                Source::to_Tracked(&raw const (*__lhs), &raw mut __tmp_0);
                Source::to_Tracked(&raw const (*__rhs), &raw mut __tmp_1);
                operator_lt_5(&mut __tmp_0, &mut __tmp_1)
            })
        }
    },
    addition = |__return, __lhs, __rhs| -> i32 {
        __return.write({
            let mut __tmp_2: Tracked = ZeroInitialization::zero_init();
            let mut __tmp_3: Tracked = ZeroInitialization::zero_init();
            ({
                Source::to_Tracked(&raw const (*__lhs), &raw mut __tmp_2);
                Source::to_Tracked(&raw const (*__rhs), &raw mut __tmp_3);
                operator_add_6(&mut __tmp_2, &mut __tmp_3)
            })
        });
    },
);
pub unsafe fn operator_lt_5(left: *const Tracked, right: *const Tracked) -> bool {
    return (((*left).id) < ((*right).id));
}
pub unsafe fn operator_add_6(left: *const Tracked, right: *const Tracked) -> i32 {
    return (((*left).id) + ((*right).id));
}
pub unsafe fn make_7(__return: *mut Tracked, mut id: i32) {
    Tracked::constructor_1(__return, id);
    return;
}
pub unsafe fn id_of_8(tracked: *const Tracked) -> i32 {
    return (*tracked).id;
}
pub unsafe fn identity_9(tracked: *const Tracked) -> *const Tracked {
    return tracked;
}
pub unsafe fn same_10(value: *const i32) -> *const i32 {
    return value;
}
pub unsafe fn test_11() {
    reset_3();
    let mut seen: i32 = {
        let mut __tmp_4: i32;
        (*({
            __tmp_4 = 5;
            same_10(&mut __tmp_4)
        }))
    };
    assert!(((seen) == (5)));
    {
        let mut __tmp_5: i32;
        seen = (*({
            __tmp_5 = (2.5_f64 as i32);
            same_10(&mut __tmp_5)
        }))
    };
    assert!(((seen) == (2)));
    let mut alive: bool = ({
        let mut __tmp_6: Tracked = ZeroInitialization::zero_init();
        (({
            Tracked::constructor_1(&raw mut __tmp_6, 1);
            id_of_8(&mut __tmp_6)
        }) == (1))
    }) && ((count_4()) == (0));
    assert!(alive);
    assert!(
        ((count_4()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1))
    );
    {
        object!(local, Tracked::constructor_1(7));
        alive = ({
            let mut __tmp_7: Tracked;
            (({
                __tmp_7 = local.clone();
                id_of_8(&mut __tmp_7)
            }) == (7))
        }) && ((count_4()) == (1));
        assert!(
            ((alive) && ((count_4()) == (2)))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                    == (7))
        );
    }
}
pub unsafe fn test_12() {
    reset_3();
    let mut id: i32 = {
        let mut __tmp_8: Tracked = ZeroInitialization::zero_init();
        (*{
            Tracked::constructor_1(&raw mut __tmp_8, 1);
            &mut __tmp_8
        })
        .id
    };
    assert!(((id) == (1)) && ((count_4()) == (1)));
    let mut alive: bool = ({
        let mut __tmp_9: Tracked = ZeroInitialization::zero_init();
        ((Tracked::get(
            &(*({
                make_7(&raw mut __tmp_9, 2);
                &mut __tmp_9
            })),
        )) == (2))
    }) && ((count_4()) == (1));
    assert!(alive);
    assert!(
        ((count_4()) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (2))
    );
    let mut bumped: i32 = {
        let mut __tmp_10: Tracked = ZeroInitialization::zero_init();
        Tracked::bump(
            &mut (*({
                make_7(&raw mut __tmp_10, 3);
                &mut __tmp_10
            })),
        )
    };
    assert!(
        (((bumped) == (4)) && ((count_4()) == (3)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(2) as usize])
                == (4))
    );
}
pub unsafe fn test_13() {
    reset_3();
    let mut id: i32 = {
        let mut __v: [Tracked; 2] = ZeroInitialization::zero_init();
        {
            Tracked::constructor_1(&raw mut (*&raw mut __v)[0], 1);
            Tracked::constructor_1(&raw mut (*&raw mut __v)[1], 2);
        };
        __v
    }[(1) as usize]
        .id;
    assert!(((id) == (2)) && ((count_4()) == (2)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize]) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (1))
    );
    let mut alive: bool = ({
        let mut __tmp_11: [Tracked; 2] = ZeroInitialization::zero_init();
        (((*((*({
            {
                Tracked::constructor_1(&raw mut (*&raw mut __tmp_11)[0], 3);
                Tracked::constructor_1(&raw mut (*&raw mut __tmp_11)[1], 4);
            };
            &mut __tmp_11
        }))
        .as_mut_ptr()
        .offset((1) as isize)))
        .id) == (4))
    }) && ((count_4()) == (2));
    assert!((alive) && ((count_4()) == (4)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(2) as usize]) == (4))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(3) as usize])
                == (3))
    );
}
pub unsafe fn sum_of_14(list: ParameterObject<CxxInitializerList<Tracked>>) -> i32 {
    let list = (list.as_ptr() as *mut CxxInitializerList<Tracked>);
    let mut sum: i32 = 0;
    'loop_: for __begin1 in Iterator::new((*list).begin(), (*list).end()) {
        let tracked: *const Tracked = &(*(*__begin1));
        sum += (*tracked).id;
    }
    return sum;
}
pub unsafe fn test_15() {
    reset_3();
    let mut alive: bool = ({
        let mut __tmp_12: CxxInitializerList<Tracked>;
        (({
            __tmp_12 = CxxInitializerList::new({
                let mut __v: [Tracked; 2] = ZeroInitialization::zero_init();
                {
                    Tracked::constructor_1(&raw mut (*&raw mut __v)[0], 1);
                    Tracked::constructor_1(&raw mut (*&raw mut __v)[1], 2);
                };
                __v
            });
            sum_of_14(ParameterObject::bind(&mut __tmp_12))
        }) == (3))
    }) && ((count_4()) == (0));
    assert!(alive);
    assert!(
        (((count_4()) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (2)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (1))
    );
}
pub unsafe fn test_16() {
    reset_3();
    assert!(((::std::mem::size_of::<Tracked>()) == (::std::mem::size_of::<Tracked>())));
    object!(declared, Tracked, |declared| make_7(declared, 4,));
    assert!(
        (((declared.id) == (4))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_2)) == (1)))
            && ((count_4()) == (0))
    );
}
pub unsafe fn test_17() {
    reset_3();
    {
        let mut __v: Tracked = ZeroInitialization::zero_init();
        Tracked::constructor_1(&raw mut __v, 1);
    };
    assert!(((count_4()) == (1)));
    {
        let mut __v: Tracked = ZeroInitialization::zero_init();
        make_7(&raw mut __v, 2);
    };
    assert!(((count_4()) == (2)));
    &({
        let mut __v: Tracked = ZeroInitialization::zero_init();
        make_7(&raw mut __v, 3);
    });
    assert!(
        ((count_4()) == (3))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(2) as usize])
                == (3))
    );
}
pub unsafe fn by_value_18(tracked: ParameterObject<Tracked>) -> i32 {
    let tracked = (tracked.as_ptr() as *mut Tracked);
    return (*tracked).id;
}
pub unsafe fn test_19() {
    reset_3();
    {
        object!(first, Tracked::constructor_1(1));
        object!(second, Tracked, |second| make_7(second, 2,));
        object!(converted, Tracked::constructor_1(4));
        assert!((((count_4()) == (0)) && ((first.id) == (1))) && ((second.id) == (2)));
        assert!(((converted.id) == (4)));
    }
    assert!(((count_4()) == (3)));
    reset_3();
    let mut id: i32 = {
        let mut __tmp_13: Tracked = ZeroInitialization::zero_init();
        ({
            Tracked::constructor_1(&raw mut __tmp_13, 3);
            by_value_18(ParameterObject::bind(&mut __tmp_13))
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
pub unsafe fn data_of_20(
    text: *const p4_pointer_into_argument_temporary_Text,
) -> *const libc::c_char {
    return p4_pointer_into_argument_temporary_Text::data(&raw const (*text));
}
pub unsafe fn make_21(__return: *mut p4_pointer_into_argument_temporary_Text) {
    p4_pointer_into_argument_temporary_Text::constructor_1(
        __return,
        Pointer::bind(c"hello".as_ptr()),
    );
    return;
}
pub unsafe fn test_22() {
    let mut first: libc::c_char = {
        let mut __tmp_14: p4_pointer_into_argument_temporary_Text = ZeroInitialization::zero_init();
        (*({
            make_21(&raw mut __tmp_14);
            data_of_20(&mut __tmp_14)
        }))
    };
    assert!(((first as i32) == (('h' as libc::c_char) as i32)));
}
pub unsafe fn test_23() {
    reset_3();
    let mut alive: bool = ({
        let mut __tmp_15: Tracked = ZeroInitialization::zero_init();
        (({
            Tracked::constructor_1(&raw mut __tmp_15, 1);
            id_of_8(&mut __tmp_15)
        }) == (1))
    }) && ((count_4()) == (0));
    assert!(alive);
    assert!(
        ((count_4()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1))
    );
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
pub unsafe fn data_of_24(
    text: *const p4_pointer_into_conditional_temporary_Text,
) -> *const libc::c_char {
    return p4_pointer_into_conditional_temporary_Text::data(&raw const (*text));
}
pub unsafe fn make_25(
    __return: *mut p4_pointer_into_conditional_temporary_Text,
    mut first: libc::c_char,
) {
    p4_pointer_into_conditional_temporary_Text::constructor_1(__return, first);
    return;
}
pub unsafe fn test_26(mut flag: bool) {
    let mut other: *const libc::c_char = c"x".as_ptr();
    let mut first: libc::c_char = {
        let mut __tmp_16: p4_pointer_into_conditional_temporary_Text =
            ZeroInitialization::zero_init();
        (*(if flag {
            ({
                make_25(&raw mut __tmp_16, ('h' as libc::c_char));
                data_of_24(&mut __tmp_16)
            })
        } else {
            other
        }))
    };
    assert!(((first as i32) == (('h' as libc::c_char) as i32)));
}
pub unsafe fn test_27(mut flag: bool) {
    reset_3();
    let mut alive: bool = ({
        let mut __tmp_17: Tracked = ZeroInitialization::zero_init();
        ((if flag {
            ({
                Tracked::constructor_1(&raw mut __tmp_17, 1);
                id_of_8(&mut __tmp_17)
            })
        } else {
            0
        }) == (1))
    }) && ((count_4()) == (0));
    assert!(alive);
    assert!(
        ((count_4()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1))
    );
}
pub unsafe fn test_28(mut flag: bool) {
    reset_3();
    let mut taken: bool = (flag)
        && ({
            let mut __tmp_18: Tracked = ZeroInitialization::zero_init();
            (({
                Tracked::constructor_1(&raw mut __tmp_18, 1);
                id_of_8(&mut __tmp_18)
            }) == (1))
        });
    assert!((!(taken)) && ((count_4()) == (0)));
    let mut seen: i32 = {
        let mut __tmp_19: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_20: Tracked = ZeroInitialization::zero_init();
        if flag {
            ({
                Tracked::constructor_1(&raw mut __tmp_19, 2);
                id_of_8(&mut __tmp_19)
            })
        } else {
            ({
                Tracked::constructor_1(&raw mut __tmp_20, 3);
                id_of_8(&mut __tmp_20)
            })
        }
    };
    assert!(
        (((seen) == (3)) && ((count_4()) == (1)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (3))
    );
    let mut skipped: bool = (!(flag))
        || ({
            let mut __tmp_21: Tracked = ZeroInitialization::zero_init();
            (({
                Tracked::constructor_1(&raw mut __tmp_21, 4);
                id_of_8(&mut __tmp_21)
            }) == (4))
        });
    assert!(
        ((skipped) && ((count_4()) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_2)) == (1))
    );
}
pub unsafe fn test_29() {
    reset_3();
    let mut seen: i32 = {
        let mut __tmp_22: Tracked = ZeroInitialization::zero_init();
        {
            &({
                Tracked::constructor_1(&raw mut __tmp_22, 1);
                id_of_8(&mut __tmp_22)
            });
            count_4()
        }
    };
    assert!(((seen) == (0)) && ((count_4()) == (1)));
}
pub unsafe fn test_30() {
    reset_3();
    let mut iterations: i32 = 0;
    'loop_: while {
        let mut __tmp_23: Tracked = ZeroInitialization::zero_init();
        (({
            Tracked::constructor_1(&raw mut __tmp_23, iterations);
            id_of_8(&mut __tmp_23)
        }) < (3))
    } {
        assert!(((count_4()) == ((iterations) + (1))));
        iterations.prefix_inc();
    }
    assert!(((iterations) == (3)) && ((count_4()) == (4)));
}
pub unsafe fn test_31() {
    reset_3();
    let mut id: i32 = {
        let mut __tmp_24: Tracked = ZeroInitialization::zero_init();
        ({
            Tracked::constructor_1(&raw mut __tmp_24, 1);
            id_of_8(&mut __tmp_24)
        })
    };
    let mut seen: i32 = count_4();
    assert!(((id) == (1)) && ((seen) == (1)));
}
pub unsafe fn test_32() {
    reset_3();
    if {
        let mut __tmp_25: Tracked = ZeroInitialization::zero_init();
        (({
            Tracked::constructor_1(&raw mut __tmp_25, 1);
            id_of_8(&mut __tmp_25)
        }) == (1))
    } {
        assert!(((count_4()) == (1)));
    } else {
        assert!(false);
    }
}
pub unsafe fn test_33() {
    reset_3();
    {
        let mut i: i32 = {
            let mut __tmp_26: Tracked = ZeroInitialization::zero_init();
            ({
                Tracked::constructor_1(&raw mut __tmp_26, 0);
                id_of_8(&mut __tmp_26)
            })
        };
        'loop_: while {
            let mut __tmp_27: Tracked = ZeroInitialization::zero_init();
            ((i) < ({
                Tracked::constructor_1(&raw mut __tmp_27, 2);
                id_of_8(&mut __tmp_27)
            }))
        } {
            'for_body: {
                assert!(((count_4()) == (((2) * (i)) + (2))));
            }
            {
                let mut __tmp_28: Tracked = ZeroInitialization::zero_init();
                i += ({
                    Tracked::constructor_1(&raw mut __tmp_28, 1);
                    id_of_8(&mut __tmp_28)
                })
            };
        }
    }
    assert!(((count_4()) == (6)));
}
pub unsafe fn alive_in_return_34() -> bool {
    return ({
        let mut __tmp_29: Tracked = ZeroInitialization::zero_init();
        (({
            Tracked::constructor_1(&raw mut __tmp_29, 1);
            id_of_8(&mut __tmp_29)
        }) == (1))
    }) && ((count_4()) == (0));
}
pub unsafe fn test_35() {
    reset_3();
    assert!(alive_in_return_34());
    assert!(((count_4()) == (1)));
}
pub unsafe fn seen_by_36(tracked: *const Tracked) -> i32 {
    return count_4();
}
pub unsafe fn test_37() {
    reset_3();
    let mut alive: bool = ({
        let mut __tmp_30: Tracked = ZeroInitialization::zero_init();
        (({
            Tracked::constructor_1(&raw mut __tmp_30, 1);
            seen_by_36(&mut __tmp_30)
        }) == (0))
    }) && ((count_4()) == (0));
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
                    let mut __tmp_31: Tracked = ZeroInitialization::zero_init();
                    ({
                        Tracked::constructor_1(&raw mut __tmp_31, 1);
                        id_of_8(&mut __tmp_31)
                    })
                },
                seen: count_4(),
            }
        }
    }
}
pub unsafe fn test_38() {
    reset_3();
    let mut wrapper: p4_mem_initializer_Wrapper = <p4_mem_initializer_Wrapper>::default();
    assert!(((wrapper.id) == (1)) && ((wrapper.seen) == (1)));
}
pub unsafe fn test_39() {
    reset_3();
    switch!(match {
        let mut __tmp_32: Tracked = ZeroInitialization::zero_init();
        ({
            Tracked::constructor_1(&raw mut __tmp_32, 1);
            id_of_8(&mut __tmp_32)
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
            let mut __tmp_33: Tracked = ZeroInitialization::zero_init();
            ({
                Tracked::constructor_1(&raw mut __tmp_33, 2);
                id_of_8(&mut __tmp_33)
            })
        };
        if (id != 0) {
            assert!(((id) == (2)) && ((count_4()) == (2)));
        }
    }
    {
        let mut id: i32 = {
            let mut __tmp_34: Tracked = ZeroInitialization::zero_init();
            ({
                Tracked::constructor_1(&raw mut __tmp_34, 3);
                id_of_8(&mut __tmp_34)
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
            let mut __tmp_35: Tracked = ZeroInitialization::zero_init();
            (({
                Tracked::constructor_1(&raw mut __tmp_35, iterations);
                id_of_8(&mut __tmp_35)
            }) < (2))
        })
    {
        __do_while = false;
        iterations.prefix_inc();
    }
    assert!(((iterations) == (2)) && ((count_4()) == (5)));
}
pub unsafe fn test_40() {
    let mut round: i32 = 0_i32;
    goto_block!({
        '__entry: {
            reset_3();
            round = 0;
        }
        'again: {
            let mut alive: bool = ({
                let mut __tmp_36: Tracked = ZeroInitialization::zero_init();
                (({
                    Tracked::constructor_1(&raw mut __tmp_36, round);
                    id_of_8(&mut __tmp_36)
                }) == (round))
            }) && ((count_4()) == (round));
            assert!(alive);
            if ((*round.prefix_inc()) < (2)) {
                goto!('again);
            }
            assert!(((count_4()) == (2)));
        }
    });
}
pub unsafe fn test_41() {
    reset_3();
    let mut values: [i32; 2] = {
        let mut __tmp_37: Tracked = ZeroInitialization::zero_init();
        [
            ({
                Tracked::constructor_1(&raw mut __tmp_37, 1);
                id_of_8(&mut __tmp_37)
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
pub struct p4_default_member_initializer_of_aggregate_Aggregate {
    pub id: i32,
    pub seen: i32,
}
impl p4_default_member_initializer_of_aggregate_Aggregate {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p4_default_member_initializer_of_aggregate_Aggregate {
    fn default() -> Self {
        unsafe {
            p4_default_member_initializer_of_aggregate_Aggregate {
                id: {
                    let mut __tmp_38: Tracked = ZeroInitialization::zero_init();
                    ({
                        Tracked::constructor_1(&raw mut __tmp_38, 1);
                        id_of_8(&mut __tmp_38)
                    })
                },
                seen: count_4(),
            }
        }
    }
}
pub unsafe fn test_42() {
    reset_3();
    let mut aggregate: p4_default_member_initializer_of_aggregate_Aggregate =
        p4_default_member_initializer_of_aggregate_Aggregate {
            id: {
                let mut __tmp_39: Tracked = ZeroInitialization::zero_init();
                ({
                    Tracked::constructor_1(&raw mut __tmp_39, 1);
                    id_of_8(&mut __tmp_39)
                })
            },
            seen: count_4(),
        };
    assert!((((aggregate.id) == (1)) && ((aggregate.seen) == (0))) && ((count_4()) == (1)));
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
                    let mut __tmp_40: Tracked = ZeroInitialization::zero_init();
                    ({
                        Tracked::constructor_1(&raw mut __tmp_40, 1);
                        id_of_8(&mut __tmp_40)
                    })
                },
                seen: count_4(),
            }
        }
    }
}
pub unsafe fn test_43() {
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
            let mut __tmp_41: Tracked = ZeroInitialization::zero_init();
            p4_array_initializer_default_arguments_Element::constructor_1(
                this,
                LvalueRef::bind({
                    Tracked::constructor_1(&raw mut __tmp_41, 1);
                    &mut __tmp_41
                }),
            )
        };
    }
}
pub unsafe fn test_44() {
    reset_3();
    let mut elements: [p4_array_initializer_default_arguments_Element; 2] =
        ZeroInitialization::zero_init();
    {
        let mut __tmp_42: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_43: Tracked = ZeroInitialization::zero_init();
        {
            p4_array_initializer_default_arguments_Element::constructor_1(
                &raw mut (*&raw mut elements)[0],
                LvalueRef::bind({
                    Tracked::constructor_1(&raw mut __tmp_42, 1);
                    &mut __tmp_42
                }),
            );
            p4_array_initializer_default_arguments_Element::constructor_1(
                &raw mut (*&raw mut elements)[1],
                LvalueRef::bind({
                    Tracked::constructor_1(&raw mut __tmp_43, 1);
                    &mut __tmp_43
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
pub unsafe fn test_45() {
    reset_3();
    object!(direct, p4_constructor_argument_Wrapper, |direct| {
        let mut __tmp_44: Tracked = ZeroInitialization::zero_init();
        p4_constructor_argument_Wrapper::constructor_1(
            direct,
            LvalueRef::bind({
                Tracked::constructor_1(&raw mut __tmp_44, 1);
                &mut __tmp_44
            }),
        )
    });
    assert!((((direct.id) == (1)) && ((direct.seen) == (0))) && ((count_4()) == (1)));
    object!(copied, p4_constructor_argument_Wrapper, |copied| {
        let mut __tmp_45: Tracked = ZeroInitialization::zero_init();
        p4_constructor_argument_Wrapper::constructor_1(
            copied,
            LvalueRef::bind({
                Tracked::constructor_1(&raw mut __tmp_45, 2);
                &mut __tmp_45
            }),
        )
    });
    assert!((((copied.id) == (2)) && ((copied.seen) == (1))) && ((count_4()) == (2)));
}
pub unsafe fn test_46() {
    reset_3();
    let mut run: FnPtr<fn() -> bool> = FnPtr::<fn() -> bool>::new(|| -> bool {
        unsafe {
            return ({
                let mut __tmp_46: Tracked = ZeroInitialization::zero_init();
                (({
                    Tracked::constructor_1(&raw mut __tmp_46, 1);
                    id_of_8(&mut __tmp_46)
                }) == (1))
            }) && ((count_4()) == (0));
        }
    });
    let mut inner: bool = (run.call()) && ((count_4()) == (1));
    assert!(inner);
}
pub unsafe fn test_47() {
    reset_3();
    let mut id: FnPtr<fn(*const Tracked) -> i32> =
        FnPtr::<fn(*const Tracked) -> i32>::new(|tracked: *const Tracked| -> i32 {
            unsafe {
                return (*tracked).id;
            }
        });
    let mut alive: bool = ({
        let mut __tmp_47: Tracked = ZeroInitialization::zero_init();
        (({
            Tracked::constructor_1(&raw mut __tmp_47, 1);
            id.call(&mut __tmp_47)
        }) == (1))
    }) && ((count_4()) == (0));
    assert!(alive);
    assert!(((count_4()) == (1)));
}
pub unsafe fn test_48() {
    reset_3();
    let mut sum: i32 = {
        let mut __tmp_48: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_49: Tracked = ZeroInitialization::zero_init();
        ({
            Tracked::constructor_1(&raw mut __tmp_48, 1);
            Tracked::constructor_1(&raw mut __tmp_49, 2);
            operator_add_6(&mut __tmp_48, &mut __tmp_49)
        })
    };
    assert!(((sum) == (3)) && ((count_4()) == (2)));
    reset_3();
    let mut alive: bool = ({
        let mut __tmp_51: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_53: Tracked = ZeroInitialization::zero_init();
        (((*match (
            ({
                Tracked::constructor_1(&raw mut __tmp_51, 1);
                &mut __tmp_51
            } as *const Tracked),
            ({
                Tracked::constructor_1(&raw mut __tmp_53, 2);
                &mut __tmp_53
            } as *const Tracked),
        ) {
            (__tmp_50, __tmp_52) => {
                let __a: *const _ = __tmp_50;
                let __b: *const _ = __tmp_52;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            }
        })
        .id) == (2))
    }) && ((count_4()) == (0));
    assert!(alive);
    assert!(((count_4()) == (2)));
    reset_3();
    {
        object!(values, CxxVector<Tracked>, |values| {
            DefaultConstructible::default_constructor((values))
        });
        CxxVector::reserve((&mut values).bind_lvalue(), 1_usize);
        {
            let mut __tmp_54: Tracked = ZeroInitialization::zero_init();
            CxxVector::push_back_rvalue(
                (&mut values).bind_lvalue(),
                ({
                    Tracked::constructor_1(&raw mut __tmp_54, 3);
                    &mut __tmp_54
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
            let mut __tmp_55: i32;
            CxxVector::push_back_rvalue(
                (&mut numbers).bind_lvalue(),
                ({
                    __tmp_55 = 5;
                    &mut __tmp_55
                })
                .bind_rvalue(),
            )
        };
        assert!(((*CxxVector::element((&mut numbers).bind_lvalue(), 0_usize)) == (5)));
    }
    assert!(((count_4()) == (2)));
}
pub unsafe fn test_49(mut flag: bool) {
    reset_3();
    let mut late: bool = (((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_2))
        == (0))
        && ({
            let mut __tmp_56: Tracked = ZeroInitialization::zero_init();
            (({
                Tracked::constructor_1(&raw mut __tmp_56, 1);
                id_of_8(&mut __tmp_56)
            }) == (1))
        }))
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_2)) == (1));
    assert!(late);
    let mut seen: i32 = {
        let mut __tmp_57: Tracked = ZeroInitialization::zero_init();
        if flag {
            ({
                Tracked::constructor_1(&raw mut __tmp_57, 2);
                id_of_8(&mut __tmp_57)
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
pub unsafe fn test_50(mut flag: bool) {
    reset_3();
    let mut id: i32 = {
        let mut __tmp_58: Tracked = ZeroInitialization::zero_init();
        (*{
            if flag {
                make_7(&raw mut __tmp_58, 1);
            } else {
                make_7(&raw mut __tmp_58, 2);
            };
            &mut __tmp_58
        })
        .id
    };
    assert!(
        (((id) == (1)) && ((count_4()) == (1)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1))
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
pub unsafe fn test_51() {
    reset_3();
    let mut receiver: p4_member_function_and_pointer_arguments_Receiver =
        <p4_member_function_and_pointer_arguments_Receiver>::default();
    let mut alive: bool = ({
        let mut __tmp_59: Tracked = ZeroInitialization::zero_init();
        (({
            Tracked::constructor_1(&raw mut __tmp_59, 1);
            p4_member_function_and_pointer_arguments_Receiver::id_of(
                &raw const receiver,
                &mut __tmp_59,
            )
        }) == (1))
    }) && ((count_4()) == (0));
    assert!((alive) && ((count_4()) == (1)));
    let mut pointer: Option<unsafe fn(*const Tracked) -> i32> = Some(id_of_8);
    alive = ({
        let mut __tmp_60: Tracked = ZeroInitialization::zero_init();
        (({
            Tracked::constructor_1(&raw mut __tmp_60, 2);
            (pointer).unwrap()(&mut __tmp_60)
        }) == (2))
    }) && ((count_4()) == (1));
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
pub unsafe fn test_52() {
    reset_3();
    let mut wrapper: *mut p4_new_expression_argument_Wrapper = {
        let __p: *mut p4_new_expression_argument_Wrapper =
            Box::leak(Box::new(<p4_new_expression_argument_Wrapper>::zero_init()));
        {
            let mut __tmp_61: Tracked = ZeroInitialization::zero_init();
            p4_new_expression_argument_Wrapper::constructor_1(
                __p,
                LvalueRef::bind({
                    Tracked::constructor_1(&raw mut __tmp_61, 1);
                    &mut __tmp_61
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
pub unsafe fn once_53() -> bool {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut alive_54));
}
pub unsafe fn test_55() {
    reset_3();
    assert!((once_53()) && ((count_4()) == (1)));
    assert!(
        ((once_53()) && ((count_4()) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_2)) == (1))
    );
}
static mut alive_54: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe {
    ({
        let mut __tmp_62: Tracked = ZeroInitialization::zero_init();
        (({
            Tracked::constructor_1(&raw mut __tmp_62, 1);
            id_of_8(&mut __tmp_62)
        }) == (1))
    }) && ((count_4()) == (0))
});
pub static mut alive_56: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe {
    ({
        let mut __tmp_63: Tracked = ZeroInitialization::zero_init();
        (({
            Tracked::constructor_1(&raw mut __tmp_63, 1);
            id_of_8(&mut __tmp_63)
        }) == (1))
    }) && ((count_4()) == (0))
});
pub static mut seen_57: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { count_4() });
pub unsafe fn test_58() {
    assert!(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut alive_56))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut seen_57)) == (1))
    );
}
pub unsafe fn test_59() {
    reset_3();
    let mut alive: bool = ({
        let mut __tmp_64: Tracked = ZeroInitialization::zero_init();
        (({
            Source::to_Tracked(&Source { id: 1 }, &raw mut __tmp_64);
            id_of_8(&mut __tmp_64)
        }) == (1))
    }) && ((count_4()) == (0));
    assert!((alive) && ((count_4()) == (2)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize]) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (-1_i32))
    );
    alive = ({
        let mut __tmp_65: Tracked = ZeroInitialization::zero_init();
        (({
            Tracked::constructor_1(&raw mut __tmp_65, 2);
            id_of_8(&mut __tmp_65)
        }) == (2))
    }) && ((count_4()) == (2));
    assert!(
        ((alive) && ((count_4()) == (3)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(2) as usize])
                == (2))
    );
}
pub unsafe fn test_60() {
    reset_3();
    object!(target, Tracked::constructor_1(0));
    {
        let mut __tmp_66: Tracked = ZeroInitialization::zero_init();
        ({
            make_7(&raw mut __tmp_66, 1);
            assign!(target = __tmp_66)
        })
    };
    assert!(
        (((target.id) == (1)) && ((count_4()) == (1)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1))
    );
    {
        let mut __tmp_67: Tracked = ZeroInitialization::zero_init();
        ({
            Tracked::constructor_1(&raw mut __tmp_67, 2);
            assign!(target = __tmp_67)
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
pub unsafe fn build_61() -> p4_return_order_Snapshot {
    object!(local, Tracked::constructor_1(1));
    return {
        let mut __tmp_68: Tracked = ZeroInitialization::zero_init();
        {
            let mut __v: p4_return_order_Snapshot = ZeroInitialization::zero_init();
            p4_return_order_Snapshot::constructor_1(
                &raw mut __v,
                LvalueRef::bind({
                    Tracked::constructor_1(&raw mut __tmp_68, 2);
                    &mut __tmp_68
                }),
            );
            __v
        }
    };
}
pub unsafe fn test_62() {
    reset_3();
    let mut snapshot: p4_return_order_Snapshot = build_61();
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
pub unsafe fn test_63() {
    reset_3();
    if {
        let mut __tmp_69: p4_contextual_conversion_Truthy = ZeroInitialization::zero_init();
        p4_contextual_conversion_Truthy::to_bool(
            &(*({
                {
                    Tracked::constructor_1(&raw mut (*&raw mut __tmp_69).tracked, 1);
                };
                &mut __tmp_69
            })),
        )
    } {
        assert!(((count_4()) == (1)));
    } else {
        assert!(false);
    }
}
pub unsafe fn test_64() {
    reset_3();
    let mut id: i32 = lambda!(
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
    .call();
    assert!(((id) == (1)) && ((count_4()) == (1)));
    let mut alive: bool = (lambda!(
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
    .call())
        && ((count_4()) == (1));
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
            let mut __tmp_70: Tracked = ZeroInitialization::zero_init();
            p5_default_argument_of_array_element_Element::constructor_1(
                this,
                LvalueRef::bind({
                    Tracked::constructor_1(&raw mut __tmp_70, 1);
                    &mut __tmp_70
                }),
            )
        };
    }
}
pub unsafe fn test_65() {
    reset_3();
    let mut elements: [p5_default_argument_of_array_element_Element; 2] =
        ZeroInitialization::zero_init();
    {
        let mut __tmp_72: Tracked = ZeroInitialization::zero_init();
        for __tmp_71 in 0..2 {
            p5_default_argument_of_array_element_Element::constructor_1(
                &raw mut (*&raw mut elements)[__tmp_71],
                LvalueRef::bind({
                    Tracked::constructor_1(&raw mut __tmp_72, 1);
                    &mut __tmp_72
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
#[derive(
    TypeTraits, CppRecord, Destructible, Memberwise, MoveConstructible, MoveAssignable, Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<Const<p5_default_argument_of_array_copy_Element >>, LvalueRef<Const<Tracked >>)]
pub struct p5_default_argument_of_array_copy_Element {
    pub seen: i32,
}
impl p5_default_argument_of_array_copy_Element {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<p5_default_argument_of_array_copy_Element>>,
        tracked: LvalueRef<Const<Tracked>>,
    ) {
        let other = (other.as_ptr() as *const p5_default_argument_of_array_copy_Element);
        let tracked = (tracked.as_ptr() as *const Tracked);
        (&raw mut (*this).seen).write(count_4());
    }
}
impl Default for p5_default_argument_of_array_copy_Element {
    fn default() -> Self {
        unsafe { p5_default_argument_of_array_copy_Element { seen: -1_i32 } }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct p5_default_argument_of_array_copy_Box {
    pub elements: [p5_default_argument_of_array_copy_Element; 2],
}
impl p5_default_argument_of_array_copy_Box {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p5_default_argument_of_array_copy_Box {
    fn default() -> Self {
        unsafe {
            p5_default_argument_of_array_copy_Box {
                elements: std::array::from_fn::<_, 2, _>(|_| {
                    <p5_default_argument_of_array_copy_Element>::default()
                }),
            }
        }
    }
}
pub unsafe fn test_66() {
    let mut box_: p5_default_argument_of_array_copy_Box =
        <p5_default_argument_of_array_copy_Box>::default();
    reset_3();
    object!(copy, p5_default_argument_of_array_copy_Box, |copy| {
        <p5_default_argument_of_array_copy_Box as CopyConstructible>::copy_constructor(
            copy,
            LvalueRef::bind(&box_),
        )
    });
    assert!(
        ((copy.elements[(0) as usize].seen) == (0)) && ((copy.elements[(1) as usize].seen) == (1))
    );
    assert!(((count_4()) == (2)));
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
            let mut __tmp_73: Tracked = ZeroInitialization::zero_init();
            p5_default_argument_of_new_array_Element::constructor_1(
                this,
                LvalueRef::bind({
                    Tracked::constructor_1(&raw mut __tmp_73, 1);
                    &mut __tmp_73
                }),
            )
        };
    }
}
pub unsafe fn test_67() {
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
                let mut __tmp_74: Tracked = ZeroInitialization::zero_init();
                p5_default_argument_of_new_array_Element::constructor_1(
                    &raw mut __p[__i],
                    LvalueRef::bind({
                        Tracked::constructor_1(&raw mut __tmp_74, 1);
                        &mut __tmp_74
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
#[repr(C)]
#[derive(
    TypeTraits, CppRecord, Destructible, Memberwise, MoveConstructible, MoveAssignable, Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<Const<p5_default_argument_of_array_capture_Element >>, LvalueRef<Const<Tracked >>)]
pub struct p5_default_argument_of_array_capture_Element {
    pub seen: i32,
}
impl p5_default_argument_of_array_capture_Element {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<p5_default_argument_of_array_capture_Element>>,
        tracked: LvalueRef<Const<Tracked>>,
    ) {
        let other = (other.as_ptr() as *const p5_default_argument_of_array_capture_Element);
        let tracked = (tracked.as_ptr() as *const Tracked);
        (&raw mut (*this).seen).write(count_4());
    }
}
impl Default for p5_default_argument_of_array_capture_Element {
    fn default() -> Self {
        unsafe { p5_default_argument_of_array_capture_Element { seen: -1_i32 } }
    }
}
pub unsafe fn test_68() {
    let mut elements: [p5_default_argument_of_array_capture_Element; 2] =
        std::array::from_fn::<_, 2, _>(|_| {
            <p5_default_argument_of_array_capture_Element>::default()
        });
    reset_3();
    let mut capture: FnPtr<fn() -> i32> = {
        let mut __tmp_76: Tracked = ZeroInitialization::zero_init();
        lambda!(
            {
                let elements: [p5_default_argument_of_array_capture_Element; 2] = {
                    let mut __v: [p5_default_argument_of_array_capture_Element; 2] =
                        ZeroInitialization::zero_init();
                    for __tmp_75 in 0..2 {
                        p5_default_argument_of_array_capture_Element::constructor_2(
                            &raw mut (*&raw mut __v)[__tmp_75],
                            LvalueRef::bind(&elements[(__tmp_75)]),
                            LvalueRef::bind({
                                Tracked::constructor_1(&raw mut __tmp_76, 1);
                                &mut __tmp_76
                            }),
                        );
                    }
                    __v
                };
            },
            || -> i32 {
                return (((elements[(0) as usize].seen) * (10)) + (elements[(1) as usize].seen));
            }
        )
    };
    assert!(((capture.call()) == (1)) && ((count_4()) == (2)));
}
pub unsafe fn test_69() {
    reset_3();
    {
        let mut __tmp_77: Tracked = ZeroInitialization::zero_init();
        let bound: *const Tracked = {
            Tracked::constructor_1(&raw mut __tmp_77, 1);
            &mut __tmp_77
        };
        assert!(((count_4()) == (0)) && (((*bound).id) == (1)));
    }
    assert!(
        ((count_4()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultInitializable, Copyable, Constructors)]
#[constructor(constructor_1, i32)]
pub struct p6_base_subobject_extends_Derived {}
impl p6_base_subobject_extends_Derived {
    pub unsafe fn constructor_1(this: *mut Self, mut id: i32) {}
}
operators!(
    p6_base_subobject_extends_Derived,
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
pub unsafe fn test_70() {
    reset_3();
    {
        let mut __tmp_78: p6_base_subobject_extends_Derived = ZeroInitialization::zero_init();
        let base: *const Tracked = {
            p6_base_subobject_extends_Derived::constructor_1(&raw mut __tmp_78, 1);
            &mut __tmp_78
        };
        assert!(((count_4()) == (0)) && (((*base).id) == (1)));
    }
    assert!(((count_4()) == (1)));
}
pub unsafe fn test_71() {
    reset_3();
    {
        let mut __tmp_79: Tracked = ZeroInitialization::zero_init();
        let constant: *const Tracked = &(*({
            Tracked::constructor_1(&raw mut __tmp_79, 1);
            &mut __tmp_79
        }));
        let mut __tmp_80: Tracked = ZeroInitialization::zero_init();
        let dynamic: *const Tracked = &(*({
            Tracked::constructor_1(&raw mut __tmp_80, 2);
            &mut __tmp_80
        }));
        let mut __tmp_81: Tracked = ZeroInitialization::zero_init();
        let reinterpreted: *const Tracked = &(*({
            Tracked::constructor_1(&raw mut __tmp_81, 3);
            &mut __tmp_81
        }));
        let mut __tmp_82: Tracked = ZeroInitialization::zero_init();
        let explicit_conversion: *const Tracked = &(*({
            Tracked::constructor_1(&raw mut __tmp_82, 4);
            &mut __tmp_82
        }));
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
pub unsafe fn test_72() {
    reset_3();
    {
        let mut list: CxxInitializerList<Tracked> = CxxInitializerList::new({
            let mut __v: [Tracked; 2] = ZeroInitialization::zero_init();
            {
                Tracked::constructor_1(&raw mut (*&raw mut __v)[0], 1);
                Tracked::constructor_1(&raw mut (*&raw mut __v)[1], 2);
            };
            __v
        });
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
pub unsafe fn test_73() {
    reset_3();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                let mut __tmp_83: Tracked = ZeroInitialization::zero_init();
                let bound: *const Tracked = {
                    Tracked::constructor_1(&raw mut __tmp_83, i);
                    &mut __tmp_83
                };
                assert!(((count_4()) == (i)) && (((*bound).id) == (i)));
            }
            i.prefix_inc();
        }
    }
    assert!(((count_4()) == (2)));
}
pub unsafe fn leave_early_74() -> i32 {
    let mut __tmp_84: Tracked = ZeroInitialization::zero_init();
    let bound: *const Tracked = {
        Tracked::constructor_1(&raw mut __tmp_84, 2);
        &mut __tmp_84
    };
    if (((*bound).id) == (2)) {
        return count_4();
    }
    return -1_i32;
}
pub unsafe fn test_75() {
    goto_block!({
        '__entry: {
            reset_3();
            'loop_: while true {
                let mut __tmp_85: Tracked = ZeroInitialization::zero_init();
                let bound: *const Tracked = {
                    Tracked::constructor_1(&raw mut __tmp_85, 1);
                    &mut __tmp_85
                };
                if (((*bound).id) == (1)) {
                    break;
                };
            }
            assert!(((count_4()) == (1)));
            assert!(((leave_early_74()) == (1)) && ((count_4()) == (2)));
            {
                let mut __tmp_86: Tracked = ZeroInitialization::zero_init();
                let bound: *const Tracked = {
                    Tracked::constructor_1(&raw mut __tmp_86, 3);
                    &mut __tmp_86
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
pub unsafe fn test_76() {
    reset_3();
    {
        let mut __tmp_87: Tracked = ZeroInitialization::zero_init();
        let bound: *const Tracked = {
            Tracked::constructor_1(&raw mut __tmp_87, 1);
            &mut __tmp_87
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
pub unsafe fn test_77() {
    reset_3();
    {
        let mut __tmp_88: Tracked = ZeroInitialization::zero_init();
        let converted: *const Tracked = {
            Source::to_Tracked(&Source { id: 1 }, &raw mut __tmp_88);
            &mut __tmp_88
        };
        assert!(
            (((count_4()) == (1))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                    == (-1_i32)))
                && (((*converted).id) == (1))
        );
        let mut __tmp_89: Tracked = ZeroInitialization::zero_init();
        let constructed: *const Tracked = {
            Tracked::constructor_1(&raw mut __tmp_89, 2);
            &mut __tmp_89
        };
        let mut __tmp_90: Tracked = ZeroInitialization::zero_init();
        let listed: *const Tracked = {
            Tracked::constructor_1(&raw mut __tmp_90, 3);
            &mut __tmp_90
        };
        let mut __tmp_91: f64;
        let widened: *const f64 = {
            __tmp_91 = 4_f64;
            &mut __tmp_91
        };
        let mut narrow: i32 = 5;
        let mut __tmp_92: i64;
        let copied: *const i64 = {
            __tmp_92 = (narrow as i64);
            &mut __tmp_92
        };
        narrow = 6;
        let mut bits: p6_1_converted_initializer_Bits =
            p6_1_converted_initializer_Bits { field: 7 };
        let mut __tmp_93: i32;
        let field: *const i32 = {
            __tmp_93 = bits.field;
            &mut __tmp_93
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
pub unsafe fn test_78() {
    reset_3();
    {
        let mut __tmp_94: Tracked = ZeroInitialization::zero_init();
        let __decomp_79: *const Tracked = {
            make_7(&raw mut __tmp_94, 1);
            &mut __tmp_94
        };
        object!(__decomp_80, Tracked, |__decomp_80| make_7(__decomp_80, 2,));
        assert!(
            (((count_4()) == (0)) && (((*__decomp_79).id) == (1))) && ((__decomp_80.id) == (2))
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
pub unsafe fn test_81() {
    reset_3();
    {
        let mut __tmp_95: Tracked = ZeroInitialization::zero_init();
        let id: *const i32 = &(*({
            Tracked::constructor_1(&raw mut __tmp_95, 1);
            &mut __tmp_95
        }))
        .id;
        assert!(((count_4()) == (0)) && ((*id) == (1)));
    }
    assert!(
        ((count_4()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1))
    );
}
pub unsafe fn test_82(mut flag: bool) {
    reset_3();
    {
        let mut __tmp_96: Tracked = ZeroInitialization::zero_init();
        let parenthesized: *const Tracked = {
            Tracked::constructor_1(&raw mut __tmp_96, 1);
            &mut __tmp_96
        };
        let element: *const Tracked = &{
            let mut __v: [Tracked; 2] = ZeroInitialization::zero_init();
            {
                Tracked::constructor_1(&raw mut (*&raw mut __v)[0], 2);
                Tracked::constructor_1(&raw mut (*&raw mut __v)[1], 3);
            };
            __v
        }[(0) as usize];
        let mut __tmp_97: Tracked = ZeroInitialization::zero_init();
        let member: *const i32 = &(*(&mut (*({
            Tracked::constructor_1(&raw mut __tmp_97, 4);
            &mut __tmp_97
        })) as *mut Tracked)
            .wrapping_byte_offset(
                (DataMemberPointer::from_offset(::std::mem::offset_of!(Tracked, id) as isize))
                    .offset(),
            )
            .cast::<i32>());
        let mut __tmp_98: Tracked = ZeroInitialization::zero_init();
        let cast: *const Tracked = &(*({
            Tracked::constructor_1(&raw mut __tmp_98, 5);
            &mut __tmp_98
        }));
        let mut __tmp_99: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_100: Tracked = ZeroInitialization::zero_init();
        let chosen: *mut Tracked = &mut if flag {
            (*({
                Tracked::constructor_1(&raw mut __tmp_99, 6);
                &mut __tmp_99
            }))
        } else {
            (*({
                Tracked::constructor_1(&raw mut __tmp_100, 7);
                &mut __tmp_100
            }))
        };
        let mut __tmp_101: Tracked = ZeroInitialization::zero_init();
        let last: *mut Tracked = &mut (*({
            0;
            {
                Tracked::constructor_1(&raw mut __tmp_101, 8);
                &mut __tmp_101
            }
        }));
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
pub unsafe fn test_83() {
    reset_3();
    {
        let mut __tmp_103: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_102: p6_recursive_extension_Holder;
        let holder: *const p6_recursive_extension_Holder = {
            __tmp_102 = p6_recursive_extension_Holder {
                tracked: {
                    Tracked::constructor_1(&raw mut __tmp_103, 1);
                    &mut __tmp_103
                },
            };
            &mut __tmp_102
        };
        assert!(((count_4()) == (0)) && (((*(*holder).tracked).id) == (1)));
    }
    assert!(((count_4()) == (1)));
}
pub unsafe fn test_84() {
    reset_3();
    let mut alive: bool = ({
        let mut __tmp_104: Tracked = ZeroInitialization::zero_init();
        (((*({
            Tracked::constructor_1(&raw mut __tmp_104, 1);
            identity_9(&mut __tmp_104)
        }))
        .id) == (1))
    }) && ((count_4()) == (0));
    assert!(alive);
    assert!(
        ((count_4()) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize])
                == (1))
    );
}
pub unsafe fn take_85(tracked: *mut Tracked) -> i32 {
    return (*tracked).id;
}
pub unsafe fn test_86() {
    reset_3();
    let mut alive: bool = ({
        let mut __tmp_105: Tracked = ZeroInitialization::zero_init();
        (({
            Tracked::constructor_1(&raw mut __tmp_105, 1);
            take_85(&mut __tmp_105)
        }) == (1))
    }) && ((count_4()) == (0));
    assert!((alive) && ((count_4()) == (1)));
    alive = ({
        let mut __tmp_106: Tracked = ZeroInitialization::zero_init();
        ((take_85(
            &mut (*({
                Tracked::constructor_1(&raw mut __tmp_106, 2);
                &mut __tmp_106
            })),
        )) == (2))
    }) && ((count_4()) == (1));
    assert!((alive) && ((count_4()) == (2)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p6_10_parenthesized_aggregate_Holder {
    pub tracked: *const Tracked,
}
pub unsafe fn test_87() {
    reset_3();
    {
        let mut __tmp_107: p6_10_parenthesized_aggregate_Holder;
        let holder: *const p6_10_parenthesized_aggregate_Holder = {
            let mut __tmp_108: Tracked = ZeroInitialization::zero_init();
            {
                __tmp_107 = (*{
                    Tracked::constructor_1(&raw mut __tmp_108, 1);
                    &mut __tmp_108
                });
                &mut __tmp_107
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
pub unsafe fn test_88() {
    reset_3();
    let mut holder: *mut p6_12_new_initializer_Holder = {
        let mut __tmp_109: Tracked = ZeroInitialization::zero_init();
        (Box::leak(Box::new(p6_12_new_initializer_Holder {
            id: 1,
            tracked: {
                Tracked::constructor_1(&raw mut __tmp_109, 2);
                &mut __tmp_109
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
pub unsafe fn test_89() {
    reset_3();
    let mut sum: i32 = 0;
    let mut __tmp_110: p7_range_initializer_Holder = ZeroInitialization::zero_init();
    let __range1: *const [i32; 2] = &(*p7_range_initializer_Holder::self_(
        &(*({
            {
                Tracked::constructor_1(&raw mut (*&raw mut __tmp_110).tracked, 1);
                (&raw mut (*&raw mut __tmp_110).values).write([2, 3]);
            };
            &mut __tmp_110
        })),
    ))
    .values;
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
pub unsafe fn values_in_90(
    holder: *const p7_reference_argument_extended_Holder,
) -> *const [i32; 2] {
    return &(*holder).values;
}
pub unsafe fn test_91() {
    reset_3();
    let mut sum: i32 = 0;
    let __range1: *const [i32; 2] = {
        let mut __tmp_111: p7_reference_argument_extended_Holder = ZeroInitialization::zero_init();
        ({
            {
                Tracked::constructor_1(&raw mut (*&raw mut __tmp_111).tracked, 1);
                (&raw mut (*&raw mut __tmp_111).values).write([2, 3]);
            };
            values_in_90(&mut __tmp_111)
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
pub unsafe fn test_92() {
    reset_3();
    let mut sum: i32 = 0;
    let mut __tmp_112: CxxInitializerList<Tracked>;
    let __range1: *mut CxxInitializerList<Tracked> = {
        __tmp_112 = CxxInitializerList::new({
            let mut __v: [Tracked; 2] = ZeroInitialization::zero_init();
            {
                Tracked::constructor_1(&raw mut (*&raw mut __v)[0], 1);
                Tracked::constructor_1(&raw mut (*&raw mut __v)[1], 2);
            };
            __v
        });
        &mut __tmp_112
    };
    'loop_: for __begin1 in Iterator::new((*__range1).begin(), (*__range1).end()) {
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
pub unsafe fn values_of_93(
    holder: ParameterObject<p7_parameter_object_not_extended_Holder>,
) -> *const [i32; 2] {
    let holder = (holder.as_ptr() as *mut p7_parameter_object_not_extended_Holder);
    return &(*std::cell::LazyCell::force_mut(&mut *&raw mut values_94));
}
pub unsafe fn test_95() {
    reset_3();
    let mut sum: i32 = 0;
    let __range1: *const [i32; 2] = {
        let mut __tmp_113: p7_parameter_object_not_extended_Holder =
            ZeroInitialization::zero_init();
        ({
            {
                Tracked::constructor_1(&raw mut (*&raw mut __tmp_113).tracked, 1);
            };
            values_of_93(ParameterObject::bind(&mut __tmp_113))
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
static mut values_94: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [2, 3] });
pub unsafe fn test_96() {
    reset_3();
    let mut seen: i32 = {
        let mut __tmp_114: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_115: Tracked = ZeroInitialization::zero_init();
        ({
            Tracked::constructor_1(
                &raw mut __tmp_114,
                (({
                    Tracked::constructor_1(&raw mut __tmp_115, 1);
                    id_of_8(&mut __tmp_115)
                }) + (1)),
            );
            id_of_8(&mut __tmp_114)
        })
    };
    assert!(((seen) == (2)) && ((count_4()) == (2)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize]) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (1))
    );
}
pub unsafe fn test_97(mut flag: bool) {
    reset_3();
    let mut both: bool = ({
        let mut __tmp_116: Tracked = ZeroInitialization::zero_init();
        (({
            Tracked::constructor_1(&raw mut __tmp_116, 1);
            id_of_8(&mut __tmp_116)
        }) == (1))
    }) && ({
        let mut __tmp_117: Tracked = ZeroInitialization::zero_init();
        ((if flag {
            ({
                Tracked::constructor_1(&raw mut __tmp_117, 2);
                id_of_8(&mut __tmp_117)
            })
        } else {
            0
        }) == (2))
    });
    assert!((both) && ((count_4()) == (2)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(0) as usize]) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0))[(1) as usize])
                == (1))
    );
}
pub unsafe fn test_98() {
    reset_3();
    {
        object!(first, Tracked::constructor_1(1));
        let mut __tmp_118: Tracked = ZeroInitialization::zero_init();
        let bound: *const Tracked = {
            Tracked::constructor_1(&raw mut __tmp_118, 2);
            &mut __tmp_118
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
pub static mut order_99: std::cell::LazyCell<[i32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 3] });
pub static mut next_100: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut order_99))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut next_100)).postfix_inc()) as usize] =
            (*this).id;
        if (((*this).id) == (1)) {
            assert!(
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut next_100)) == (3))
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_99))
                        [(0) as usize])
                        == (3)))
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_99))[(1) as usize])
                        == (2))
            );
        }
    }
}
pub static mut first_101: std::cell::LazyCell<p8_extended_order_with_statics_Static> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: p8_extended_order_with_statics_Static =
                    ZeroInitialization::zero_init();
                p8_extended_order_with_statics_Static::constructor_1(&raw mut __v, 1);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut first_101))
            });
            __static
        }
    });
static mut __tmp_119: std::cell::LazyCell<p8_extended_order_with_statics_Static> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: p8_extended_order_with_statics_Static = ZeroInitialization::zero_init();
            p8_extended_order_with_statics_Static::constructor_1(&raw mut __v, 2);
            __v
        }
    });
pub static mut bound_102: std::cell::LazyCell<*const p8_extended_order_with_statics_Static> =
    std::cell::LazyCell::new(|| unsafe {
        std::cell::LazyCell::force_mut(&mut *&raw mut __tmp_119)
    });
pub static mut last_103: std::cell::LazyCell<p8_extended_order_with_statics_Static> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: p8_extended_order_with_statics_Static =
                    ZeroInitialization::zero_init();
                p8_extended_order_with_statics_Static::constructor_1(&raw mut __v, 3);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut last_103))
            });
            __static
        }
    });
pub unsafe fn test_104() {
    assert!(
        (((((*std::cell::LazyCell::force_mut(&mut *&raw mut first_101)).id) == (1))
            && (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut bound_102))).id) == (2)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut last_103)).id) == (3)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut next_100)) == (0))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_11();
    test_12();
    test_13();
    test_15();
    test_16();
    test_17();
    test_19();
    test_22();
    test_23();
    test_26(true);
    test_27(true);
    test_28(false);
    test_29();
    test_30();
    test_31();
    test_32();
    test_33();
    test_35();
    test_37();
    test_38();
    test_39();
    test_40();
    test_41();
    test_42();
    test_43();
    test_44();
    test_45();
    test_46();
    test_47();
    test_48();
    test_49(false);
    test_50(true);
    test_51();
    test_52();
    test_55();
    test_58();
    test_59();
    test_60();
    test_62();
    test_63();
    test_64();
    test_65();
    test_66();
    test_67();
    test_68();
    test_69();
    test_70();
    test_71();
    test_72();
    test_73();
    test_75();
    test_76();
    test_77();
    test_78();
    test_81();
    test_82(true);
    test_83();
    test_84();
    test_86();
    test_87();
    test_88();
    test_89();
    test_91();
    test_92();
    test_95();
    test_96();
    test_97(true);
    test_98();
    test_104();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const destroyed_0);
    std::cell::LazyCell::force(&*&raw const destructions_1);
    std::cell::LazyCell::force(&*&raw const constructions_2);
    std::cell::LazyCell::force(&*&raw const alive_56);
    std::cell::LazyCell::force(&*&raw const seen_57);
    std::cell::LazyCell::force(&*&raw const order_99);
    std::cell::LazyCell::force(&*&raw const next_100);
    std::cell::LazyCell::force(&*&raw const first_101);
    std::cell::LazyCell::force(&*&raw const bound_102);
    std::cell::LazyCell::force(&*&raw const last_103);
}

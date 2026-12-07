#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut copies_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(CppRecord, Destructible, Swappable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[constructor(constructor_2, i32)]
#[constructor(constructor_3, LvalueRef<Const<Tracked >>)]
#[constructor(constructor_4, RvalueRef<Tracked >)]
pub struct Tracked {
    pub v: i32,
}
impl Tracked {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: LvalueRef<Const<Tracked>>) {
        let o = (o.as_ptr() as *const Tracked);
        (&raw mut (*this).v).write((*o).v);
        PrefixIncrement::prefix_increment(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0))).bind_lvalue(),
        );
    }
    pub unsafe fn constructor_4(this: *mut Self, o: RvalueRef<Tracked>) {
        let o = (o.as_ptr() as *mut Tracked);
        (&raw mut (*this).v).write((*o).v);
    }
}
impl CopyAssignable for Tracked {
    unsafe fn copy_assign(this: *mut Self, o: LvalueRef<Const<Tracked>>) -> *mut Tracked {
        let o = (o.as_ptr() as *const Tracked);
        (*this).v = (*o).v;
        PrefixIncrement::prefix_increment(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0))).bind_lvalue(),
        );
        return &mut (*this);
    }
}
impl MoveAssignable for Tracked {
    unsafe fn move_assign(this: *mut Self, o: RvalueRef<Tracked>) -> *mut Tracked {
        let o = (o.as_ptr() as *mut Tracked);
        (*this).v = (*o).v;
        return &mut (*this);
    }
}
operators!(
    Tracked,
    is_less = |__lhs, __rhs| {
        ({
            let _a: *const Tracked = __lhs;
            operator_lt_1(_a, __rhs)
        })
    },
);
impl Default for Tracked {
    fn default() -> Self {
        unsafe { Tracked { v: 0 } }
    }
}
pub unsafe fn operator_lt_1(a: *const Tracked, b: *const Tracked) -> bool {
    return (((*a).v) < ((*b).v));
}
pub unsafe fn greater_2(a: *const Tracked, b: *const Tracked) -> bool {
    return (((*a).v) > ((*b).v));
}
#[repr(C)]
#[derive(CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Conversions)]
#[conversions(move)]
#[constructor(constructor_1, i32)]
pub struct MoveOnly {
    pub v: i32,
}
impl MoveOnly {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
}
operators!(
    MoveOnly,
    is_less = |__lhs, __rhs| {
        ({
            let _a: *const MoveOnly = __lhs;
            operator_lt_3(_a, __rhs)
        })
    },
);
pub unsafe fn operator_lt_3(a: *const MoveOnly, b: *const MoveOnly) -> bool {
    return (((*a).v) < ((*b).v));
}
#[repr(C)]
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct Bag {
    pub items: UnsafeCxxVector<Tracked>,
}
impl Bag {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).items).write({
            let mut __v: UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>> =
                ZeroInitialization::zero_init();
            DefaultConstructible::default_constructor(&raw mut __v);
            __v
        });
    }
}
operators!(
    Bag,
    is_equal = |__lhs, __rhs| {
        ({
            let _a: *const Bag = __lhs;
            operator_eq_4(_a, __rhs)
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            let _a: *const Bag = __lhs;
            operator_lt_5(_a, __rhs)
        })
    },
);
pub unsafe fn operator_lt_5(a: *const Bag, b: *const Bag) -> bool {
    return ((UnsafeCxxVector::size((&(*a).items).bind_lvalue_const()))
        < (UnsafeCxxVector::size((&(*b).items).bind_lvalue_const())));
}
pub unsafe fn operator_eq_4(a: *const Bag, b: *const Bag) -> bool {
    return ((UnsafeCxxVector::size((&(*a).items).bind_lvalue_const()))
        == (UnsafeCxxVector::size((&(*b).items).bind_lvalue_const())));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut arr: [Tracked; 5] = ZeroInitialization::zero_init();
    {
        Tracked::constructor_2(&raw mut (*&raw mut arr)[0], 3);
        Tracked::constructor_2(&raw mut (*&raw mut arr)[1], 1);
        Tracked::constructor_2(&raw mut (*&raw mut arr)[2], 4);
        Tracked::constructor_2(&raw mut (*&raw mut arr)[3], 1);
        Tracked::constructor_2(&raw mut (*&raw mut arr)[4], 5);
    };
    {
        let mut __tmp_0 = { arr.as_mut_ptr() };
        object!(__distance, isize, |__this| Subtraction::subtraction(
            __this,
            (&arr.as_mut_ptr().offset((5) as isize)).bind_lvalue_const(),
            (&__tmp_0).bind_lvalue_const()
        ));
        let __n: isize = move_constructed(&raw mut __distance);
        let __at = |__i: isize| -> *mut Tracked {
            Subscripting::subscripting((&__tmp_0).bind_lvalue_const(), (&__i).bind_lvalue_const())
                .as_ptr()
        };
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __at(__x) as *const Tracked;
            let __b = __at(__y) as *const Tracked;
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                std::cmp::Ordering::Less
            } else if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
            {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__at(__i), __v);
        }
    };
    assert!(
        (((((arr[(0) as usize].v) == (1)) && ((arr[(1) as usize].v) == (1)))
            && ((arr[(2) as usize].v) == (3)))
            && ((arr[(3) as usize].v) == (4)))
            && ((arr[(4) as usize].v) == (5))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut vec_: UnsafeCxxVector<Tracked> = {
        let mut __v: UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::reserve((&mut vec_).bind_lvalue(), 4_usize);
    {
        let mut __init: Tracked = {
            let mut __v: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut __v, 2);
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut vec_).bind_lvalue(),
            (RvalueRef::<Tracked>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        let mut __init: Tracked = {
            let mut __v: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut __v, 7);
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut vec_).bind_lvalue(),
            (RvalueRef::<Tracked>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        let mut __init: Tracked = {
            let mut __v: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut __v, 1);
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut vec_).bind_lvalue(),
            (RvalueRef::<Tracked>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        let mut __init: Tracked = {
            let mut __v: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut __v, 8);
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut vec_).bind_lvalue(),
            (RvalueRef::<Tracked>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        let mut __tmp_1 = { UnsafeCxxVector::begin((&mut vec_).bind_lvalue()) };
        object!(__distance, isize, |__this| Subtraction::subtraction(
            __this,
            (&UnsafeCxxVector::end((&mut vec_).bind_lvalue())).bind_lvalue_const(),
            (&__tmp_1).bind_lvalue_const()
        ));
        let __n: isize = move_constructed(&raw mut __distance);
        let __at = |__i: isize| -> *mut Tracked {
            Subscripting::subscripting((&__tmp_1).bind_lvalue_const(), (&__i).bind_lvalue_const())
                .as_ptr()
        };
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __at(__x) as *const Tracked;
            let __b = __at(__y) as *const Tracked;
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                std::cmp::Ordering::Less
            } else if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
            {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__at(__i), __v);
        }
    };
    assert!(
        (((((*UnsafeCxxVector::element((&mut vec_).bind_lvalue(), 0_usize)).v) == (1))
            && (((*UnsafeCxxVector::element((&mut vec_).bind_lvalue(), 1_usize)).v) == (2)))
            && (((*UnsafeCxxVector::element((&mut vec_).bind_lvalue(), 2_usize)).v) == (7)))
            && (((*UnsafeCxxVector::element((&mut vec_).bind_lvalue(), 3_usize)).v) == (8))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    {
        let mut __tmp_2 = { UnsafeCxxVector::begin((&mut vec_).bind_lvalue()) };
        object!(__distance, isize, |__this| Subtraction::subtraction(
            __this,
            (&UnsafeCxxVector::end((&mut vec_).bind_lvalue())).bind_lvalue_const(),
            (&__tmp_2).bind_lvalue_const()
        ));
        let __n: isize = move_constructed(&raw mut __distance);
        let __at = |__i: isize| -> *mut Tracked {
            Subscripting::subscripting((&__tmp_2).bind_lvalue_const(), (&__i).bind_lvalue_const())
                .as_ptr()
        };
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __at(__x) as *const _;
            let __b = __at(__y) as *const _;
            if (greater_2 as unsafe fn(*const Tracked, *const Tracked) -> bool).call(__a, __b) {
                std::cmp::Ordering::Less
            } else if (greater_2 as unsafe fn(*const Tracked, *const Tracked) -> bool)
                .call(__b, __a)
            {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__at(__i), __v);
        }
    };
    assert!(
        (((*UnsafeCxxVector::element((&mut vec_).bind_lvalue(), 0_usize)).v) == (8))
            && (((*UnsafeCxxVector::element((&mut vec_).bind_lvalue(), 3_usize)).v) == (1))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    {
        let mut __tmp_3 = { UnsafeCxxVector::begin((&mut vec_).bind_lvalue()) };
        object!(__distance, isize, |__this| Subtraction::subtraction(
            __this,
            (&UnsafeCxxVector::end((&mut vec_).bind_lvalue())).bind_lvalue_const(),
            (&__tmp_3).bind_lvalue_const()
        ));
        let __n: isize = move_constructed(&raw mut __distance);
        let __at = |__i: isize| -> *mut Tracked {
            Subscripting::subscripting((&__tmp_3).bind_lvalue_const(), (&__i).bind_lvalue_const())
                .as_ptr()
        };
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __at(__x) as *const _;
            let __b = __at(__y) as *const _;
            if FnPtr::<fn(*const Tracked, *const Tracked) -> bool>::new(
                |a: *const Tracked, b: *const Tracked| -> bool {
                    unsafe {
                        return (((*a).v) < ((*b).v));
                    }
                },
            )
            .call(__a, __b)
            {
                std::cmp::Ordering::Less
            } else if FnPtr::<fn(*const Tracked, *const Tracked) -> bool>::new(
                |a: *const Tracked, b: *const Tracked| -> bool {
                    unsafe {
                        return (((*a).v) < ((*b).v));
                    }
                },
            )
            .call(__b, __a)
            {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__at(__i), __v);
        }
    };
    assert!(
        (((*UnsafeCxxVector::element((&mut vec_).bind_lvalue(), 0_usize)).v) == (1))
            && (((*UnsafeCxxVector::element((&mut vec_).bind_lvalue(), 3_usize)).v) == (8))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    {
        let mut __tmp_4 = {
            {
                object!(__r, UnsafeRandomAccessIterator<Tracked>, |__this| {
                    Addition::addition(
                        __this,
                        (&mut { UnsafeCxxVector::begin((&mut vec_).bind_lvalue()) })
                            .bind_lvalue_const(),
                        (&1_isize).bind_lvalue_const(),
                    )
                });
                move_constructed(&raw mut __r)
            }
        };
        object!(__distance, isize, |__this| Subtraction::subtraction(
            __this,
            (&UnsafeCxxVector::end((&mut vec_).bind_lvalue())).bind_lvalue_const(),
            (&__tmp_4).bind_lvalue_const()
        ));
        let __n: isize = move_constructed(&raw mut __distance);
        let __at = |__i: isize| -> *mut Tracked {
            Subscripting::subscripting((&__tmp_4).bind_lvalue_const(), (&__i).bind_lvalue_const())
                .as_ptr()
        };
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __at(__x) as *const _;
            let __b = __at(__y) as *const _;
            if (greater_2 as unsafe fn(*const Tracked, *const Tracked) -> bool).call(__a, __b) {
                std::cmp::Ordering::Less
            } else if (greater_2 as unsafe fn(*const Tracked, *const Tracked) -> bool)
                .call(__b, __a)
            {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__at(__i), __v);
        }
    };
    assert!(
        ((((*UnsafeCxxVector::element((&mut vec_).bind_lvalue(), 0_usize)).v) == (1))
            && (((*UnsafeCxxVector::element((&mut vec_).bind_lvalue(), 1_usize)).v) == (8)))
            && (((*UnsafeCxxVector::element((&mut vec_).bind_lvalue(), 3_usize)).v) == (2))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut bags: [Bag; 3] = ZeroInitialization::zero_init();
    for __tmp_5 in 0..3 {
        Bag::constructor_1(&raw mut (*&raw mut bags)[__tmp_5]);
    }
    {
        let mut __init: Tracked = {
            let mut __v: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut __v, 1);
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut bags[(0) as usize].items).bind_lvalue(),
            (RvalueRef::<Tracked>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        let mut __init: Tracked = {
            let mut __v: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut __v, 2);
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut bags[(0) as usize].items).bind_lvalue(),
            (RvalueRef::<Tracked>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        let mut __init: Tracked = {
            let mut __v: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut __v, 3);
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut bags[(2) as usize].items).bind_lvalue(),
            (RvalueRef::<Tracked>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        let mut __tmp_6 = { bags.as_mut_ptr() };
        object!(__distance, isize, |__this| Subtraction::subtraction(
            __this,
            (&bags.as_mut_ptr().offset((3) as isize)).bind_lvalue_const(),
            (&__tmp_6).bind_lvalue_const()
        ));
        let __n: isize = move_constructed(&raw mut __distance);
        let __at = |__i: isize| -> *mut Bag {
            Subscripting::subscripting((&__tmp_6).bind_lvalue_const(), (&__i).bind_lvalue_const())
                .as_ptr()
        };
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __at(__x) as *const Bag;
            let __b = __at(__y) as *const Bag;
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                std::cmp::Ordering::Less
            } else if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
            {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__at(__i), __v);
        }
    };
    assert!(
        ((UnsafeCxxVector::empty((&mut bags[(0) as usize].items).bind_lvalue_const()))
            && ((UnsafeCxxVector::size((&mut bags[(1) as usize].items).bind_lvalue_const()))
                == (1_usize)))
            && ((UnsafeCxxVector::size((&mut bags[(2) as usize].items).bind_lvalue_const()))
                == (2_usize))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut bag_vec: UnsafeCxxVector<Bag> = {
        let mut __v: UnsafeCxxVector<Bag, UnsafeCxxStdAllocator<Bag>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, (3_usize,));
        __v
    };
    {
        let mut __init: Tracked = {
            let mut __v: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut __v, 4);
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut (*UnsafeCxxVector::element((&mut bag_vec).bind_lvalue(), 1_usize)).items)
                .bind_lvalue(),
            (RvalueRef::<Tracked>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        let mut __init: Tracked = {
            let mut __v: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut __v, 5);
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut (*UnsafeCxxVector::element((&mut bag_vec).bind_lvalue(), 1_usize)).items)
                .bind_lvalue(),
            (RvalueRef::<Tracked>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        let mut __init: Tracked = {
            let mut __v: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut __v, 6);
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut (*UnsafeCxxVector::element((&mut bag_vec).bind_lvalue(), 2_usize)).items)
                .bind_lvalue(),
            (RvalueRef::<Tracked>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        let mut __tmp_7 = { UnsafeCxxVector::begin((&mut bag_vec).bind_lvalue()) };
        object!(__distance, isize, |__this| Subtraction::subtraction(
            __this,
            (&UnsafeCxxVector::end((&mut bag_vec).bind_lvalue())).bind_lvalue_const(),
            (&__tmp_7).bind_lvalue_const()
        ));
        let __n: isize = move_constructed(&raw mut __distance);
        let __at = |__i: isize| -> *mut Bag {
            Subscripting::subscripting((&__tmp_7).bind_lvalue_const(), (&__i).bind_lvalue_const())
                .as_ptr()
        };
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __at(__x) as *const Bag;
            let __b = __at(__y) as *const Bag;
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                std::cmp::Ordering::Less
            } else if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
            {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__at(__i), __v);
        }
    };
    assert!(
        ((UnsafeCxxVector::empty(
            (&mut (*UnsafeCxxVector::element((&mut bag_vec).bind_lvalue(), 0_usize)).items)
                .bind_lvalue_const()
        )) && ((UnsafeCxxVector::size(
            (&mut (*UnsafeCxxVector::element((&mut bag_vec).bind_lvalue(), 1_usize)).items)
                .bind_lvalue_const()
        )) == (1_usize)))
            && (((*UnsafeCxxVector::element(
                (&mut (*UnsafeCxxVector::element((&mut bag_vec).bind_lvalue(), 2_usize)).items)
                    .bind_lvalue(),
                1_usize
            ))
            .v) == (5))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut {
            {
                let mut __tmp_9 = { UnsafeCxxVector::begin((&mut bag_vec).bind_lvalue()) };
                let mut __tmp_10 = { UnsafeCxxVector::end((&mut bag_vec).bind_lvalue()) };
                let mut __it = (__tmp_9).clone();
                while NotEqualComparable::is_not_equal(
                    (&__it).bind_lvalue_const(),
                    (&__tmp_10).bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection((&__it).bind_lvalue_const())
                        .as_ptr()
                        .bind_lvalue_const(),
                    (&bags[(1) as usize]).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                }
                __it
            }
        })
            .bind_lvalue_const(),
        (&mut {
            {
                object!(__r, UnsafeRandomAccessIterator<Bag>, |__this| {
                    Addition::addition(
                        __this,
                        (&mut { UnsafeCxxVector::begin((&mut bag_vec).bind_lvalue()) })
                            .bind_lvalue_const(),
                        (&1_isize).bind_lvalue_const(),
                    )
                });
                move_constructed(&raw mut __r)
            }
        })
            .bind_lvalue_const()
    ));
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut {
            {
                let mut __tmp_13 = { UnsafeCxxVector::begin((&mut bag_vec).bind_lvalue()) };
                let mut __tmp_14 = { UnsafeCxxVector::end((&mut bag_vec).bind_lvalue()) };
                let mut __best = __tmp_13.clone();
                if NotEqualComparable::is_not_equal(
                    (&__tmp_13).bind_lvalue_const(),
                    (&__tmp_14).bind_lvalue_const(),
                ) {
                    let mut __it = (__tmp_13).clone();
                    PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                    while NotEqualComparable::is_not_equal(
                        (&__it).bind_lvalue_const(),
                        (&__tmp_14).bind_lvalue_const(),
                    ) {
                        if LessThanComparable::is_less(
                            Indirection::indirection((&__best).bind_lvalue_const())
                                .as_ptr()
                                .bind_lvalue_const(),
                            Indirection::indirection((&__it).bind_lvalue_const())
                                .as_ptr()
                                .bind_lvalue_const(),
                        ) {
                            __best = __it.clone();
                        }
                        PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                    }
                }
                __best
            }
        })
            .bind_lvalue_const(),
        (&mut {
            {
                object!(__r, UnsafeRandomAccessIterator<Bag>, |__this| {
                    Addition::addition(
                        __this,
                        (&mut { UnsafeCxxVector::begin((&mut bag_vec).bind_lvalue()) })
                            .bind_lvalue_const(),
                        (&2_isize).bind_lvalue_const(),
                    )
                });
                move_constructed(&raw mut __r)
            }
        })
            .bind_lvalue_const()
    ));
    assert!(
        (({
            let __a: *const _ = &mut bags[(0) as usize];
            let __b: *const _ = &mut bags[(2) as usize];
            if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        }) == ((&mut bags[(0) as usize] as *mut Bag).cast_const()))
    );
    assert!(
        (({
            let __a: *const _ = &mut bags[(0) as usize];
            let __b: *const _ = &mut bags[(2) as usize];
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        }) == ((&mut bags[(2) as usize] as *mut Bag).cast_const()))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut bag_map: UnsafeMap<Bag, (Bag, i32)> = UnsafeMap::new();
    (*bag_map.subscript_move(
        &mut *UnsafeCxxVector::element((&mut bag_vec).bind_lvalue(), 2_usize),
        |__k| cpp_move!(__k),
        || 0_i32,
    )) = 2;
    (*bag_map.subscript_move(
        &mut *UnsafeCxxVector::element((&mut bag_vec).bind_lvalue(), 0_usize),
        |__k| cpp_move!(__k),
        || 0_i32,
    )) = 0;
    assert!(
        (((*Indirection::indirection(
            (&mut { bag_map.find(&bags[(2) as usize]) }).bind_lvalue_const()
        )
        .as_ptr())
        .1) == (2))
    );
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut { bag_map.find(&bags[(1) as usize]) }).bind_lvalue_const(),
        (&mut { bag_map.end() }).bind_lvalue_const()
    ));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut moves: UnsafeCxxVector<MoveOnly> = {
        let mut __v: UnsafeCxxVector<MoveOnly, UnsafeCxxStdAllocator<MoveOnly>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    {
        let mut __init: MoveOnly = {
            let mut __v: MoveOnly = ZeroInitialization::zero_init();
            MoveOnly::constructor_1(&raw mut __v, 3);
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut moves).bind_lvalue(),
            (RvalueRef::<MoveOnly>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        let mut __init: MoveOnly = {
            let mut __v: MoveOnly = ZeroInitialization::zero_init();
            MoveOnly::constructor_1(&raw mut __v, 1);
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut moves).bind_lvalue(),
            (RvalueRef::<MoveOnly>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        let mut __init: MoveOnly = {
            let mut __v: MoveOnly = ZeroInitialization::zero_init();
            MoveOnly::constructor_1(&raw mut __v, 2);
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut moves).bind_lvalue(),
            (RvalueRef::<MoveOnly>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        let mut __tmp_18 = { UnsafeCxxVector::begin((&mut moves).bind_lvalue()) };
        object!(__distance, isize, |__this| Subtraction::subtraction(
            __this,
            (&UnsafeCxxVector::end((&mut moves).bind_lvalue())).bind_lvalue_const(),
            (&__tmp_18).bind_lvalue_const()
        ));
        let __n: isize = move_constructed(&raw mut __distance);
        let __at = |__i: isize| -> *mut MoveOnly {
            Subscripting::subscripting((&__tmp_18).bind_lvalue_const(), (&__i).bind_lvalue_const())
                .as_ptr()
        };
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __at(__x) as *const MoveOnly;
            let __b = __at(__y) as *const MoveOnly;
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                std::cmp::Ordering::Less
            } else if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
            {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__at(__i), __v);
        }
    };
    assert!(
        ((((*UnsafeCxxVector::element((&mut moves).bind_lvalue(), 0_usize)).v) == (1))
            && (((*UnsafeCxxVector::element((&mut moves).bind_lvalue(), 1_usize)).v) == (2)))
            && (((*UnsafeCxxVector::element((&mut moves).bind_lvalue(), 2_usize)).v) == (3))
    );
    {
        let mut __tmp_19 = { UnsafeCxxVector::begin((&mut moves).bind_lvalue()) };
        object!(__distance, isize, |__this| Subtraction::subtraction(
            __this,
            (&UnsafeCxxVector::end((&mut moves).bind_lvalue())).bind_lvalue_const(),
            (&__tmp_19).bind_lvalue_const()
        ));
        let __n: isize = move_constructed(&raw mut __distance);
        let __at = |__i: isize| -> *mut MoveOnly {
            Subscripting::subscripting((&__tmp_19).bind_lvalue_const(), (&__i).bind_lvalue_const())
                .as_ptr()
        };
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __at(__x) as *const _;
            let __b = __at(__y) as *const _;
            if FnPtr::<fn(*const MoveOnly, *const MoveOnly) -> bool>::new(
                |a: *const MoveOnly, b: *const MoveOnly| -> bool {
                    unsafe {
                        return (((*a).v) > ((*b).v));
                    }
                },
            )
            .call(__a, __b)
            {
                std::cmp::Ordering::Less
            } else if FnPtr::<fn(*const MoveOnly, *const MoveOnly) -> bool>::new(
                |a: *const MoveOnly, b: *const MoveOnly| -> bool {
                    unsafe {
                        return (((*a).v) > ((*b).v));
                    }
                },
            )
            .call(__b, __a)
            {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__at(__i), __v);
        }
    };
    assert!(
        ((((*UnsafeCxxVector::element((&mut moves).bind_lvalue(), 0_usize)).v) == (3))
            && (((*UnsafeCxxVector::element((&mut moves).bind_lvalue(), 1_usize)).v) == (2)))
            && (((*UnsafeCxxVector::element((&mut moves).bind_lvalue(), 2_usize)).v) == (1))
    );
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0));
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
}

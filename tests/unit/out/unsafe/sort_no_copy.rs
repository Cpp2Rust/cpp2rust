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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Swappable, Constructors)]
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, DefaultInitializable, TriviallyDestructible, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
pub struct MoveOnly {
    pub v: i32,
}
impl MoveOnly {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
}
pub unsafe fn operator_lt_3(a: *const MoveOnly, b: *const MoveOnly) -> bool {
    return (((*a).v) < ((*b).v));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct Bag {
    pub items: CxxVector<Tracked>,
}
impl Bag {
    pub unsafe fn constructor_1(this: *mut Self) {
        DefaultConstructible::default_constructor((&raw mut (*this).items));
    }
}
pub unsafe fn operator_lt_4(a: *const Bag, b: *const Bag) -> bool {
    return ((CxxVector::size((&(*a).items).bind_lvalue_const()))
        < (CxxVector::size((&(*b).items).bind_lvalue_const())));
}
pub unsafe fn operator_eq_5(a: *const Bag, b: *const Bag) -> bool {
    return ((CxxVector::size((&(*a).items).bind_lvalue_const()))
        == (CxxVector::size((&(*b).items).bind_lvalue_const())));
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
        temporary!(__tmp_0: *mut Tracked = ZeroInitialization::zero_init());
        temporary!(__tmp_1: *mut Tracked = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_0 = arr.as_mut_ptr()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_1 = arr.as_mut_ptr().offset((5) as isize)))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Tracked {
                ({
                    let mut __r: <*mut Tracked as Subscripting<isize>>::SubscriptingResult =
                        ZeroInitialization::zero_init();
                    Subscripting::subscripting(
                        &raw mut __r,
                        __first.bind_lvalue_const(),
                        (&__i).bind_lvalue_const(),
                    );
                    __r
                })
                .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const Tracked;
                let __b = __at(__y) as *const Tracked;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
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
        }
    };
    assert!(
        (((((arr[(0) as usize].v) == (1)) && ((arr[(1) as usize].v) == (1)))
            && ((arr[(2) as usize].v) == (3)))
            && ((arr[(3) as usize].v) == (4)))
            && ((arr[(4) as usize].v) == (5))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    object!(vec_, (CxxVector<Tracked>), |vec_| {
        DefaultConstructible::default_constructor((vec_))
    });
    CxxVector::reserve((&mut vec_).bind_lvalue(), 4_usize);
    {
        let mut __init: Tracked = {
            let mut __v: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut __v, 2);
            __v
        };
        let __elem = CxxVector::emplace_back(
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
        let __elem = CxxVector::emplace_back(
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
        let __elem = CxxVector::emplace_back(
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
        let __elem = CxxVector::emplace_back(
            (&mut vec_).bind_lvalue(),
            (RvalueRef::<Tracked>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        temporary!(__tmp_2: RandomAccessIterator<Tracked> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<Tracked> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(
                __tmp_2,
                (&raw mut __tmp_2).write(CxxVector::begin((&mut vec_).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_3,
                (&raw mut __tmp_3).write(CxxVector::end((&mut vec_).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Tracked {
                ({ let mut __r: <RandomAccessIterator<Tracked>  as Subscripting<isize>>::SubscriptingResult = ZeroInitialization::zero_init(); Subscripting::subscripting( &raw mut __r, __first.bind_lvalue_const(), (&__i).bind_lvalue_const(), ); __r }).as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const Tracked;
                let __b = __at(__y) as *const Tracked;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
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
        }
    };
    assert!(
        (((((*CxxVector::element((&mut vec_).bind_lvalue(), 0_usize)).v) == (1))
            && (((*CxxVector::element((&mut vec_).bind_lvalue(), 1_usize)).v) == (2)))
            && (((*CxxVector::element((&mut vec_).bind_lvalue(), 2_usize)).v) == (7)))
            && (((*CxxVector::element((&mut vec_).bind_lvalue(), 3_usize)).v) == (8))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    {
        temporary!(__tmp_4: RandomAccessIterator<Tracked> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<Tracked> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(
                __tmp_4,
                (&raw mut __tmp_4).write(CxxVector::begin((&mut vec_).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_5,
                (&raw mut __tmp_5).write(CxxVector::end((&mut vec_).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Tracked {
                ({ let mut __r: <RandomAccessIterator<Tracked>  as Subscripting<isize>>::SubscriptingResult = ZeroInitialization::zero_init(); Subscripting::subscripting( &raw mut __r, __first.bind_lvalue_const(), (&__i).bind_lvalue_const(), ); __r }).as_ptr()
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
        }
    };
    assert!(
        (((*CxxVector::element((&mut vec_).bind_lvalue(), 0_usize)).v) == (8))
            && (((*CxxVector::element((&mut vec_).bind_lvalue(), 3_usize)).v) == (1))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    {
        temporary!(__tmp_6: RandomAccessIterator<Tracked> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<Tracked> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(
                __tmp_6,
                (&raw mut __tmp_6).write(CxxVector::begin((&mut vec_).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_7,
                (&raw mut __tmp_7).write(CxxVector::end((&mut vec_).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Tracked {
                ({ let mut __r: <RandomAccessIterator<Tracked>  as Subscripting<isize>>::SubscriptingResult = ZeroInitialization::zero_init(); Subscripting::subscripting( &raw mut __r, __first.bind_lvalue_const(), (&__i).bind_lvalue_const(), ); __r }).as_ptr()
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
        }
    };
    assert!(
        (((*CxxVector::element((&mut vec_).bind_lvalue(), 0_usize)).v) == (1))
            && (((*CxxVector::element((&mut vec_).bind_lvalue(), 3_usize)).v) == (8))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    {
        temporary!(__tmp_9: RandomAccessIterator<Tracked> = ZeroInitialization::zero_init());
        temporary!(__tmp_8: RandomAccessIterator<Tracked> = ZeroInitialization::zero_init());
        temporary!(__tmp_10: RandomAccessIterator<Tracked> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(
                __tmp_8,
                Addition::addition(
                    (&raw mut __tmp_8),
                    (temporary!(
                        __tmp_9,
                        (&raw mut __tmp_9).write(CxxVector::begin((&mut vec_).bind_lvalue()))
                    ))
                    .bind_lvalue_const(),
                    (&1_isize).bind_lvalue_const()
                )
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_10,
                (&raw mut __tmp_10).write(CxxVector::end((&mut vec_).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Tracked {
                ({ let mut __r: <RandomAccessIterator<Tracked>  as Subscripting<isize>>::SubscriptingResult = ZeroInitialization::zero_init(); Subscripting::subscripting( &raw mut __r, __first.bind_lvalue_const(), (&__i).bind_lvalue_const(), ); __r }).as_ptr()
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
        }
    };
    assert!(
        ((((*CxxVector::element((&mut vec_).bind_lvalue(), 0_usize)).v) == (1))
            && (((*CxxVector::element((&mut vec_).bind_lvalue(), 1_usize)).v) == (8)))
            && (((*CxxVector::element((&mut vec_).bind_lvalue(), 3_usize)).v) == (2))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut bags: [Bag; 3] = ZeroInitialization::zero_init();
    for __tmp_11 in 0..3 {
        Bag::constructor_1(&raw mut (*&raw mut bags)[__tmp_11]);
    }
    let _dtor_bags =
        std::mem::DropGuard::new(&raw mut bags, |__p| unsafe { Destructible::destroy(__p) });
    {
        let mut __init: Tracked = {
            let mut __v: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut __v, 1);
            __v
        };
        let __elem = CxxVector::emplace_back(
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
        let __elem = CxxVector::emplace_back(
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
        let __elem = CxxVector::emplace_back(
            (&mut bags[(2) as usize].items).bind_lvalue(),
            (RvalueRef::<Tracked>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        temporary!(__tmp_12: *mut Bag = ZeroInitialization::zero_init());
        temporary!(__tmp_13: *mut Bag = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_12 = bags.as_mut_ptr()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_13 = bags.as_mut_ptr().offset((3) as isize)))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Bag {
                ({
                    let mut __r: <*mut Bag as Subscripting<isize>>::SubscriptingResult =
                        ZeroInitialization::zero_init();
                    Subscripting::subscripting(
                        &raw mut __r,
                        __first.bind_lvalue_const(),
                        (&__i).bind_lvalue_const(),
                    );
                    __r
                })
                .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const Bag;
                let __b = __at(__y) as *const Bag;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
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
        }
    };
    assert!(
        ((CxxVector::empty((&mut bags[(0) as usize].items).bind_lvalue_const()))
            && ((CxxVector::size((&mut bags[(1) as usize].items).bind_lvalue_const()))
                == (1_usize)))
            && ((CxxVector::size((&mut bags[(2) as usize].items).bind_lvalue_const()))
                == (2_usize))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    object!(bag_vec, (CxxVector<Bag>), |bag_vec| {
        Constructor::constructor((bag_vec), (3_usize,))
    });
    {
        let mut __init: Tracked = {
            let mut __v: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut __v, 4);
            __v
        };
        let __elem = CxxVector::emplace_back(
            (&mut (*CxxVector::element((&mut bag_vec).bind_lvalue(), 1_usize)).items).bind_lvalue(),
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
        let __elem = CxxVector::emplace_back(
            (&mut (*CxxVector::element((&mut bag_vec).bind_lvalue(), 1_usize)).items).bind_lvalue(),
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
        let __elem = CxxVector::emplace_back(
            (&mut (*CxxVector::element((&mut bag_vec).bind_lvalue(), 2_usize)).items).bind_lvalue(),
            (RvalueRef::<Tracked>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        temporary!(__tmp_14: RandomAccessIterator<Bag> = ZeroInitialization::zero_init());
        temporary!(__tmp_15: RandomAccessIterator<Bag> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(
                __tmp_14,
                (&raw mut __tmp_14).write(CxxVector::begin((&mut bag_vec).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_15,
                (&raw mut __tmp_15).write(CxxVector::end((&mut bag_vec).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Bag {
                ({ let mut __r: <RandomAccessIterator<Bag>  as Subscripting<isize>>::SubscriptingResult = ZeroInitialization::zero_init(); Subscripting::subscripting( &raw mut __r, __first.bind_lvalue_const(), (&__i).bind_lvalue_const(), ); __r }).as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const Bag;
                let __b = __at(__y) as *const Bag;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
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
        }
    };
    assert!(
        ((CxxVector::empty(
            (&mut (*CxxVector::element((&mut bag_vec).bind_lvalue(), 0_usize)).items)
                .bind_lvalue_const()
        )) && ((CxxVector::size(
            (&mut (*CxxVector::element((&mut bag_vec).bind_lvalue(), 1_usize)).items)
                .bind_lvalue_const()
        )) == (1_usize)))
            && (((*CxxVector::element(
                (&mut (*CxxVector::element((&mut bag_vec).bind_lvalue(), 2_usize)).items)
                    .bind_lvalue(),
                1_usize
            ))
            .v) == (5))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    {
        temporary!(__tmp_17: RandomAccessIterator<Bag> = ZeroInitialization::zero_init());
        temporary!(__tmp_18: RandomAccessIterator<Bag> = ZeroInitialization::zero_init());
        temporary!(__tmp_16: RandomAccessIterator<Bag> = ZeroInitialization::zero_init());
        temporary!(__tmp_20: RandomAccessIterator<Bag> = ZeroInitialization::zero_init());
        temporary!(__tmp_19: RandomAccessIterator<Bag> = ZeroInitialization::zero_init());
        assert!(Cpp17EqualityComparable::is_equal((temporary!(__tmp_16, {let __it = (temporary!(__tmp_17, (&raw mut __tmp_17).write(CxxVector::begin((& mut bag_vec ).bind_lvalue())) )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_18, (&raw mut __tmp_18).write(CxxVector::end((& mut bag_vec ).bind_lvalue())) )).bind_parameter_object().as_ptr(); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) && !<Bag  as Cpp17EqualityComparable<_, _>>::is_equal({ let mut __r: <RandomAccessIterator<Bag>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, __it.bind_lvalue_const()); __r }, (&bags [ ( 1 ) as usize ] ).bind_lvalue_const()) { let mut __r: <RandomAccessIterator<Bag>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init(); PrefixIncrement::prefix_increment(&raw mut __r, __it.bind_lvalue()); } MoveConstructible::move_constructor((&raw mut __tmp_16), __it.bind_rvalue());} )).bind_lvalue_const(), (temporary!(__tmp_19, Addition::addition((&raw mut __tmp_19), (temporary!(__tmp_20, (&raw mut __tmp_20).write(CxxVector::begin((& mut bag_vec ).bind_lvalue())) )).bind_lvalue_const(), (&1_isize ).bind_lvalue_const()) )).bind_lvalue_const()) )
    };
    {
        temporary!(__tmp_22: RandomAccessIterator<Bag> = ZeroInitialization::zero_init());
        temporary!(__tmp_23: RandomAccessIterator<Bag> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: RandomAccessIterator<Bag> = ZeroInitialization::zero_init());
        temporary!(__tmp_25: RandomAccessIterator<Bag> = ZeroInitialization::zero_init());
        temporary!(__tmp_24: RandomAccessIterator<Bag> = ZeroInitialization::zero_init());
        assert!(Cpp17EqualityComparable::is_equal((temporary!(__tmp_21, {let __it = (temporary!(__tmp_22, (&raw mut __tmp_22).write(CxxVector::begin((& mut bag_vec ).bind_lvalue())) )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_23, (&raw mut __tmp_23).write(CxxVector::end((& mut bag_vec ).bind_lvalue())) )).bind_parameter_object().as_ptr(); CopyConstructible::copy_constructor((&raw mut __tmp_21), __it.bind_lvalue_const()); if NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { let mut __r: <RandomAccessIterator<Bag>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init(); PrefixIncrement::prefix_increment(&raw mut __r, __it.bind_lvalue()); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { if <Bag  as LessThanComparable<_, _, _>>::is_less({ let mut __r: <RandomAccessIterator<Bag>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, (&raw mut __tmp_21).bind_lvalue_const()); __r }, { let mut __r: <RandomAccessIterator<Bag>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, __it.bind_lvalue_const()); __r }) { CopyAssignable::copy_assign((&raw mut __tmp_21), __it.bind_lvalue_const()); } let mut __r: <RandomAccessIterator<Bag>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init(); PrefixIncrement::prefix_increment(&raw mut __r, __it.bind_lvalue()); } }} )).bind_lvalue_const(), (temporary!(__tmp_24, Addition::addition((&raw mut __tmp_24), (temporary!(__tmp_25, (&raw mut __tmp_25).write(CxxVector::begin((& mut bag_vec ).bind_lvalue())) )).bind_lvalue_const(), (&2_isize ).bind_lvalue_const()) )).bind_lvalue_const()) )
    };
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
    let mut bag_map: Map<Bag, (Bag, i32)> = Map::new();
    let _dtor_bag_map = std::mem::DropGuard::new(&raw mut bag_map, |__p| unsafe {
        Destructible::destroy(__p)
    });
    (*bag_map.subscript_move(
        &mut *CxxVector::element((&mut bag_vec).bind_lvalue(), 2_usize),
        || 0_i32,
    )) = 2;
    (*bag_map.subscript_move(
        &mut *CxxVector::element((&mut bag_vec).bind_lvalue(), 0_usize),
        || 0_i32,
    )) = 0;
    {
        temporary!(__tmp_26: BidirectionalIterator<(Bag, i32)> = ZeroInitialization::zero_init());
        assert!(
            (((*{
                let mut __r: <BidirectionalIterator<(Bag, i32)> as Indirection>::IndirectionResult =
                    ZeroInitialization::zero_init();
                Indirection::indirection(
                    &raw mut __r,
                    (temporary!(
                        __tmp_26,
                        (&raw mut __tmp_26).write(bag_map.find(&bags[(2) as usize]))
                    ))
                    .bind_lvalue_const(),
                );
                __r.as_ptr()
            })
            .1) == (2))
        )
    };
    {
        temporary!(__tmp_27: BidirectionalIterator<(Bag, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_28: BidirectionalIterator<(Bag, i32)> = ZeroInitialization::zero_init());
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_27,
                (&raw mut __tmp_27).write(bag_map.find(&bags[(1) as usize]))
            ))
            .bind_lvalue_const(),
            (temporary!(__tmp_28, (&raw mut __tmp_28).write(bag_map.end()))).bind_lvalue_const()
        ))
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    object!(moves, (CxxVector<MoveOnly>), |moves| {
        DefaultConstructible::default_constructor((moves))
    });
    {
        let mut __init: MoveOnly = {
            let mut __v: MoveOnly = ZeroInitialization::zero_init();
            MoveOnly::constructor_1(&raw mut __v, 3);
            __v
        };
        let __elem = CxxVector::emplace_back(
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
        let __elem = CxxVector::emplace_back(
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
        let __elem = CxxVector::emplace_back(
            (&mut moves).bind_lvalue(),
            (RvalueRef::<MoveOnly>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        temporary!(__tmp_29: RandomAccessIterator<MoveOnly> = ZeroInitialization::zero_init());
        temporary!(__tmp_30: RandomAccessIterator<MoveOnly> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(
                __tmp_29,
                (&raw mut __tmp_29).write(CxxVector::begin((&mut moves).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_30,
                (&raw mut __tmp_30).write(CxxVector::end((&mut moves).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut MoveOnly {
                ({ let mut __r: <RandomAccessIterator<MoveOnly>  as Subscripting<isize>>::SubscriptingResult = ZeroInitialization::zero_init(); Subscripting::subscripting( &raw mut __r, __first.bind_lvalue_const(), (&__i).bind_lvalue_const(), ); __r }).as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const MoveOnly;
                let __b = __at(__y) as *const MoveOnly;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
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
        }
    };
    assert!(
        ((((*CxxVector::element((&mut moves).bind_lvalue(), 0_usize)).v) == (1))
            && (((*CxxVector::element((&mut moves).bind_lvalue(), 1_usize)).v) == (2)))
            && (((*CxxVector::element((&mut moves).bind_lvalue(), 2_usize)).v) == (3))
    );
    {
        temporary!(__tmp_31: RandomAccessIterator<MoveOnly> = ZeroInitialization::zero_init());
        temporary!(__tmp_32: RandomAccessIterator<MoveOnly> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(
                __tmp_31,
                (&raw mut __tmp_31).write(CxxVector::begin((&mut moves).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_32,
                (&raw mut __tmp_32).write(CxxVector::end((&mut moves).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut MoveOnly {
                ({ let mut __r: <RandomAccessIterator<MoveOnly>  as Subscripting<isize>>::SubscriptingResult = ZeroInitialization::zero_init(); Subscripting::subscripting( &raw mut __r, __first.bind_lvalue_const(), (&__i).bind_lvalue_const(), ); __r }).as_ptr()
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
        }
    };
    assert!(
        ((((*CxxVector::element((&mut moves).bind_lvalue(), 0_usize)).v) == (3))
            && (((*CxxVector::element((&mut moves).bind_lvalue(), 1_usize)).v) == (2)))
            && (((*CxxVector::element((&mut moves).bind_lvalue(), 2_usize)).v) == (1))
    );
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0));
}
impl LessThanComparable<Tracked, LvalueRef<Const<Tracked>>, LvalueRef<Const<Tracked>>> for Tracked {
    type Result = bool;
    unsafe fn less(
        __return: *mut bool,
        a: LvalueRef<Const<Tracked>>,
        b: LvalueRef<Const<Tracked>>,
    ) {
        let a = (a.as_ptr() as *const Tracked);
        let b = (b.as_ptr() as *const Tracked);
        __return.write(
            ({
                let _a: *const Tracked = a;
                operator_lt_1(_a, b)
            }),
        );
    }
    unsafe fn is_less(a: LvalueRef<Const<Tracked>>, b: LvalueRef<Const<Tracked>>) -> bool {
        let a = (a.as_ptr() as *const Tracked);
        let b = (b.as_ptr() as *const Tracked);
        {
            temporary!(__tmp_33: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_33 = ({
                            let _a: *const Tracked = a;
                            operator_lt_1(_a, b)
                        })
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_33),
                    )
                });
                __v
            }
        }
    }
}
impl LessThanComparable<Bag, LvalueRef<Const<Bag>>, LvalueRef<Const<Bag>>> for Bag {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Bag>>, b: LvalueRef<Const<Bag>>) {
        let a = (a.as_ptr() as *const Bag);
        let b = (b.as_ptr() as *const Bag);
        __return.write(
            ({
                let _a: *const Bag = a;
                operator_lt_4(_a, b)
            }),
        );
    }
    unsafe fn is_less(a: LvalueRef<Const<Bag>>, b: LvalueRef<Const<Bag>>) -> bool {
        let a = (a.as_ptr() as *const Bag);
        let b = (b.as_ptr() as *const Bag);
        {
            temporary!(__tmp_34: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_34 = ({
                            let _a: *const Bag = a;
                            operator_lt_4(_a, b)
                        })
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_34),
                    )
                });
                __v
            }
        }
    }
}
impl Cpp17EqualityComparable<Bag, LvalueRef<Bag>, LvalueRef<Const<Bag>>> for Bag {
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Bag>, b: LvalueRef<Const<Bag>>) {
        let a = (a.as_ptr() as *mut Bag);
        let b = (b.as_ptr() as *const Bag);
        __return.write(
            ({
                let _a: *const Bag = a;
                operator_eq_5(_a, b)
            }),
        );
    }
    unsafe fn is_equal(a: LvalueRef<Bag>, b: LvalueRef<Const<Bag>>) -> bool {
        let a = (a.as_ptr() as *mut Bag);
        let b = (b.as_ptr() as *const Bag);
        {
            temporary!(__tmp_35: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_35 = ({
                            let _a: *const Bag = a;
                            operator_eq_5(_a, b)
                        })
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_35),
                    )
                });
                __v
            }
        }
    }
}
impl LessThanComparable<Bag, LvalueRef<Bag>, LvalueRef<Bag>> for Bag {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Bag>, b: LvalueRef<Bag>) {
        let a = (a.as_ptr() as *mut Bag);
        let b = (b.as_ptr() as *mut Bag);
        __return.write(
            ({
                let _a: *const Bag = a;
                operator_lt_4(_a, b)
            }),
        );
    }
    unsafe fn is_less(a: LvalueRef<Bag>, b: LvalueRef<Bag>) -> bool {
        let a = (a.as_ptr() as *mut Bag);
        let b = (b.as_ptr() as *mut Bag);
        {
            temporary!(__tmp_36: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_36 = ({
                            let _a: *const Bag = a;
                            operator_lt_4(_a, b)
                        })
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_36),
                    )
                });
                __v
            }
        }
    }
}
impl LessThanComparable<MoveOnly, LvalueRef<Const<MoveOnly>>, LvalueRef<Const<MoveOnly>>>
    for MoveOnly
{
    type Result = bool;
    unsafe fn less(
        __return: *mut bool,
        a: LvalueRef<Const<MoveOnly>>,
        b: LvalueRef<Const<MoveOnly>>,
    ) {
        let a = (a.as_ptr() as *const MoveOnly);
        let b = (b.as_ptr() as *const MoveOnly);
        __return.write(
            ({
                let _a: *const MoveOnly = a;
                operator_lt_3(_a, b)
            }),
        );
    }
    unsafe fn is_less(a: LvalueRef<Const<MoveOnly>>, b: LvalueRef<Const<MoveOnly>>) -> bool {
        let a = (a.as_ptr() as *const MoveOnly);
        let b = (b.as_ptr() as *const MoveOnly);
        {
            temporary!(__tmp_37: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_37 = ({
                            let _a: *const MoveOnly = a;
                            operator_lt_3(_a, b)
                        })
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_37),
                    )
                });
                __v
            }
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
}

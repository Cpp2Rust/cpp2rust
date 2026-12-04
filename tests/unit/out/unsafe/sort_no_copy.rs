extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut copies_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, SwappableUnsafe, ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[constructor(constructor_2, i32)]
#[constructor(constructor_3, LvalueRefUnsafe<Const<Tracked >>)]
#[constructor(constructor_4, RvalueRefUnsafe<Tracked >)]
pub struct Tracked {
    pub v: i32,
}
impl Tracked {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write(0);
    }
    pub unsafe fn constructor_2(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: LvalueRefUnsafe<Const<Tracked>>) {
        let o = (o.as_ptr() as *const Tracked);
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
    pub unsafe fn constructor_4(this: *mut Self, o: RvalueRefUnsafe<Tracked>) {
        let o = (o.as_ptr() as *mut Tracked);
        (&raw mut (*this).v).write((*o).v);
    }
}
impl CopyAssignableUnsafe for Tracked {
    unsafe fn copy_assign(this: *mut Self, o: LvalueRefUnsafe<Const<Tracked>>) -> *mut Tracked {
        let o = (o.as_ptr() as *const Tracked);
        (*this).v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
        return &mut (*this);
    }
}
impl MoveAssignableUnsafe for Tracked {
    unsafe fn move_assign(this: *mut Self, o: RvalueRefUnsafe<Tracked>) -> *mut Tracked {
        let o = (o.as_ptr() as *mut Tracked);
        (*this).v = (*o).v;
        return &mut (*this);
    }
}
impl LessThanComparableUnsafe for Tracked {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<Tracked>>,
        __rhs: LvalueRefUnsafe<Const<Tracked>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Tracked);
        let __rhs = (__rhs.as_ptr() as *const Tracked);
        __return.write(
            (unsafe {
                let _a: *const Tracked = __lhs;
                operator_lt_1(_a, __rhs)
            }),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Tracked>>,
        __rhs: LvalueRefUnsafe<Const<Tracked>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Tracked);
        let __rhs = (__rhs.as_ptr() as *const Tracked);
        return (unsafe {
            let _a: *const Tracked = __lhs;
            operator_lt_1(_a, __rhs)
        });
    }
}
impl Default for Tracked {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Tracked = ZeroInitializationUnsafe::zero_init();
                Tracked::constructor_1(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn operator_lt_1(a: *const Tracked, b: *const Tracked) -> bool {
    return (((*a).v) < ((*b).v));
}
pub unsafe fn greater_2(a: *const Tracked, b: *const Tracked) -> bool {
    return (((*a).v) > ((*b).v));
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(move_constructor, move_assign)]
#[derive(ConversionsUnsafe)]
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
impl LessThanComparableUnsafe for MoveOnly {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<MoveOnly>>,
        __rhs: LvalueRefUnsafe<Const<MoveOnly>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const MoveOnly);
        let __rhs = (__rhs.as_ptr() as *const MoveOnly);
        __return.write(
            (unsafe {
                let _a: *const MoveOnly = __lhs;
                operator_lt_3(_a, __rhs)
            }),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<MoveOnly>>,
        __rhs: LvalueRefUnsafe<Const<MoveOnly>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const MoveOnly);
        let __rhs = (__rhs.as_ptr() as *const MoveOnly);
        return (unsafe {
            let _a: *const MoveOnly = __lhs;
            operator_lt_3(_a, __rhs)
        });
    }
}
pub unsafe fn operator_lt_3(a: *const MoveOnly, b: *const MoveOnly) -> bool {
    return (((*a).v) < ((*b).v));
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct Bag {
    pub items: Vec<Tracked>,
}
impl Bag {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).items).write(Vec::new());
    }
}
impl Cpp17EqualityComparableUnsafe for Bag {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<Bag>>,
        __rhs: LvalueRefUnsafe<Const<Bag>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Bag);
        let __rhs = (__rhs.as_ptr() as *const Bag);
        __return.write(
            (unsafe {
                let _a: *const Bag = __lhs;
                operator_eq_4(_a, __rhs)
            }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<Bag>>,
        __rhs: LvalueRefUnsafe<Const<Bag>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Bag);
        let __rhs = (__rhs.as_ptr() as *const Bag);
        return (unsafe {
            let _a: *const Bag = __lhs;
            operator_eq_4(_a, __rhs)
        });
    }
}
impl LessThanComparableUnsafe for Bag {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<Bag>>,
        __rhs: LvalueRefUnsafe<Const<Bag>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Bag);
        let __rhs = (__rhs.as_ptr() as *const Bag);
        __return.write(
            (unsafe {
                let _a: *const Bag = __lhs;
                operator_lt_5(_a, __rhs)
            }),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Bag>>,
        __rhs: LvalueRefUnsafe<Const<Bag>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Bag);
        let __rhs = (__rhs.as_ptr() as *const Bag);
        return (unsafe {
            let _a: *const Bag = __lhs;
            operator_lt_5(_a, __rhs)
        });
    }
}
pub unsafe fn operator_lt_5(a: *const Bag, b: *const Bag) -> bool {
    return (((*a).items.len()) < ((*b).items.len()));
}
pub unsafe fn operator_eq_4(a: *const Bag, b: *const Bag) -> bool {
    return (((*a).items.len()) == ((*b).items.len()));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut arr: [Tracked; 5] = [
        {
            let mut __v: Tracked = ZeroInitializationUnsafe::zero_init();
            Tracked::constructor_2(&raw mut __v, 3);
            __v
        },
        {
            let mut __v: Tracked = ZeroInitializationUnsafe::zero_init();
            Tracked::constructor_2(&raw mut __v, 1);
            __v
        },
        {
            let mut __v: Tracked = ZeroInitializationUnsafe::zero_init();
            Tracked::constructor_2(&raw mut __v, 4);
            __v
        },
        {
            let mut __v: Tracked = ZeroInitializationUnsafe::zero_init();
            Tracked::constructor_2(&raw mut __v, 1);
            __v
        },
        {
            let mut __v: Tracked = ZeroInitializationUnsafe::zero_init();
            Tracked::constructor_2(&raw mut __v, 5);
            __v
        },
    ];
    {
        let mut __tmp_0 = { arr.as_mut_ptr() };
        let __n = arr
            .as_mut_ptr()
            .offset((5) as isize)
            .iter_distance(&__tmp_0);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_0.iter_at(__x) as *const Tracked;
            let __b = __tmp_0.iter_at(__y) as *const Tracked;
            if <Tracked as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<Tracked>>::bind(__a),
                LvalueRefUnsafe::<Const<Tracked>>::bind(__b),
            ) {
                std::cmp::Ordering::Less
            } else if <Tracked as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<Tracked>>::bind(__b),
                LvalueRefUnsafe::<Const<Tracked>>::bind(__a),
            ) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_0.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_0.iter_at(__i), __v);
        }
    };
    assert!(
        (((((arr[(0) as usize].v) == (1)) && ((arr[(1) as usize].v) == (1)))
            && ((arr[(2) as usize].v) == (3)))
            && ((arr[(3) as usize].v) == (4)))
            && ((arr[(4) as usize].v) == (5))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut vec_: Vec<Tracked> = Vec::new();
    if 4_usize > vec_.capacity() as usize {
        let len_0 = vec_.len();
        vec_.reserve_exact(4_usize - len_0 as usize);
    };
    vec_.push_mut({
        let mut __v: Tracked = ZeroInitializationUnsafe::zero_init();
        Tracked::constructor_2(&raw mut __v, 2);
        __v
    });
    vec_.push_mut({
        let mut __v: Tracked = ZeroInitializationUnsafe::zero_init();
        Tracked::constructor_2(&raw mut __v, 7);
        __v
    });
    vec_.push_mut({
        let mut __v: Tracked = ZeroInitializationUnsafe::zero_init();
        Tracked::constructor_2(&raw mut __v, 1);
        __v
    });
    vec_.push_mut({
        let mut __v: Tracked = ZeroInitializationUnsafe::zero_init();
        Tracked::constructor_2(&raw mut __v, 8);
        __v
    });
    {
        let mut __tmp_1 = { vec_.begin() };
        let __n = vec_.end().iter_distance(&__tmp_1);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_1.iter_at(__x) as *const Tracked;
            let __b = __tmp_1.iter_at(__y) as *const Tracked;
            if <Tracked as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<Tracked>>::bind(__a),
                LvalueRefUnsafe::<Const<Tracked>>::bind(__b),
            ) {
                std::cmp::Ordering::Less
            } else if <Tracked as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<Tracked>>::bind(__b),
                LvalueRefUnsafe::<Const<Tracked>>::bind(__a),
            ) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_1.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_1.iter_at(__i), __v);
        }
    };
    assert!(
        ((((vec_[(0_usize)].v) == (1)) && ((vec_[(1_usize)].v) == (2)))
            && ((vec_[(2_usize)].v) == (7)))
            && ((vec_[(3_usize)].v) == (8))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    {
        let mut __tmp_2 = { vec_.begin() };
        let __n = vec_.end().iter_distance(&__tmp_2);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_2.iter_at(__x) as *const _;
            let __b = __tmp_2.iter_at(__y) as *const _;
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
            .map(|&__i| std::ptr::read(__tmp_2.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_2.iter_at(__i), __v);
        }
    };
    assert!(((vec_[(0_usize)].v) == (8)) && ((vec_[(3_usize)].v) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    {
        let mut __tmp_3 = { vec_.begin() };
        let __n = vec_.end().iter_distance(&__tmp_3);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_3.iter_at(__x) as *const _;
            let __b = __tmp_3.iter_at(__y) as *const _;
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
            .map(|&__i| std::ptr::read(__tmp_3.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_3.iter_at(__i), __v);
        }
    };
    assert!(((vec_[(0_usize)].v) == (1)) && ((vec_[(3_usize)].v) == (8)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    {
        let mut __tmp_4 = { vec_.begin().iter_add(1_isize) };
        let __n = vec_.end().iter_distance(&__tmp_4);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_4.iter_at(__x) as *const _;
            let __b = __tmp_4.iter_at(__y) as *const _;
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
            .map(|&__i| std::ptr::read(__tmp_4.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_4.iter_at(__i), __v);
        }
    };
    assert!(
        (((vec_[(0_usize)].v) == (1)) && ((vec_[(1_usize)].v) == (8)))
            && ((vec_[(3_usize)].v) == (2))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut bags: [Bag; 3] = std::array::from_fn::<_, 3, _>(|_| {
        let mut __v: Bag = ZeroInitializationUnsafe::zero_init();
        Bag::constructor_1(&raw mut __v);
        __v
    });
    bags[(0) as usize].items.push_mut({
        let mut __v: Tracked = ZeroInitializationUnsafe::zero_init();
        Tracked::constructor_2(&raw mut __v, 1);
        __v
    });
    bags[(0) as usize].items.push_mut({
        let mut __v: Tracked = ZeroInitializationUnsafe::zero_init();
        Tracked::constructor_2(&raw mut __v, 2);
        __v
    });
    bags[(2) as usize].items.push_mut({
        let mut __v: Tracked = ZeroInitializationUnsafe::zero_init();
        Tracked::constructor_2(&raw mut __v, 3);
        __v
    });
    {
        let mut __tmp_5 = { bags.as_mut_ptr() };
        let __n = bags
            .as_mut_ptr()
            .offset((3) as isize)
            .iter_distance(&__tmp_5);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_5.iter_at(__x) as *const Bag;
            let __b = __tmp_5.iter_at(__y) as *const Bag;
            if <Bag as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<Bag>>::bind(__a),
                LvalueRefUnsafe::<Const<Bag>>::bind(__b),
            ) {
                std::cmp::Ordering::Less
            } else if <Bag as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<Bag>>::bind(__b),
                LvalueRefUnsafe::<Const<Bag>>::bind(__a),
            ) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_5.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_5.iter_at(__i), __v);
        }
    };
    assert!(
        ((bags[(0) as usize].items.is_empty()) && ((bags[(1) as usize].items.len()) == (1_usize)))
            && ((bags[(2) as usize].items.len()) == (2_usize))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut bag_vec: Vec<Bag> = Vec::from_fn(3_usize, |_| <Bag>::default());
    bag_vec[(1_usize)].items.push_mut({
        let mut __v: Tracked = ZeroInitializationUnsafe::zero_init();
        Tracked::constructor_2(&raw mut __v, 4);
        __v
    });
    bag_vec[(1_usize)].items.push_mut({
        let mut __v: Tracked = ZeroInitializationUnsafe::zero_init();
        Tracked::constructor_2(&raw mut __v, 5);
        __v
    });
    bag_vec[(2_usize)].items.push_mut({
        let mut __v: Tracked = ZeroInitializationUnsafe::zero_init();
        Tracked::constructor_2(&raw mut __v, 6);
        __v
    });
    {
        let mut __tmp_6 = { bag_vec.begin() };
        let __n = bag_vec.end().iter_distance(&__tmp_6);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_6.iter_at(__x) as *const Bag;
            let __b = __tmp_6.iter_at(__y) as *const Bag;
            if <Bag as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<Bag>>::bind(__a),
                LvalueRefUnsafe::<Const<Bag>>::bind(__b),
            ) {
                std::cmp::Ordering::Less
            } else if <Bag as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<Bag>>::bind(__b),
                LvalueRefUnsafe::<Const<Bag>>::bind(__a),
            ) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_6.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_6.iter_at(__i), __v);
        }
    };
    assert!(
        ((bag_vec[(0_usize)].items.is_empty()) && ((bag_vec[(1_usize)].items.len()) == (1_usize)))
            && ((bag_vec[(2_usize)].items[(1_usize)].v) == (5))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    assert!(Cpp17EqualityComparableUnsafe::is_equal(
        LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<Bag>>>::bind(&{
            let mut __tmp_7 = { bag_vec.begin() };
            let mut __tmp_8 = { bag_vec.end() };
            let mut __it = (__tmp_7).clone();
            while <UnsafeRandomAccessIterator<Bag >  as WeaklyEqualityComparableWithUnsafe>::is_not_equal( LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<Bag > >>::bind(&__it), LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<Bag > >>::bind(&__tmp_8 ), ) && !<Bag  as Cpp17EqualityComparableUnsafe<Bag >>::is_equal( LvalueRefUnsafe::<Const<Bag >>::bind(__it.iter_deref()), LvalueRefUnsafe::<Const<Bag >>::bind(&bags [ ( 1 ) as usize ] ), ) { __it.iter_inc(); }
            __it
        }),
        LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<Bag>>>::bind(
            &bag_vec.begin().iter_add(1_isize)
        ),
    ));
    assert!(Cpp17EqualityComparableUnsafe::is_equal(
        LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<Bag>>>::bind(&{
            let mut __tmp_9 = { bag_vec.begin() };
            let mut __tmp_10 = { bag_vec.end() };
            let mut __best = __tmp_9.clone();
            if <UnsafeRandomAccessIterator<Bag> as WeaklyEqualityComparableWithUnsafe>::is_not_equal(
                LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<Bag>>>::bind(&__tmp_9),
                LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<Bag>>>::bind(&__tmp_10),
            ) {
                let mut __it = (__tmp_9).clone();
                __it.iter_inc();
                while <UnsafeRandomAccessIterator<Bag >  as WeaklyEqualityComparableWithUnsafe>::is_not_equal( LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<Bag > >>::bind(&__it), LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<Bag > >>::bind(&__tmp_10 ), ) { if <Bag  as LessThanComparableUnsafe>::is_less( LvalueRefUnsafe::<Const<Bag >>::bind(__best.iter_deref()), LvalueRefUnsafe::<Const<Bag >>::bind(__it.iter_deref()), ) { __best = __it.clone(); } __it.iter_inc(); }
            }
            __best
        }),
        LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<Bag>>>::bind(
            &bag_vec.begin().iter_add(2_isize)
        ),
    ));
    assert!(
        (({
            let __a: *const _ = &mut bags[(0) as usize];
            let __b: *const _ = &mut bags[(2) as usize];
            if <Bag as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<Bag>>::bind(__b),
                LvalueRefUnsafe::<Const<Bag>>::bind(__a),
            ) {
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
            if <Bag as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<Bag>>::bind(__a),
                LvalueRefUnsafe::<Const<Bag>>::bind(__b),
            ) {
                __b
            } else {
                __a
            }
        }) == ((&mut bags[(2) as usize] as *mut Bag).cast_const()))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut bag_map: UnsafeMap<Bag, (Bag, i32)> = UnsafeMap::new();
    (*bag_map.subscript_move(
        &mut bag_vec[(2_usize)],
        |__k| cpp_move_unsafe!(__k),
        || 0_i32,
    )) = 2;
    (*bag_map.subscript_move(
        &mut bag_vec[(0_usize)],
        |__k| cpp_move_unsafe!(__k),
        || 0_i32,
    )) = 0;
    assert!((((*bag_map.find(&bags[(2) as usize]).iter_deref()).1) == (2)));
    assert!(Cpp17EqualityComparableUnsafe::is_equal(
        LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(Bag, i32)>>>::bind(
            &bag_map.find(&bags[(1) as usize])
        ),
        LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(Bag, i32)>>>::bind(&bag_map.end()),
    ));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut moves: Vec<MoveOnly> = Vec::new();
    moves.push_mut({
        let mut __v: MoveOnly = ZeroInitializationUnsafe::zero_init();
        MoveOnly::constructor_1(&raw mut __v, 3);
        __v
    });
    moves.push_mut({
        let mut __v: MoveOnly = ZeroInitializationUnsafe::zero_init();
        MoveOnly::constructor_1(&raw mut __v, 1);
        __v
    });
    moves.push_mut({
        let mut __v: MoveOnly = ZeroInitializationUnsafe::zero_init();
        MoveOnly::constructor_1(&raw mut __v, 2);
        __v
    });
    {
        let mut __tmp_11 = { moves.begin() };
        let __n = moves.end().iter_distance(&__tmp_11);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_11.iter_at(__x) as *const MoveOnly;
            let __b = __tmp_11.iter_at(__y) as *const MoveOnly;
            if <MoveOnly as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<MoveOnly>>::bind(__a),
                LvalueRefUnsafe::<Const<MoveOnly>>::bind(__b),
            ) {
                std::cmp::Ordering::Less
            } else if <MoveOnly as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<MoveOnly>>::bind(__b),
                LvalueRefUnsafe::<Const<MoveOnly>>::bind(__a),
            ) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_11.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_11.iter_at(__i), __v);
        }
    };
    assert!(
        (((moves[(0_usize)].v) == (1)) && ((moves[(1_usize)].v) == (2)))
            && ((moves[(2_usize)].v) == (3))
    );
    {
        let mut __tmp_12 = { moves.begin() };
        let __n = moves.end().iter_distance(&__tmp_12);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_12.iter_at(__x) as *const _;
            let __b = __tmp_12.iter_at(__y) as *const _;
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
            .map(|&__i| std::ptr::read(__tmp_12.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_12.iter_at(__i), __v);
        }
    };
    assert!(
        (((moves[(0_usize)].v) == (3)) && ((moves[(1_usize)].v) == (2)))
            && ((moves[(2_usize)].v) == (1))
    );
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0));
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
}

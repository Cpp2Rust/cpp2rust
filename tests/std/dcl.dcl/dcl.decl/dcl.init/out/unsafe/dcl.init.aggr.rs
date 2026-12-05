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
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRefUnsafe<Const<p4_2_elements_from_initializer_clauses_S >>)]
pub struct p4_2_elements_from_initializer_clauses_S {
    pub value: i32,
}
impl p4_2_elements_from_initializer_clauses_S {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRefUnsafe<Const<p4_2_elements_from_initializer_clauses_S>>,
    ) {
        let other = (other.as_ptr() as *const p4_2_elements_from_initializer_clauses_S);
        (&raw mut (*this).value).write((((*other).value) + (100)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
impl ConstructorUnsafe<()> for p4_2_elements_from_initializer_clauses_S {
    unsafe fn constructor(this: *mut Self, _: ()) {
        unsafe {
            p4_2_elements_from_initializer_clauses_S::constructor_1(this, 0);
        }
    }
}
impl Default for p4_2_elements_from_initializer_clauses_S {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: p4_2_elements_from_initializer_clauses_S =
                    ZeroInitializationUnsafe::zero_init();
                p4_2_elements_from_initializer_clauses_S::constructor_1(&raw mut __v, 0);
                __v
            }
        }
    }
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
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct p4_2_elements_from_initializer_clauses_Pair {
    pub first: p4_2_elements_from_initializer_clauses_S,
    pub second: p4_2_elements_from_initializer_clauses_S,
}
impl p4_2_elements_from_initializer_clauses_Pair {
    pub unsafe fn constructor_1(this: *mut Self) {
        p4_2_elements_from_initializer_clauses_S::constructor_1(&raw mut (*this).first, 0);
        p4_2_elements_from_initializer_clauses_S::constructor_1(&raw mut (*this).second, 0);
    }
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
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct p4_2_elements_from_initializer_clauses_Mixed {
    pub number: i32,
    pub object: p4_2_elements_from_initializer_clauses_S,
}
impl p4_2_elements_from_initializer_clauses_Mixed {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).number).write(0_i32);
        p4_2_elements_from_initializer_clauses_S::constructor_1(&raw mut (*this).object, 0);
    }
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
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct p4_2_elements_from_initializer_clauses_Outer {
    pub pair: p4_2_elements_from_initializer_clauses_Pair,
    pub last: p4_2_elements_from_initializer_clauses_S,
}
impl p4_2_elements_from_initializer_clauses_Outer {
    pub unsafe fn constructor_1(this: *mut Self) {
        p4_2_elements_from_initializer_clauses_Pair::constructor_1(&raw mut (*this).pair);
        p4_2_elements_from_initializer_clauses_S::constructor_1(&raw mut (*this).last, 0);
    }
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
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
pub struct p4_2_elements_from_initializer_clauses_Holder {
    pub pair: p4_2_elements_from_initializer_clauses_Pair,
}
impl p4_2_elements_from_initializer_clauses_Holder {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        {
            p4_2_elements_from_initializer_clauses_S::constructor_1(
                &raw mut (*&raw mut (*this).pair).first,
                v,
            );
            p4_2_elements_from_initializer_clauses_S::constructor_1(
                &raw mut (*&raw mut (*this).pair).second,
                ((v) + (1)),
            );
        };
    }
}
pub unsafe fn make_explicit_1(
    __return: *mut p4_2_elements_from_initializer_clauses_Pair,
    mut v: i32,
) {
    {
        p4_2_elements_from_initializer_clauses_S::constructor_1(&raw mut (*__return).first, v);
        p4_2_elements_from_initializer_clauses_S::constructor_1(
            &raw mut (*__return).second,
            ((v) + (1)),
        );
    };
    return;
}
pub unsafe fn make_braced_2(
    __return: *mut p4_2_elements_from_initializer_clauses_Pair,
    mut v: i32,
) {
    {
        p4_2_elements_from_initializer_clauses_S::constructor_1(&raw mut (*__return).first, v);
        p4_2_elements_from_initializer_clauses_S::constructor_1(
            &raw mut (*__return).second,
            ((v) + (1)),
        );
    };
    return;
}
pub unsafe fn sum_3(pair: *const p4_2_elements_from_initializer_clauses_Pair) -> i32 {
    return (((*pair).first.value) + ((*pair).second.value));
}
pub unsafe fn test_4() {
    object_unsafe!(
        local,
        p4_2_elements_from_initializer_clauses_Pair,
        |local| {
            p4_2_elements_from_initializer_clauses_S::constructor_1(&raw mut (*local).first, 1);
            p4_2_elements_from_initializer_clauses_S::constructor_1(&raw mut (*local).second, 2);
        }
    );
    assert!(((local.first.value) == (1)));
    assert!(((local.second.value) == (2)));
    object_unsafe!(
        copy_list,
        p4_2_elements_from_initializer_clauses_Pair,
        |copy_list| {
            p4_2_elements_from_initializer_clauses_S::constructor_1(&raw mut (*copy_list).first, 3);
            p4_2_elements_from_initializer_clauses_S::constructor_1(
                &raw mut (*copy_list).second,
                4,
            );
        }
    );
    assert!(((copy_list.first.value) == (3)));
    assert!(((copy_list.second.value) == (4)));
    object_unsafe!(
        from_explicit,
        p4_2_elements_from_initializer_clauses_Pair,
        |from_explicit| (unsafe { make_explicit_1(from_explicit, 5,) })
    );
    assert!(((from_explicit.first.value) == (5)));
    assert!(((from_explicit.second.value) == (6)));
    object_unsafe!(
        from_braced,
        p4_2_elements_from_initializer_clauses_Pair,
        |from_braced| (unsafe { make_braced_2(from_braced, 7,) })
    );
    assert!(((from_braced.first.value) == (7)));
    assert!(((from_braced.second.value) == (8)));
    {
        let mut __tmp_0: p4_2_elements_from_initializer_clauses_Pair =
            ZeroInitializationUnsafe::zero_init();
        assert!(
            (((*{
                {
                    p4_2_elements_from_initializer_clauses_S::constructor_1(
                        &raw mut (*&raw mut __tmp_0).first,
                        9,
                    );
                    p4_2_elements_from_initializer_clauses_S::constructor_1(
                        &raw mut (*&raw mut __tmp_0).second,
                        10,
                    );
                };
                &mut __tmp_0
            })
            .second
            .value)
                == (10))
        )
    };
    assert!(
        ((unsafe {
            let mut _pair: p4_2_elements_from_initializer_clauses_Pair =
                ZeroInitializationUnsafe::zero_init();
            {
                p4_2_elements_from_initializer_clauses_S::constructor_1(
                    &raw mut (*&raw mut _pair).first,
                    11,
                );
                p4_2_elements_from_initializer_clauses_S::constructor_1(
                    &raw mut (*&raw mut _pair).second,
                    12,
                );
            };
            sum_3(&mut _pair)
        }) == (23))
    );
    object_unsafe!(
        mixed,
        p4_2_elements_from_initializer_clauses_Mixed,
        |mixed| {
            (&raw mut (*mixed).number).write(13);
            p4_2_elements_from_initializer_clauses_S::constructor_1(&raw mut (*mixed).object, 14);
        }
    );
    assert!(((mixed.number) == (13)));
    assert!(((mixed.object.value) == (14)));
    object_unsafe!(
        outer,
        p4_2_elements_from_initializer_clauses_Outer,
        |outer| {
            {
                p4_2_elements_from_initializer_clauses_S::constructor_1(
                    &raw mut (*&raw mut (*outer).pair).first,
                    15,
                );
                p4_2_elements_from_initializer_clauses_S::constructor_1(
                    &raw mut (*&raw mut (*outer).pair).second,
                    16,
                );
            };
            p4_2_elements_from_initializer_clauses_S::constructor_1(&raw mut (*outer).last, 17);
        }
    );
    assert!(((outer.pair.first.value) == (15)));
    assert!(((outer.pair.second.value) == (16)));
    assert!(((outer.last.value) == (17)));
    object_unsafe!(
        elided,
        p4_2_elements_from_initializer_clauses_Outer,
        |elided| {
            {
                p4_2_elements_from_initializer_clauses_S::constructor_1(
                    &raw mut (*&raw mut (*elided).pair).first,
                    18,
                );
                p4_2_elements_from_initializer_clauses_S::constructor_1(
                    &raw mut (*&raw mut (*elided).pair).second,
                    19,
                );
            };
            p4_2_elements_from_initializer_clauses_S::constructor_1(&raw mut (*elided).last, 20);
        }
    );
    assert!(((elided.pair.first.value) == (18)));
    assert!(((elided.last.value) == (20)));
    object_unsafe!(
        holder,
        p4_2_elements_from_initializer_clauses_Holder::constructor_1(21)
    );
    assert!(((holder.pair.first.value) == (21)));
    assert!(((holder.pair.second.value) == (22)));
    let mut yes: bool = true;
    object_unsafe!(
        chosen,
        p4_2_elements_from_initializer_clauses_Pair,
        |chosen| if yes {
            {
                p4_2_elements_from_initializer_clauses_S::constructor_1(
                    &raw mut (*chosen).first,
                    23,
                );
                p4_2_elements_from_initializer_clauses_S::constructor_1(
                    &raw mut (*chosen).second,
                    24,
                );
            };
        } else {
            {
                p4_2_elements_from_initializer_clauses_S::constructor_1(
                    &raw mut (*chosen).first,
                    25,
                );
                p4_2_elements_from_initializer_clauses_S::constructor_1(
                    &raw mut (*chosen).second,
                    26,
                );
            };
        }
    );
    assert!(((chosen.first.value) == (23)));
    let mut allocated: *mut p4_2_elements_from_initializer_clauses_Pair = {
        let __p: *mut p4_2_elements_from_initializer_clauses_Pair = Box::leak(Box::new(
            <p4_2_elements_from_initializer_clauses_Pair>::zero_init(),
        ));
        {
            p4_2_elements_from_initializer_clauses_S::constructor_1(&raw mut (*__p).first, 27);
            p4_2_elements_from_initializer_clauses_S::constructor_1(&raw mut (*__p).second, 28);
        };
        __p
    };
    assert!((((*allocated).second.value) == (28)));
    {
        let __p = allocated;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
}
pub static mut copies_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRefUnsafe<Const<p4_2_array_elements_from_initializer_clauses_S >>)]
pub struct p4_2_array_elements_from_initializer_clauses_S {
    pub value: i32,
}
impl p4_2_array_elements_from_initializer_clauses_S {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRefUnsafe<Const<p4_2_array_elements_from_initializer_clauses_S>>,
    ) {
        let other = (other.as_ptr() as *const p4_2_array_elements_from_initializer_clauses_S);
        (&raw mut (*this).value).write((((*other).value) + (100)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_5)).prefix_inc();
    }
}
impl ConstructorUnsafe<()> for p4_2_array_elements_from_initializer_clauses_S {
    unsafe fn constructor(this: *mut Self, _: ()) {
        unsafe {
            p4_2_array_elements_from_initializer_clauses_S::constructor_1(this, 0);
        }
    }
}
impl Default for p4_2_array_elements_from_initializer_clauses_S {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: p4_2_array_elements_from_initializer_clauses_S =
                    ZeroInitializationUnsafe::zero_init();
                p4_2_array_elements_from_initializer_clauses_S::constructor_1(&raw mut __v, 0);
                __v
            }
        }
    }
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
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct p4_2_array_elements_from_initializer_clauses_Pair {
    pub first: p4_2_array_elements_from_initializer_clauses_S,
    pub second: p4_2_array_elements_from_initializer_clauses_S,
}
impl p4_2_array_elements_from_initializer_clauses_Pair {
    pub unsafe fn constructor_1(this: *mut Self) {
        p4_2_array_elements_from_initializer_clauses_S::constructor_1(&raw mut (*this).first, 0);
        p4_2_array_elements_from_initializer_clauses_S::constructor_1(&raw mut (*this).second, 0);
    }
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
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct p4_2_array_elements_from_initializer_clauses_WithArray {
    pub items: [p4_2_array_elements_from_initializer_clauses_S; 2],
}
impl p4_2_array_elements_from_initializer_clauses_WithArray {
    pub unsafe fn constructor_1(this: *mut Self) {
        for __tmp_1 in 0..2 {
            p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                &raw mut (*&raw mut (*this).items)[__tmp_1],
                0,
            );
        }
    }
}
pub unsafe fn second_of_6(
    items: *const [p4_2_array_elements_from_initializer_clauses_S; 2],
) -> i32 {
    return (*items)[(1) as usize].value;
}
pub unsafe fn test_7() {
    let mut items: [p4_2_array_elements_from_initializer_clauses_S; 2] =
        ZeroInitializationUnsafe::zero_init();
    {
        p4_2_array_elements_from_initializer_clauses_S::constructor_1(
            &raw mut (*&raw mut items)[0],
            1,
        );
        p4_2_array_elements_from_initializer_clauses_S::constructor_1(
            &raw mut (*&raw mut items)[1],
            2,
        );
    };
    assert!(((items[(0) as usize].value) == (1)));
    assert!(((items[(1) as usize].value) == (2)));
    let mut converted: [p4_2_array_elements_from_initializer_clauses_S; 2] =
        ZeroInitializationUnsafe::zero_init();
    {
        p4_2_array_elements_from_initializer_clauses_S::constructor_1(
            &raw mut (*&raw mut converted)[0],
            3,
        );
        p4_2_array_elements_from_initializer_clauses_S::constructor_1(
            &raw mut (*&raw mut converted)[1],
            4,
        );
    };
    assert!(((converted[(0) as usize].value) == (3)));
    assert!(((converted[(1) as usize].value) == (4)));
    let mut pairs: [p4_2_array_elements_from_initializer_clauses_Pair; 2] =
        ZeroInitializationUnsafe::zero_init();
    {
        {
            p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                &raw mut (*&raw mut (*&raw mut pairs)[0]).first,
                5,
            );
            p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                &raw mut (*&raw mut (*&raw mut pairs)[0]).second,
                6,
            );
        };
        {
            p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                &raw mut (*&raw mut (*&raw mut pairs)[1]).first,
                7,
            );
            p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                &raw mut (*&raw mut (*&raw mut pairs)[1]).second,
                8,
            );
        };
    };
    assert!(((pairs[(0) as usize].second.value) == (6)));
    assert!(((pairs[(1) as usize].first.value) == (7)));
    let mut grid: [[p4_2_array_elements_from_initializer_clauses_S; 2]; 2] =
        ZeroInitializationUnsafe::zero_init();
    {
        {
            p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                &raw mut (*&raw mut (*&raw mut grid)[0])[0],
                9,
            );
            p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                &raw mut (*&raw mut (*&raw mut grid)[0])[1],
                10,
            );
        };
        {
            p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                &raw mut (*&raw mut (*&raw mut grid)[1])[0],
                11,
            );
            p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                &raw mut (*&raw mut (*&raw mut grid)[1])[1],
                12,
            );
        };
    };
    assert!(((grid[(0) as usize][(1) as usize].value) == (10)));
    assert!(((grid[(1) as usize][(0) as usize].value) == (11)));
    object_unsafe!(
        holder,
        p4_2_array_elements_from_initializer_clauses_WithArray,
        |holder| {
            {
                p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                    &raw mut (*&raw mut (*holder).items)[0],
                    13,
                );
                p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                    &raw mut (*&raw mut (*holder).items)[1],
                    14,
                );
            };
        }
    );
    assert!(((holder.items[(0) as usize].value) == (13)));
    assert!(((holder.items[(1) as usize].value) == (14)));
    assert!(
        ((unsafe {
            let mut _items: [p4_2_array_elements_from_initializer_clauses_S; 2] =
                ZeroInitializationUnsafe::zero_init();
            {
                p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                    &raw mut (*&raw mut _items)[0],
                    15,
                );
                p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                    &raw mut (*&raw mut _items)[1],
                    16,
                );
            };
            second_of_6(&mut _items)
        }) == (16))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_5)) == (0)));
}
pub static mut copies_8: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRefUnsafe<Const<p5_2_remaining_elements_from_empty_list_S >>)]
pub struct p5_2_remaining_elements_from_empty_list_S {
    pub value: i32,
}
impl p5_2_remaining_elements_from_empty_list_S {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRefUnsafe<Const<p5_2_remaining_elements_from_empty_list_S>>,
    ) {
        let other = (other.as_ptr() as *const p5_2_remaining_elements_from_empty_list_S);
        (&raw mut (*this).value).write((((*other).value) + (100)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_8)).prefix_inc();
    }
}
impl ConstructorUnsafe<()> for p5_2_remaining_elements_from_empty_list_S {
    unsafe fn constructor(this: *mut Self, _: ()) {
        unsafe {
            p5_2_remaining_elements_from_empty_list_S::constructor_1(this, 7);
        }
    }
}
impl Default for p5_2_remaining_elements_from_empty_list_S {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: p5_2_remaining_elements_from_empty_list_S =
                    ZeroInitializationUnsafe::zero_init();
                p5_2_remaining_elements_from_empty_list_S::constructor_1(&raw mut __v, 7);
                __v
            }
        }
    }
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
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct p5_2_remaining_elements_from_empty_list_Pair {
    pub first: p5_2_remaining_elements_from_empty_list_S,
    pub second: p5_2_remaining_elements_from_empty_list_S,
}
impl p5_2_remaining_elements_from_empty_list_Pair {
    pub unsafe fn constructor_1(this: *mut Self) {
        p5_2_remaining_elements_from_empty_list_S::constructor_1(&raw mut (*this).first, 7);
        p5_2_remaining_elements_from_empty_list_S::constructor_1(&raw mut (*this).second, 7);
    }
}
pub unsafe fn test_9() {
    let mut filled: [p5_2_remaining_elements_from_empty_list_S; 4] =
        ZeroInitializationUnsafe::zero_init();
    {
        p5_2_remaining_elements_from_empty_list_S::constructor_1(&raw mut (*&raw mut filled)[0], 1);
        for __tmp_2 in 1..4 {
            p5_2_remaining_elements_from_empty_list_S::constructor_1(
                &raw mut (*&raw mut filled)[__tmp_2],
                7,
            );
        }
    };
    assert!(((filled[(0) as usize].value) == (1)));
    assert!(((filled[(1) as usize].value) == (7)));
    assert!(((filled[(3) as usize].value) == (7)));
    let mut empty: [p5_2_remaining_elements_from_empty_list_S; 3] =
        ZeroInitializationUnsafe::zero_init();
    {
        for __tmp_3 in 0..3 {
            p5_2_remaining_elements_from_empty_list_S::constructor_1(
                &raw mut (*&raw mut empty)[__tmp_3],
                7,
            );
        }
    };
    assert!(((empty[(0) as usize].value) == (7)));
    assert!(((empty[(2) as usize].value) == (7)));
    object_unsafe!(
        partial,
        p5_2_remaining_elements_from_empty_list_Pair,
        |partial| {
            p5_2_remaining_elements_from_empty_list_S::constructor_1(&raw mut (*partial).first, 2);
            p5_2_remaining_elements_from_empty_list_S::constructor_1(&raw mut (*partial).second, 7);
        }
    );
    assert!(((partial.first.value) == (2)));
    assert!(((partial.second.value) == (7)));
    let mut pairs: [p5_2_remaining_elements_from_empty_list_Pair; 3] =
        ZeroInitializationUnsafe::zero_init();
    {
        {
            p5_2_remaining_elements_from_empty_list_S::constructor_1(
                &raw mut (*&raw mut (*&raw mut pairs)[0]).first,
                3,
            );
            p5_2_remaining_elements_from_empty_list_S::constructor_1(
                &raw mut (*&raw mut (*&raw mut pairs)[0]).second,
                4,
            );
        };
        for __tmp_4 in 1..3 {
            {
                p5_2_remaining_elements_from_empty_list_S::constructor_1(
                    &raw mut (*&raw mut (*&raw mut pairs)[__tmp_4]).first,
                    7,
                );
                p5_2_remaining_elements_from_empty_list_S::constructor_1(
                    &raw mut (*&raw mut (*&raw mut pairs)[__tmp_4]).second,
                    7,
                );
            };
        }
    };
    assert!(((pairs[(0) as usize].second.value) == (4)));
    assert!(((pairs[(2) as usize].first.value) == (7)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_8)) == (0)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_4() });
    (unsafe { test_7() });
    (unsafe { test_9() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
    std::cell::LazyCell::force(&*&raw const copies_5);
    std::cell::LazyCell::force(&*&raw const copies_8);
}

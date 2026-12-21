#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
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
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct p4_2_elements_from_initializer_clauses_S {
    pub value: i32,
}
impl p4_2_elements_from_initializer_clauses_S {
    pub unsafe fn constructor_1(self: *mut Self, mut v: i32) {
        (&raw mut (*self).value).write(v);
    }
    pub unsafe fn constructor_2(
        self: *mut Self,
        other: LvalueRef<Const<p4_2_elements_from_initializer_clauses_S>>,
    ) {
        let other = (other.as_ptr() as *const p4_2_elements_from_initializer_clauses_S);
        (&raw mut (*self).value).write((((*other).value) + (100)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct p4_2_elements_from_initializer_clauses_Pair {
    pub first: p4_2_elements_from_initializer_clauses_S,
    pub second: p4_2_elements_from_initializer_clauses_S,
}
impl p4_2_elements_from_initializer_clauses_Pair {
    pub unsafe fn constructor_2(
        self: *mut Self,
        _a0: LvalueRef<Const<p4_2_elements_from_initializer_clauses_Pair>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const p4_2_elements_from_initializer_clauses_Pair);
        p4_2_elements_from_initializer_clauses_S::constructor_2(
            &raw mut (*self).first,
            LvalueRef::bind(&(*_a0).first),
        );
        p4_2_elements_from_initializer_clauses_S::constructor_2(
            &raw mut (*self).second,
            LvalueRef::bind(&(*_a0).second),
        );
    }
    pub unsafe fn constructor_3(
        self: *mut Self,
        _a0: RvalueRef<p4_2_elements_from_initializer_clauses_Pair>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut p4_2_elements_from_initializer_clauses_Pair);
        p4_2_elements_from_initializer_clauses_S::constructor_2(
            &raw mut (*self).first,
            LvalueRef::bind(&(*_a0).first),
        );
        p4_2_elements_from_initializer_clauses_S::constructor_2(
            &raw mut (*self).second,
            LvalueRef::bind(&(*_a0).second),
        );
    }
    pub unsafe fn constructor_1(self: *mut Self) {
        p4_2_elements_from_initializer_clauses_S::constructor_1(&raw mut (*self).first, 0);
        p4_2_elements_from_initializer_clauses_S::constructor_1(&raw mut (*self).second, 0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct p4_2_elements_from_initializer_clauses_Mixed {
    pub number: i32,
    pub object: p4_2_elements_from_initializer_clauses_S,
}
impl p4_2_elements_from_initializer_clauses_Mixed {
    pub unsafe fn constructor_2(
        self: *mut Self,
        _a0: LvalueRef<Const<p4_2_elements_from_initializer_clauses_Mixed>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const p4_2_elements_from_initializer_clauses_Mixed);
        (&raw mut (*self).number).write((*_a0).number);
        p4_2_elements_from_initializer_clauses_S::constructor_2(
            &raw mut (*self).object,
            LvalueRef::bind(&(*_a0).object),
        );
    }
    pub unsafe fn constructor_3(
        self: *mut Self,
        _a0: RvalueRef<p4_2_elements_from_initializer_clauses_Mixed>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut p4_2_elements_from_initializer_clauses_Mixed);
        (&raw mut (*self).number).write((*_a0).number);
        p4_2_elements_from_initializer_clauses_S::constructor_2(
            &raw mut (*self).object,
            LvalueRef::bind(&(*_a0).object),
        );
    }
    pub unsafe fn constructor_1(self: *mut Self) {
        (&raw mut (*self).number).write(0_i32);
        p4_2_elements_from_initializer_clauses_S::constructor_1(&raw mut (*self).object, 0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct p4_2_elements_from_initializer_clauses_Outer {
    pub pair: p4_2_elements_from_initializer_clauses_Pair,
    pub last: p4_2_elements_from_initializer_clauses_S,
}
impl p4_2_elements_from_initializer_clauses_Outer {
    pub unsafe fn constructor_2(
        self: *mut Self,
        _a0: LvalueRef<Const<p4_2_elements_from_initializer_clauses_Outer>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const p4_2_elements_from_initializer_clauses_Outer);
        p4_2_elements_from_initializer_clauses_Pair::constructor_2(
            &raw mut (*self).pair,
            LvalueRef::bind(&(*_a0).pair),
        );
        p4_2_elements_from_initializer_clauses_S::constructor_2(
            &raw mut (*self).last,
            LvalueRef::bind(&(*_a0).last),
        );
    }
    pub unsafe fn constructor_3(
        self: *mut Self,
        _a0: RvalueRef<p4_2_elements_from_initializer_clauses_Outer>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut p4_2_elements_from_initializer_clauses_Outer);
        p4_2_elements_from_initializer_clauses_Pair::constructor_3(
            &raw mut (*self).pair,
            RvalueRef::bind(&mut (*_a0).pair),
        );
        p4_2_elements_from_initializer_clauses_S::constructor_2(
            &raw mut (*self).last,
            LvalueRef::bind(&(*_a0).last),
        );
    }
    pub unsafe fn constructor_1(self: *mut Self) {
        p4_2_elements_from_initializer_clauses_Pair::constructor_1(&raw mut (*self).pair);
        p4_2_elements_from_initializer_clauses_S::constructor_1(&raw mut (*self).last, 0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct p4_2_elements_from_initializer_clauses_Holder {
    pub pair: p4_2_elements_from_initializer_clauses_Pair,
}
impl p4_2_elements_from_initializer_clauses_Holder {
    pub unsafe fn constructor_1(self: *mut Self, mut v: i32) {
        {
            p4_2_elements_from_initializer_clauses_S::constructor_1(
                &raw mut (*&raw mut (*self).pair).first,
                v,
            );
            p4_2_elements_from_initializer_clauses_S::constructor_1(
                &raw mut (*&raw mut (*self).pair).second,
                ((v) + (1)),
            );
        };
    }
    pub unsafe fn constructor_3(
        self: *mut Self,
        _a0: LvalueRef<Const<p4_2_elements_from_initializer_clauses_Holder>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const p4_2_elements_from_initializer_clauses_Holder);
        p4_2_elements_from_initializer_clauses_Pair::constructor_2(
            &raw mut (*self).pair,
            LvalueRef::bind(&(*_a0).pair),
        );
    }
    pub unsafe fn constructor_4(
        self: *mut Self,
        _a0: RvalueRef<p4_2_elements_from_initializer_clauses_Holder>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut p4_2_elements_from_initializer_clauses_Holder);
        p4_2_elements_from_initializer_clauses_Pair::constructor_3(
            &raw mut (*self).pair,
            RvalueRef::bind(&mut (*_a0).pair),
        );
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
pub unsafe fn sum_3(pair: LvalueRef<Const<p4_2_elements_from_initializer_clauses_Pair>>) -> i32 {
    let pair = (pair.as_ptr() as *const p4_2_elements_from_initializer_clauses_Pair);
    return (((*pair).first.value) + ((*pair).second.value));
}
pub unsafe fn test_4() {
    object!(
        local,
        (p4_2_elements_from_initializer_clauses_Pair),
        |local| {
            p4_2_elements_from_initializer_clauses_S::constructor_1(&raw mut (*local).first, 1);
            p4_2_elements_from_initializer_clauses_S::constructor_1(&raw mut (*local).second, 2);
        }
    );
    assert!(((local.first.value) == (1)));
    assert!(((local.second.value) == (2)));
    object!(
        copy_list,
        (p4_2_elements_from_initializer_clauses_Pair),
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
    object!(
        from_explicit,
        (p4_2_elements_from_initializer_clauses_Pair),
        |from_explicit| make_explicit_1(from_explicit, 5,)
    );
    assert!(((from_explicit.first.value) == (5)));
    assert!(((from_explicit.second.value) == (6)));
    object!(
        from_braced,
        (p4_2_elements_from_initializer_clauses_Pair),
        |from_braced| make_braced_2(from_braced, 7,)
    );
    assert!(((from_braced.first.value) == (7)));
    assert!(((from_braced.second.value) == (8)));
    {
        temporary!(__tmp_0: p4_2_elements_from_initializer_clauses_Pair = ZeroInitialization::zero_init());
        assert!(
            (((*temporary!(__tmp_0, {
                p4_2_elements_from_initializer_clauses_S::constructor_1(
                    &raw mut (*&raw mut __tmp_0).first,
                    9,
                );
                p4_2_elements_from_initializer_clauses_S::constructor_1(
                    &raw mut (*&raw mut __tmp_0).second,
                    10,
                );
            }))
            .second
            .value)
                == (10))
        )
    };
    {
        temporary!(__tmp_1: p4_2_elements_from_initializer_clauses_Pair = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_1, {
                    p4_2_elements_from_initializer_clauses_S::constructor_1(
                        &raw mut (*&raw mut __tmp_1).first,
                        11,
                    );
                    p4_2_elements_from_initializer_clauses_S::constructor_1(
                        &raw mut (*&raw mut __tmp_1).second,
                        12,
                    );
                });
                sum_3(LvalueRef::bind(&mut __tmp_1))
            }) == (23))
        )
    };
    object!(
        mixed,
        (p4_2_elements_from_initializer_clauses_Mixed),
        |mixed| {
            (&raw mut (*mixed).number).write(13);
            p4_2_elements_from_initializer_clauses_S::constructor_1(&raw mut (*mixed).object, 14);
        }
    );
    assert!(((mixed.number) == (13)));
    assert!(((mixed.object.value) == (14)));
    object!(
        outer,
        (p4_2_elements_from_initializer_clauses_Outer),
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
    object!(
        elided,
        (p4_2_elements_from_initializer_clauses_Outer),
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
    object!(
        holder,
        p4_2_elements_from_initializer_clauses_Holder::constructor_1(21)
    );
    assert!(((holder.pair.first.value) == (21)));
    assert!(((holder.pair.second.value) == (22)));
    let mut yes: bool = true;
    object!(
        chosen,
        (p4_2_elements_from_initializer_clauses_Pair),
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
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct p4_2_array_elements_from_initializer_clauses_S {
    pub value: i32,
}
impl p4_2_array_elements_from_initializer_clauses_S {
    pub unsafe fn constructor_1(self: *mut Self, mut v: i32) {
        (&raw mut (*self).value).write(v);
    }
    pub unsafe fn constructor_2(
        self: *mut Self,
        other: LvalueRef<Const<p4_2_array_elements_from_initializer_clauses_S>>,
    ) {
        let other = (other.as_ptr() as *const p4_2_array_elements_from_initializer_clauses_S);
        (&raw mut (*self).value).write((((*other).value) + (100)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_5)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct p4_2_array_elements_from_initializer_clauses_Pair {
    pub first: p4_2_array_elements_from_initializer_clauses_S,
    pub second: p4_2_array_elements_from_initializer_clauses_S,
}
impl p4_2_array_elements_from_initializer_clauses_Pair {
    pub unsafe fn constructor_2(
        self: *mut Self,
        _a0: LvalueRef<Const<p4_2_array_elements_from_initializer_clauses_Pair>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const p4_2_array_elements_from_initializer_clauses_Pair);
        p4_2_array_elements_from_initializer_clauses_S::constructor_2(
            &raw mut (*self).first,
            LvalueRef::bind(&(*_a0).first),
        );
        p4_2_array_elements_from_initializer_clauses_S::constructor_2(
            &raw mut (*self).second,
            LvalueRef::bind(&(*_a0).second),
        );
    }
    pub unsafe fn constructor_3(
        self: *mut Self,
        _a0: RvalueRef<p4_2_array_elements_from_initializer_clauses_Pair>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut p4_2_array_elements_from_initializer_clauses_Pair);
        p4_2_array_elements_from_initializer_clauses_S::constructor_2(
            &raw mut (*self).first,
            LvalueRef::bind(&(*_a0).first),
        );
        p4_2_array_elements_from_initializer_clauses_S::constructor_2(
            &raw mut (*self).second,
            LvalueRef::bind(&(*_a0).second),
        );
    }
    pub unsafe fn constructor_1(self: *mut Self) {
        p4_2_array_elements_from_initializer_clauses_S::constructor_1(&raw mut (*self).first, 0);
        p4_2_array_elements_from_initializer_clauses_S::constructor_1(&raw mut (*self).second, 0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct p4_2_array_elements_from_initializer_clauses_WithArray {
    pub items: [p4_2_array_elements_from_initializer_clauses_S; 2],
}
impl p4_2_array_elements_from_initializer_clauses_WithArray {
    pub unsafe fn constructor_2(
        self: *mut Self,
        _a0: LvalueRef<Const<p4_2_array_elements_from_initializer_clauses_WithArray>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const p4_2_array_elements_from_initializer_clauses_WithArray);
        for __tmp_2 in 0..2 {
            p4_2_array_elements_from_initializer_clauses_S::constructor_2(
                &raw mut (*&raw mut (*self).items)[__tmp_2],
                LvalueRef::bind(&(*_a0).items[(__tmp_2)]),
            );
        }
    }
    pub unsafe fn constructor_3(
        self: *mut Self,
        _a0: RvalueRef<p4_2_array_elements_from_initializer_clauses_WithArray>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut p4_2_array_elements_from_initializer_clauses_WithArray);
        for __tmp_3 in 0..2 {
            p4_2_array_elements_from_initializer_clauses_S::constructor_2(
                &raw mut (*&raw mut (*self).items)[__tmp_3],
                LvalueRef::bind(&(*_a0).items[(__tmp_3)]),
            );
        }
    }
    pub unsafe fn constructor_1(self: *mut Self) {
        for __tmp_4 in 0..2 {
            p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                &raw mut (*&raw mut (*self).items)[__tmp_4],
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
        ZeroInitialization::zero_init();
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
        ZeroInitialization::zero_init();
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
        ZeroInitialization::zero_init();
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
        ZeroInitialization::zero_init();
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
    object!(
        holder,
        (p4_2_array_elements_from_initializer_clauses_WithArray),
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
    {
        temporary!(__tmp_5: [ p4_2_array_elements_from_initializer_clauses_S ; 2] = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_5, {
                    p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                        &raw mut (*&raw mut __tmp_5)[0],
                        15,
                    );
                    p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                        &raw mut (*&raw mut __tmp_5)[1],
                        16,
                    );
                });
                second_of_6(&mut __tmp_5)
            }) == (16))
        )
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_5)) == (0)));
}
pub static mut copies_8: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct p5_2_remaining_elements_from_empty_list_S {
    pub value: i32,
}
impl p5_2_remaining_elements_from_empty_list_S {
    pub unsafe fn constructor_1(self: *mut Self, mut v: i32) {
        (&raw mut (*self).value).write(v);
    }
    pub unsafe fn constructor_2(
        self: *mut Self,
        other: LvalueRef<Const<p5_2_remaining_elements_from_empty_list_S>>,
    ) {
        let other = (other.as_ptr() as *const p5_2_remaining_elements_from_empty_list_S);
        (&raw mut (*self).value).write((((*other).value) + (100)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_8)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct p5_2_remaining_elements_from_empty_list_Pair {
    pub first: p5_2_remaining_elements_from_empty_list_S,
    pub second: p5_2_remaining_elements_from_empty_list_S,
}
impl p5_2_remaining_elements_from_empty_list_Pair {
    pub unsafe fn constructor_2(
        self: *mut Self,
        _a0: LvalueRef<Const<p5_2_remaining_elements_from_empty_list_Pair>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const p5_2_remaining_elements_from_empty_list_Pair);
        p5_2_remaining_elements_from_empty_list_S::constructor_2(
            &raw mut (*self).first,
            LvalueRef::bind(&(*_a0).first),
        );
        p5_2_remaining_elements_from_empty_list_S::constructor_2(
            &raw mut (*self).second,
            LvalueRef::bind(&(*_a0).second),
        );
    }
    pub unsafe fn constructor_3(
        self: *mut Self,
        _a0: RvalueRef<p5_2_remaining_elements_from_empty_list_Pair>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut p5_2_remaining_elements_from_empty_list_Pair);
        p5_2_remaining_elements_from_empty_list_S::constructor_2(
            &raw mut (*self).first,
            LvalueRef::bind(&(*_a0).first),
        );
        p5_2_remaining_elements_from_empty_list_S::constructor_2(
            &raw mut (*self).second,
            LvalueRef::bind(&(*_a0).second),
        );
    }
    pub unsafe fn constructor_1(self: *mut Self) {
        p5_2_remaining_elements_from_empty_list_S::constructor_1(&raw mut (*self).first, 7);
        p5_2_remaining_elements_from_empty_list_S::constructor_1(&raw mut (*self).second, 7);
    }
}
pub unsafe fn test_9() {
    let mut filled: [p5_2_remaining_elements_from_empty_list_S; 4] =
        ZeroInitialization::zero_init();
    {
        p5_2_remaining_elements_from_empty_list_S::constructor_1(&raw mut (*&raw mut filled)[0], 1);
        for __tmp_6 in 1..4 {
            p5_2_remaining_elements_from_empty_list_S::constructor_1(
                &raw mut (*&raw mut filled)[__tmp_6],
                7,
            );
        }
    };
    assert!(((filled[(0) as usize].value) == (1)));
    assert!(((filled[(1) as usize].value) == (7)));
    assert!(((filled[(3) as usize].value) == (7)));
    let mut empty: [p5_2_remaining_elements_from_empty_list_S; 3] = ZeroInitialization::zero_init();
    {
        for __tmp_7 in 0..3 {
            p5_2_remaining_elements_from_empty_list_S::constructor_1(
                &raw mut (*&raw mut empty)[__tmp_7],
                7,
            );
        }
    };
    assert!(((empty[(0) as usize].value) == (7)));
    assert!(((empty[(2) as usize].value) == (7)));
    object!(
        partial,
        (p5_2_remaining_elements_from_empty_list_Pair),
        |partial| {
            p5_2_remaining_elements_from_empty_list_S::constructor_1(&raw mut (*partial).first, 2);
            p5_2_remaining_elements_from_empty_list_S::constructor_1(&raw mut (*partial).second, 7);
        }
    );
    assert!(((partial.first.value) == (2)));
    assert!(((partial.second.value) == (7)));
    let mut pairs: [p5_2_remaining_elements_from_empty_list_Pair; 3] =
        ZeroInitialization::zero_init();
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
        for __tmp_8 in 1..3 {
            {
                p5_2_remaining_elements_from_empty_list_S::constructor_1(
                    &raw mut (*&raw mut (*&raw mut pairs)[__tmp_8]).first,
                    7,
                );
                p5_2_remaining_elements_from_empty_list_S::constructor_1(
                    &raw mut (*&raw mut (*&raw mut pairs)[__tmp_8]).second,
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
    test_4();
    test_7();
    test_9();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
    std::cell::LazyCell::force(&*&raw const copies_5);
    std::cell::LazyCell::force(&*&raw const copies_8);
}

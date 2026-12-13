#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut default_constructions_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Key {
    pub order: i32,
    pub identity: i32,
}
pub unsafe fn operator_lt_1(a: *const Key, b: *const Key) -> bool {
    return (((*a).order) < ((*b).order));
}
pub unsafe fn operator_eq_2(a: *const Key, b: *const Key) -> bool {
    return (((*a).identity) == ((*b).identity));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
pub struct Mapped {
    pub value: i32,
}
impl Mapped {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).value).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0)).prefix_inc();
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut ok: bool = true;
    let distinct_a: Key = Key {
        order: 1,
        identity: 7,
    };
    let distinct_b: Key = Key {
        order: 2,
        identity: 7,
    };
    ok = ((ok as i32)
        & (({
            let _a: *const Key = &distinct_a;
            operator_eq_2(_a, &distinct_b)
        }) as i32))
        != 0;
    let mut distinct: Map<Key, (Key, Mapped)> = Map::new();
    let _dtor_distinct = std::mem::DropGuard::new(&raw mut distinct, |__p| unsafe {
        Destructible::destroy(__p)
    });
    let a: *mut Mapped =
        &mut (*distinct.subscript(&distinct_a, || <Mapped>::default_constructed()));
    (*a).value = 11;
    object!(a_it, (BidirectionalIterator<(Key, Mapped)>), |a_it| (a_it)
        .write(distinct.find(&distinct_a)));
    let mut a_value: *mut Mapped = (&mut (*{
        let mut __r: <BidirectionalIterator<(Key, Mapped)> as Indirection>::IndirectionResult =
            ZeroInitialization::zero_init();
        Indirection::indirection(&raw mut __r, (&mut a_it).bind_lvalue_const());
        __r.as_ptr()
    })
    .1 as *mut Mapped);
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0)) == (1))
            as i32))
        != 0;
    let b: *mut Mapped =
        &mut (*distinct.subscript(&distinct_b, || <Mapped>::default_constructed()));
    (*b).value = 22;
    object!(b_it, (BidirectionalIterator<(Key, Mapped)>), |b_it| (b_it)
        .write(distinct.find(&distinct_b)));
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0)) == (2))
            as i32))
        != 0;
    ok = ((ok as i32) & (((distinct.len()) == (2_usize)) as i32)) != 0;
    ok = ((ok as i32) & (((a) != (b)) as i32)) != 0;
    ok = ((ok as i32) & (((((*a).value) == (11)) && (((*b).value) == (22))) as i32)) != 0;
    {
        temporary!(__tmp_0: BidirectionalIterator<(Key, Mapped)> = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & ((Cpp17EqualityComparable::is_equal(
                (&mut a_it).bind_lvalue_const(),
                (temporary!(
                    __tmp_0,
                    (&raw mut __tmp_0).write(distinct.find(&distinct_a))
                ))
                .bind_lvalue_const(),
            )) as i32))
            != 0
    };
    {
        temporary!(__tmp_1: BidirectionalIterator<(Key, Mapped)> = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & ((Cpp17EqualityComparable::is_equal(
                (&mut b_it).bind_lvalue_const(),
                (temporary!(
                    __tmp_1,
                    (&raw mut __tmp_1).write(distinct.find(&distinct_b))
                ))
                .bind_lvalue_const(),
            )) as i32))
            != 0
    };
    {
        temporary!(__tmp_2: BidirectionalIterator<(Key, Mapped)> = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & ((NotEqualComparable::is_not_equal(
                (&mut b_it).bind_lvalue_const(),
                (temporary!(__tmp_2, (&raw mut __tmp_2).write(distinct.end()))).bind_lvalue_const(),
            )) as i32))
            != 0
    };
    ok = ((ok as i32)
        & (((&mut (*{
            let mut __r: <BidirectionalIterator<(Key, Mapped)> as Indirection>::IndirectionResult =
                ZeroInitialization::zero_init();
            Indirection::indirection(&raw mut __r, (&mut a_it).bind_lvalue_const());
            __r.as_ptr()
        })
        .1 as *mut Mapped)
            == (a_value)) as i32))
        != 0;
    ok = ((ok as i32)
        & ((((*{
            let mut __r: <BidirectionalIterator<(Key, Mapped)> as Indirection>::IndirectionResult =
                ZeroInitialization::zero_init();
            Indirection::indirection(&raw mut __r, (&mut a_it).bind_lvalue_const());
            __r.as_ptr()
        })
        .1
        .value)
            == (11)) as i32))
        != 0;
    ok = ((ok as i32)
        & (({
            let _a: *const Key = &distinct_a;
            operator_eq_2(_a, &distinct_b)
        }) as i32))
        != 0;
    let mut distinct_count: usize = 0_usize;
    {
        object!(
            __begin1,
            (BidirectionalIterator<(Key, Mapped)>),
            |__begin1| (__begin1).write(distinct.begin())
        );
        object!(__end1, (BidirectionalIterator<(Key, Mapped)>), |__end1| {
            (__end1).write(distinct.end())
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let entry : *const (Key, Mapped) = & ( * (({let mut __r: <BidirectionalIterator<(Key, Mapped)>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, (& mut __begin1 ).bind_lvalue_const()); __r}).as_ptr() as *mut (Key, Mapped) ) ) ;
            if ((distinct_count) == (0_usize)) {
                ok = ((ok as i32)
                    & (((((*entry).0.order) == (1)) && (((*entry).1.value) == (11))) as i32))
                    != 0;
            } else if ((distinct_count) == (1_usize)) {
                ok = ((ok as i32)
                    & (((((*entry).0.order) == (2)) && (((*entry).1.value) == (22))) as i32))
                    != 0;
            }
            distinct_count.prefix_inc();
        }
    }
    ok = ((ok as i32) & (((distinct_count) == (2_usize)) as i32)) != 0;
    let equivalent_a: Key = Key {
        order: 3,
        identity: 8,
    };
    let equivalent_b: Key = Key {
        order: 3,
        identity: 9,
    };
    ok = ((ok as i32)
        & (!({
            let _a: *const Key = &equivalent_a;
            operator_eq_2(_a, &equivalent_b)
        }) as i32))
        != 0;
    let mut equivalent: Map<Key, (Key, Mapped)> = Map::new();
    let _dtor_equivalent = std::mem::DropGuard::new(&raw mut equivalent, |__p| unsafe {
        Destructible::destroy(__p)
    });
    let before_equivalent: i32 =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0));
    let first: *mut Mapped =
        &mut (*equivalent.subscript(&equivalent_a, || <Mapped>::default_constructed()));
    (*first).value = 31;
    object!(
        first_it,
        (BidirectionalIterator<(Key, Mapped)>),
        |first_it| (first_it).write(equivalent.find(&equivalent_a))
    );
    let mut first_value: *mut Mapped = (&mut (*{
        let mut __r: <BidirectionalIterator<(Key, Mapped)> as Indirection>::IndirectionResult =
            ZeroInitialization::zero_init();
        Indirection::indirection(&raw mut __r, (&mut first_it).bind_lvalue_const());
        __r.as_ptr()
    })
    .1 as *mut Mapped);
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0))
            == ((before_equivalent) + (1))) as i32))
        != 0;
    let second: *mut Mapped =
        &mut (*equivalent.subscript(&equivalent_b, || <Mapped>::default_constructed()));
    let reused: bool = ((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0))
        == ((before_equivalent) + (1)));
    ok = ((ok as i32) & (reused as i32)) != 0;
    ok = ((ok as i32) & (((equivalent.len()) == (1_usize)) as i32)) != 0;
    if reused {
        {
            temporary!(__tmp_3: BidirectionalIterator<(Key, Mapped)> = ZeroInitialization::zero_init());
            ok = ((ok as i32)
                & ((NotEqualComparable::is_not_equal(
                    (&mut first_it).bind_lvalue_const(),
                    (temporary!(__tmp_3, (&raw mut __tmp_3).write(equivalent.end())))
                        .bind_lvalue_const(),
                )) as i32))
                != 0
        };
        ok = ((ok as i32) & (((first) == (second)) as i32)) != 0;
        {
            temporary!(__tmp_4: BidirectionalIterator<(Key, Mapped)> = ZeroInitialization::zero_init());
            ok = ((ok as i32)
                & ((Cpp17EqualityComparable::is_equal(
                    (&mut first_it).bind_lvalue_const(),
                    (temporary!(
                        __tmp_4,
                        (&raw mut __tmp_4).write(equivalent.find(&equivalent_a))
                    ))
                    .bind_lvalue_const(),
                )) as i32))
                != 0
        };
        {
            temporary!(__tmp_5: BidirectionalIterator<(Key, Mapped)> = ZeroInitialization::zero_init());
            ok = ((ok as i32)
                & ((Cpp17EqualityComparable::is_equal(
                    (&mut first_it).bind_lvalue_const(),
                    (temporary!(
                        __tmp_5,
                        (&raw mut __tmp_5).write(equivalent.find(&equivalent_b))
                    ))
                    .bind_lvalue_const(),
                )) as i32))
                != 0
        };
        ok = ((ok as i32) & (((&mut (*{
            let mut __r: <BidirectionalIterator<(Key, Mapped)> as Indirection>::IndirectionResult =
                ZeroInitialization::zero_init();
            Indirection::indirection(&raw mut __r, (&mut first_it).bind_lvalue_const());
            __r.as_ptr()
        })
        .1 as *mut Mapped)
            == (first_value)) as i32))
            != 0;
        ok = ((ok as i32) & (((((*{
            let mut __r: <BidirectionalIterator<(Key, Mapped)> as Indirection>::IndirectionResult =
                ZeroInitialization::zero_init();
            Indirection::indirection(&raw mut __r, (&mut first_it).bind_lvalue_const());
            __r.as_ptr()
        })
        .1
        .value)
            == (31))
            && (((*second).value) == (31))) as i32))
            != 0;
        let mut equivalent_count: usize = 0_usize;
        {
            object!(
                __begin2,
                (BidirectionalIterator<(Key, Mapped)>),
                |__begin2| (__begin2).write(equivalent.begin())
            );
            object!(__end2, (BidirectionalIterator<(Key, Mapped)>), |__end2| {
                (__end2).write(equivalent.end())
            });
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let entry : *const (Key, Mapped) = & ( * (({let mut __r: <BidirectionalIterator<(Key, Mapped)>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, (& mut __begin2 ).bind_lvalue_const()); __r}).as_ptr() as *mut (Key, Mapped) ) ) ;
                ok = ((ok as i32)
                    & (((((*entry).0.order) == (3)) && (((*entry).1.value) == (31))) as i32))
                    != 0;
                equivalent_count.prefix_inc();
            }
        }
        ok = ((ok as i32) & (((equivalent_count) == (1_usize)) as i32)) != 0;
    }
    ok = ((ok as i32)
        & (!({
            let _a: *const Key = &equivalent_a;
            operator_eq_2(_a, &equivalent_b)
        }) as i32))
        != 0;
    let later_key: Key = Key {
        order: 4,
        identity: 10,
    };
    let later: *mut Mapped =
        &mut (*equivalent.subscript(&later_key, || <Mapped>::default_constructed()));
    (*later).value = 41;
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0))
            == ((before_equivalent) + (2))) as i32))
        != 0;
    ok = ((ok as i32) & (((equivalent.len()) == (2_usize)) as i32)) != 0;
    if reused {
        {
            temporary!(__tmp_6: BidirectionalIterator<(Key, Mapped)> = ZeroInitialization::zero_init());
            ok = ((ok as i32)
                & ((Cpp17EqualityComparable::is_equal(
                    (&mut first_it).bind_lvalue_const(),
                    (temporary!(
                        __tmp_6,
                        (&raw mut __tmp_6).write(equivalent.find(&equivalent_a))
                    ))
                    .bind_lvalue_const(),
                )) as i32))
                != 0
        };
        ok = ((ok as i32) & (((&mut (*{
            let mut __r: <BidirectionalIterator<(Key, Mapped)> as Indirection>::IndirectionResult =
                ZeroInitialization::zero_init();
            Indirection::indirection(&raw mut __r, (&mut first_it).bind_lvalue_const());
            __r.as_ptr()
        })
        .1 as *mut Mapped)
            == (first_value)) as i32))
            != 0;
        ok = ((ok as i32) & ((((*{
            let mut __r: <BidirectionalIterator<(Key, Mapped)> as Indirection>::IndirectionResult =
                ZeroInitialization::zero_init();
            Indirection::indirection(&raw mut __r, (&mut first_it).bind_lvalue_const());
            __r.as_ptr()
        })
        .1
        .value)
            == (31)) as i32))
            != 0;
    }
    let matching_a: Key = Key {
        order: 5,
        identity: 5,
    };
    let matching_b: Key = Key {
        order: 5,
        identity: 5,
    };
    let matching_c: Key = Key {
        order: 6,
        identity: 6,
    };
    let before_matching: i32 =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0));
    let mut matching: Map<Key, (Key, Mapped)> = Map::new();
    let _dtor_matching = std::mem::DropGuard::new(&raw mut matching, |__p| unsafe {
        Destructible::destroy(__p)
    });
    let matched: *mut Mapped =
        &mut (*matching.subscript(&matching_a, || <Mapped>::default_constructed()));
    (*matched).value = 51;
    object!(
        matched_it,
        (BidirectionalIterator<(Key, Mapped)>),
        |matched_it| (matched_it).write(matching.find(&matching_a))
    );
    let mut matched_value: *mut Mapped = (&mut (*{
        let mut __r: <BidirectionalIterator<(Key, Mapped)> as Indirection>::IndirectionResult =
            ZeroInitialization::zero_init();
        Indirection::indirection(&raw mut __r, (&mut matched_it).bind_lvalue_const());
        __r.as_ptr()
    })
    .1 as *mut Mapped);
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0))
            == ((before_matching) + (1))) as i32))
        != 0;
    let matched_again: *mut Mapped =
        &mut (*matching.subscript(&matching_b, || <Mapped>::default_constructed()));
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0))
            == ((before_matching) + (1))) as i32))
        != 0;
    ok = ((ok as i32) & (((matching.len()) == (1_usize)) as i32)) != 0;
    ok = ((ok as i32) & (((matched) == (matched_again)) as i32)) != 0;
    {
        temporary!(__tmp_7: BidirectionalIterator<(Key, Mapped)> = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & ((Cpp17EqualityComparable::is_equal(
                (&mut matched_it).bind_lvalue_const(),
                (temporary!(
                    __tmp_7,
                    (&raw mut __tmp_7).write(matching.find(&matching_b))
                ))
                .bind_lvalue_const(),
            )) as i32))
            != 0
    };
    ok = ((ok as i32)
        & (((&mut (*{
            let mut __r: <BidirectionalIterator<(Key, Mapped)> as Indirection>::IndirectionResult =
                ZeroInitialization::zero_init();
            Indirection::indirection(&raw mut __r, (&mut matched_it).bind_lvalue_const());
            __r.as_ptr()
        })
        .1 as *mut Mapped)
            == (matched_value)) as i32))
        != 0;
    ok = ((ok as i32)
        & ((((*{
            let mut __r: <BidirectionalIterator<(Key, Mapped)> as Indirection>::IndirectionResult =
                ZeroInitialization::zero_init();
            Indirection::indirection(&raw mut __r, (&mut matched_it).bind_lvalue_const());
            __r.as_ptr()
        })
        .1
        .value)
            == (51)) as i32))
        != 0;
    let other: *mut Mapped =
        &mut (*matching.subscript(&matching_c, || <Mapped>::default_constructed()));
    (*other).value = 61;
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0))
            == ((before_matching) + (2))) as i32))
        != 0;
    ok = ((ok as i32) & (((matching.len()) == (2_usize)) as i32)) != 0;
    {
        temporary!(__tmp_8: BidirectionalIterator<(Key, Mapped)> = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & ((Cpp17EqualityComparable::is_equal(
                (&mut matched_it).bind_lvalue_const(),
                (temporary!(
                    __tmp_8,
                    (&raw mut __tmp_8).write(matching.find(&matching_a))
                ))
                .bind_lvalue_const(),
            )) as i32))
            != 0
    };
    ok = ((ok as i32)
        & (((&mut (*{
            let mut __r: <BidirectionalIterator<(Key, Mapped)> as Indirection>::IndirectionResult =
                ZeroInitialization::zero_init();
            Indirection::indirection(&raw mut __r, (&mut matched_it).bind_lvalue_const());
            __r.as_ptr()
        })
        .1 as *mut Mapped)
            == (matched_value)) as i32))
        != 0;
    ok = ((ok as i32)
        & ((((*{
            let mut __r: <BidirectionalIterator<(Key, Mapped)> as Indirection>::IndirectionResult =
                ZeroInitialization::zero_init();
            Indirection::indirection(&raw mut __r, (&mut matched_it).bind_lvalue_const());
            __r.as_ptr()
        })
        .1
        .value)
            == (51)) as i32))
        != 0;
    return if ok { 0 } else { 1 };
}
impl LessThanComparable<Key, LvalueRef<Const<Key>>, LvalueRef<Const<Key>>> for Key {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Key>>, b: LvalueRef<Const<Key>>) {
        let a = (a.as_ptr() as *const Key);
        let b = (b.as_ptr() as *const Key);
        __return.write(
            ({
                let _a: *const Key = a;
                operator_lt_1(_a, b)
            }),
        );
    }
    unsafe fn is_less(a: LvalueRef<Const<Key>>, b: LvalueRef<Const<Key>>) -> bool {
        let a = (a.as_ptr() as *const Key);
        let b = (b.as_ptr() as *const Key);
        {
            temporary!(__tmp_9: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_9 = ({
                            let _a: *const Key = a;
                            operator_lt_1(_a, b)
                        })
                    );
                    <bool as ConvertibleTo<_>>::convert(&raw mut __v, RvalueRef::bind(&mut __tmp_9))
                });
                __v
            }
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const default_constructions_0);
}

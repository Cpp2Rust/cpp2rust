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
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Key {
    pub order: i32,
    pub identity: i32,
}
pub unsafe fn operator_lt_1(a: LvalueRef<Const<Key>>, b: LvalueRef<Const<Key>>) -> bool {
    let a = (a.as_ptr() as *const Key);
    let b = (b.as_ptr() as *const Key);
    return (((*a).order) < ((*b).order));
}
pub unsafe fn operator_eq_2(a: LvalueRef<Const<Key>>, b: LvalueRef<Const<Key>>) -> bool {
    let a = (a.as_ptr() as *const Key);
    let b = (b.as_ptr() as *const Key);
    return (((*a).identity) == ((*b).identity));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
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
            operator_eq_2(LvalueRef::bind(_a), LvalueRef::bind(&distinct_b))
        }) as i32))
        != 0;
    let mut distinct: Map<Key, (Key, Mapped)> = Map::new();
    let _dtor_distinct = DestroyGuard::new(&raw mut distinct);
    let a: *mut Mapped = &mut (*(((distinct)
        .subscript(&(distinct_a), || <Mapped>::default_constructed()))
    .as_ptr() as *mut Mapped));
    (*a).value = 11;
    let mut a_it: BidirectionalIterator<(Key, Mapped)> = (distinct).find(&(distinct_a));
    let mut a_value: *mut Mapped = (&mut (*(((&raw const (*(Indirection::indirection(
        (&mut a_it).bind_lvalue_const(),
    )
    .as_ptr()
        as *const (Key, Mapped)))
        .1)
        .bind_lvalue_const())
    .as_ptr() as *mut Mapped)) as *mut Mapped);
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0)) == (1))
            as i32))
        != 0;
    let b: *mut Mapped = &mut (*(((distinct)
        .subscript(&(distinct_b), || <Mapped>::default_constructed()))
    .as_ptr() as *mut Mapped));
    (*b).value = 22;
    let mut b_it: BidirectionalIterator<(Key, Mapped)> = (distinct).find(&(distinct_b));
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0)) == (2))
            as i32))
        != 0;
    ok = ((ok as i32) & ((((distinct).len()) == (2_usize)) as i32)) != 0;
    ok = ((ok as i32) & (((a) != (b)) as i32)) != 0;
    ok = ((ok as i32) & (((((*a).value) == (11)) && (((*b).value) == (22))) as i32)) != 0;
    ok = ((ok as i32)
        & ((Cpp17EqualityComparable::is_equal(
            (&mut a_it).bind_lvalue_const(),
            (&mut ((distinct).find(&(distinct_a)))).bind_lvalue_const(),
        )) as i32))
        != 0;
    ok = ((ok as i32)
        & ((Cpp17EqualityComparable::is_equal(
            (&mut b_it).bind_lvalue_const(),
            (&mut ((distinct).find(&(distinct_b)))).bind_lvalue_const(),
        )) as i32))
        != 0;
    ok = ((ok as i32)
        & ((NotEqualComparable::is_not_equal(
            (&mut b_it).bind_lvalue_const(),
            (&mut ((distinct).end())).bind_lvalue_const(),
        )) as i32))
        != 0;
    ok = ((ok as i32)
        & (((&mut (*(((&raw const (*(Indirection::indirection((&mut a_it).bind_lvalue_const())
            .as_ptr() as *const (Key, Mapped)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut Mapped)) as *mut Mapped)
            == (a_value)) as i32))
        != 0;
    ok = ((ok as i32)
        & ((((*(((&raw const (*(Indirection::indirection((&mut a_it).bind_lvalue_const()).as_ptr()
            as *const (Key, Mapped)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut Mapped))
            .value)
            == (11)) as i32))
        != 0;
    ok = ((ok as i32)
        & (({
            let _a: *const Key = &distinct_a;
            operator_eq_2(LvalueRef::bind(_a), LvalueRef::bind(&distinct_b))
        }) as i32))
        != 0;
    let mut distinct_count: usize = 0_usize;
    {
        let mut __begin1: BidirectionalIterator<(Key, Mapped)> = (distinct).begin();
        let mut __end1: BidirectionalIterator<(Key, Mapped)> = (distinct).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let entry: *const (Key, Mapped) =
                &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut (Key, Mapped)));
            if ((distinct_count) == (0_usize)) {
                ok =
                    ((ok as i32)
                        & (((((*(((&raw const (*(entry as *const (Key, Mapped))).0)
                            .bind_lvalue_const())
                        .as_ptr() as *const Key))
                            .order)
                            == (1))
                            && (((*(((&raw const (*(entry as *const (Key, Mapped))).1)
                                .bind_lvalue_const())
                            .as_ptr() as *const Mapped))
                                .value)
                                == (11))) as i32))
                        != 0;
            } else if ((distinct_count) == (1_usize)) {
                ok =
                    ((ok as i32)
                        & (((((*(((&raw const (*(entry as *const (Key, Mapped))).0)
                            .bind_lvalue_const())
                        .as_ptr() as *const Key))
                            .order)
                            == (2))
                            && (((*(((&raw const (*(entry as *const (Key, Mapped))).1)
                                .bind_lvalue_const())
                            .as_ptr() as *const Mapped))
                                .value)
                                == (22))) as i32))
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
            operator_eq_2(LvalueRef::bind(_a), LvalueRef::bind(&equivalent_b))
        }) as i32))
        != 0;
    let mut equivalent: Map<Key, (Key, Mapped)> = Map::new();
    let _dtor_equivalent = DestroyGuard::new(&raw mut equivalent);
    let before_equivalent: i32 =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0));
    let first: *mut Mapped = &mut (*(((equivalent)
        .subscript(&(equivalent_a), || <Mapped>::default_constructed()))
    .as_ptr() as *mut Mapped));
    (*first).value = 31;
    let mut first_it: BidirectionalIterator<(Key, Mapped)> = (equivalent).find(&(equivalent_a));
    let mut first_value: *mut Mapped =
        (&mut (*(((&raw const (*(Indirection::indirection((&mut first_it).bind_lvalue_const())
            .as_ptr() as *const (Key, Mapped)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut Mapped)) as *mut Mapped);
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0))
            == ((before_equivalent) + (1))) as i32))
        != 0;
    let second: *mut Mapped = &mut (*(((equivalent)
        .subscript(&(equivalent_b), || <Mapped>::default_constructed()))
    .as_ptr() as *mut Mapped));
    let reused: bool = ((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0))
        == ((before_equivalent) + (1)));
    ok = ((ok as i32) & (reused as i32)) != 0;
    ok = ((ok as i32) & ((((equivalent).len()) == (1_usize)) as i32)) != 0;
    if reused {
        ok = ((ok as i32)
            & ((NotEqualComparable::is_not_equal(
                (&mut first_it).bind_lvalue_const(),
                (&mut ((equivalent).end())).bind_lvalue_const(),
            )) as i32))
            != 0;
        ok = ((ok as i32) & (((first) == (second)) as i32)) != 0;
        ok = ((ok as i32)
            & ((Cpp17EqualityComparable::is_equal(
                (&mut first_it).bind_lvalue_const(),
                (&mut ((equivalent).find(&(equivalent_a)))).bind_lvalue_const(),
            )) as i32))
            != 0;
        ok = ((ok as i32)
            & ((Cpp17EqualityComparable::is_equal(
                (&mut first_it).bind_lvalue_const(),
                (&mut ((equivalent).find(&(equivalent_b)))).bind_lvalue_const(),
            )) as i32))
            != 0;
        ok = ((ok as i32)
            & (((&mut (*(((&raw const (*(Indirection::indirection(
                (&mut first_it).bind_lvalue_const(),
            )
            .as_ptr() as *const (Key, Mapped)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut Mapped)) as *mut Mapped)
                == (first_value)) as i32))
            != 0;
        ok = ((ok as i32)
            & (((((*(((&raw const (*(Indirection::indirection((&mut first_it).bind_lvalue_const())
                .as_ptr() as *const (Key, Mapped)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut Mapped))
                .value) == (31))
                && (((*second).value) == (31))) as i32))
            != 0;
        let mut equivalent_count: usize = 0_usize;
        {
            let mut __begin2: BidirectionalIterator<(Key, Mapped)> = (equivalent).begin();
            let mut __end2: BidirectionalIterator<(Key, Mapped)> = (equivalent).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let entry: *const (Key, Mapped) =
                    &(*((Indirection::indirection((&mut __begin2).bind_lvalue_const())).as_ptr()
                        as *mut (Key, Mapped)));
                ok =
                    ((ok as i32)
                        & (((((*(((&raw const (*(entry as *const (Key, Mapped))).0)
                            .bind_lvalue_const())
                        .as_ptr() as *const Key))
                            .order)
                            == (3))
                            && (((*(((&raw const (*(entry as *const (Key, Mapped))).1)
                                .bind_lvalue_const())
                            .as_ptr() as *const Mapped))
                                .value)
                                == (31))) as i32))
                        != 0;
                equivalent_count.prefix_inc();
            }
        }
        ok = ((ok as i32) & (((equivalent_count) == (1_usize)) as i32)) != 0;
    }
    ok = ((ok as i32)
        & (!({
            let _a: *const Key = &equivalent_a;
            operator_eq_2(LvalueRef::bind(_a), LvalueRef::bind(&equivalent_b))
        }) as i32))
        != 0;
    let later_key: Key = Key {
        order: 4,
        identity: 10,
    };
    let later: *mut Mapped = &mut (*(((equivalent)
        .subscript(&(later_key), || <Mapped>::default_constructed()))
    .as_ptr() as *mut Mapped));
    (*later).value = 41;
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0))
            == ((before_equivalent) + (2))) as i32))
        != 0;
    ok = ((ok as i32) & ((((equivalent).len()) == (2_usize)) as i32)) != 0;
    if reused {
        ok = ((ok as i32)
            & ((Cpp17EqualityComparable::is_equal(
                (&mut first_it).bind_lvalue_const(),
                (&mut ((equivalent).find(&(equivalent_a)))).bind_lvalue_const(),
            )) as i32))
            != 0;
        ok = ((ok as i32)
            & (((&mut (*(((&raw const (*(Indirection::indirection(
                (&mut first_it).bind_lvalue_const(),
            )
            .as_ptr() as *const (Key, Mapped)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut Mapped)) as *mut Mapped)
                == (first_value)) as i32))
            != 0;
        ok = ((ok as i32)
            & ((((*(((&raw const (*(Indirection::indirection((&mut first_it).bind_lvalue_const())
                .as_ptr() as *const (Key, Mapped)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut Mapped))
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
    let _dtor_matching = DestroyGuard::new(&raw mut matching);
    let matched: *mut Mapped = &mut (*(((matching)
        .subscript(&(matching_a), || <Mapped>::default_constructed()))
    .as_ptr() as *mut Mapped));
    (*matched).value = 51;
    let mut matched_it: BidirectionalIterator<(Key, Mapped)> = (matching).find(&(matching_a));
    let mut matched_value: *mut Mapped =
        (&mut (*(((&raw const (*(Indirection::indirection((&mut matched_it).bind_lvalue_const())
            .as_ptr() as *const (Key, Mapped)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut Mapped)) as *mut Mapped);
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0))
            == ((before_matching) + (1))) as i32))
        != 0;
    let matched_again: *mut Mapped = &mut (*(((matching)
        .subscript(&(matching_b), || <Mapped>::default_constructed()))
    .as_ptr() as *mut Mapped));
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0))
            == ((before_matching) + (1))) as i32))
        != 0;
    ok = ((ok as i32) & ((((matching).len()) == (1_usize)) as i32)) != 0;
    ok = ((ok as i32) & (((matched) == (matched_again)) as i32)) != 0;
    ok = ((ok as i32)
        & ((Cpp17EqualityComparable::is_equal(
            (&mut matched_it).bind_lvalue_const(),
            (&mut ((matching).find(&(matching_b)))).bind_lvalue_const(),
        )) as i32))
        != 0;
    ok =
        ((ok as i32)
            & (((&mut (*(((&raw const (*(Indirection::indirection(
                (&mut matched_it).bind_lvalue_const(),
            )
            .as_ptr() as *const (Key, Mapped)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut Mapped)) as *mut Mapped)
                == (matched_value)) as i32))
            != 0;
    ok = ((ok as i32)
        & ((((*(((&raw const (*(Indirection::indirection((&mut matched_it).bind_lvalue_const())
            .as_ptr() as *const (Key, Mapped)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut Mapped))
            .value)
            == (51)) as i32))
        != 0;
    let other: *mut Mapped = &mut (*(((matching)
        .subscript(&(matching_c), || <Mapped>::default_constructed()))
    .as_ptr() as *mut Mapped));
    (*other).value = 61;
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0))
            == ((before_matching) + (2))) as i32))
        != 0;
    ok = ((ok as i32) & ((((matching).len()) == (2_usize)) as i32)) != 0;
    ok = ((ok as i32)
        & ((Cpp17EqualityComparable::is_equal(
            (&mut matched_it).bind_lvalue_const(),
            (&mut ((matching).find(&(matching_a)))).bind_lvalue_const(),
        )) as i32))
        != 0;
    ok =
        ((ok as i32)
            & (((&mut (*(((&raw const (*(Indirection::indirection(
                (&mut matched_it).bind_lvalue_const(),
            )
            .as_ptr() as *const (Key, Mapped)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut Mapped)) as *mut Mapped)
                == (matched_value)) as i32))
            != 0;
    ok = ((ok as i32)
        & ((((*(((&raw const (*(Indirection::indirection((&mut matched_it).bind_lvalue_const())
            .as_ptr() as *const (Key, Mapped)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut Mapped))
            .value)
            == (51)) as i32))
        != 0;
    return if ok { 0 } else { 1 };
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Key {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_lt_1(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Key {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<()> for Mapped {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        Mapped::constructor_1(__return);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Key {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const default_constructions_0);
}

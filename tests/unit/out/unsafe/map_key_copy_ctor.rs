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
pub static mut moves_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut made_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits, CppRecord, DefaultInitializable, TriviallyDestructible, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Key >>)]
#[constructor(constructor_3, RvalueRef<Key >)]
pub struct Key {
    pub k: i32,
}
impl Key {
    pub unsafe fn constructor_1(this: *mut Self, mut k: i32) {
        (&raw mut (*this).k).write(k);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Key>>) {
        let o = (o.as_ptr() as *const Key);
        (&raw mut (*this).k).write((*o).k);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Key>) {
        let o = (o.as_ptr() as *mut Key);
        (&raw mut (*this).k).write((*o).k);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)).prefix_inc();
    }
    pub unsafe fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Key>>) -> bool {
        let this = (this.as_ptr() as *const Key);
        let o = (o.as_ptr() as *const Key);
        return (((*this).k) < ((*o).k));
    }
}
operators!(
    Key,
    is_less = |__lhs, __rhs| {
        Key::operator_lt(LvalueRef::bind(&raw const (*__lhs)), LvalueRef::bind(__rhs))
    },
);
pub unsafe fn make_key_3(__return: *mut Key, mut k: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_2)).prefix_inc();
    Key::constructor_1(__return, k);
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut ok: bool = true;
    object!(m, (Map<Key, (Key, i32)>), |m| (m).write(Map::new()));
    object!(a, Key::constructor_1(1));
    object!(b, Key::constructor_1(2));
    object!(c, Key::constructor_1(3));
    (*(m).subscript(&(a), || 0_i32)) = 10;
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (1)) as i32))
        != 0;
    (*(m).subscript(&(b), || 0_i32)) = 20;
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (2)) as i32))
        != 0;
    (*(m).subscript(&(a), || 0_i32)) = 11;
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (2)) as i32))
        != 0;
    {
        temporary!(__tmp_1: BidirectionalIterator<(Key, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_0: *mut (Key, i32) = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & ((((*(*temporary!(
                __tmp_0,
                (&raw mut __tmp_0).write(
                    Indirection::indirection(
                        (temporary!(__tmp_1, (&raw mut __tmp_1).write((m).find(&(a)))))
                            .bind_lvalue_const()
                    )
                    .as_ptr()
                )
            )))
            .1) == (11)) as i32))
            != 0
    };
    ok = ((ok as i32) & ((((*(m).get(&(b)).expect("out of range!")).1) == (20)) as i32)) != 0;
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (2)) as i32))
        != 0;
    {
        temporary!(__tmp_2: Key = ZeroInitialization::zero_init());
        (*(m).subscript_move(
            (temporary!(__tmp_2, make_key_3(&raw mut __tmp_2, 4,))),
            || 0_i32,
        )) = 40
    };
    {
        temporary!(__tmp_3: Key = ZeroInitialization::zero_init());
        (*(m).subscript_move(
            (temporary!(__tmp_3, make_key_3(&raw mut __tmp_3, 4,))),
            || 0_i32,
        )) = 41
    };
    ok = ((ok as i32)
        & (((((*std::cell::LazyCell::force_mut(&mut *&raw mut made_2)) == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (2)))
            as i32))
        != 0;
    (*(m).subscript_move((&mut c), || 0_i32)) = 30;
    (*(m).subscript_move((&mut c), || 0_i32)) = 31;
    ok = ((ok as i32)
        & (((((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (2)))
            && ((c.k) == (3))) as i32))
        != 0;
    {
        temporary!(__tmp_4: usize = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & (((*temporary!(__tmp_4, (&raw mut __tmp_4).write((m).len()))) == (4_usize)) as i32))
            != 0
    };
    {
        temporary!(__tmp_6: BidirectionalIterator<(Key, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: *mut (Key, i32) = ZeroInitialization::zero_init());
        (*(m).subscript(
            &((*(*temporary!(
                __tmp_5,
                (&raw mut __tmp_5).write(
                    Indirection::indirection(
                        (temporary!(__tmp_6, (&raw mut __tmp_6).write((m).begin())))
                            .bind_lvalue_const()
                    )
                    .as_ptr()
                )
            )))
            .0),
            || 0_i32,
        )) += 1
    };
    ok = ((ok as i32)
        & ((((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (2))
            && ((*(m).subscript(&(a), || 0_i32)) == (12))) as i32))
        != 0;
    let mut first: *const Key = {
        temporary!(__tmp_8: BidirectionalIterator<(Key, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: *mut (Key, i32) = ZeroInitialization::zero_init());
        (&(*(*temporary!(
            __tmp_7,
            (&raw mut __tmp_7).write(
                Indirection::indirection(
                    (temporary!(__tmp_8, (&raw mut __tmp_8).write((m).begin())))
                        .bind_lvalue_const()
                )
                .as_ptr()
            )
        )))
        .0 as *const Key)
    };
    {
        temporary!(__tmp_9: Key = ZeroInitialization::zero_init());
        (*(m).subscript_move(
            (temporary!(__tmp_9, Key::constructor_1(&raw mut __tmp_9, 0))),
            || 0_i32,
        )) = 0
    };
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (3)) as i32))
        != 0;
    {
        temporary!(__tmp_11: BidirectionalIterator<(Key, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_10: *mut (Key, i32) = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & (((&(*(*temporary!(
                __tmp_10,
                (&raw mut __tmp_10).write(
                    Indirection::indirection(
                        (temporary!(__tmp_11, (&raw mut __tmp_11).write((m).find(&(a)))))
                            .bind_lvalue_const()
                    )
                    .as_ptr()
                )
            )))
            .0 as *const Key)
                == (first)) as i32))
            != 0
    };
    object!(n, (Map<Key, (Key, i32)>), |n| {
        CopyConstructible::copy_constructor((n), (&raw const *(&mut m)).bind_lvalue_const())
    });
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((2) + (5))) as i32))
        != 0;
    {
        temporary!(__tmp_12: usize = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & ((((*temporary!(__tmp_12, (&raw mut __tmp_12).write((n).len()))) == (5_usize))
                && ((*(n).subscript(&(a), || 0_i32)) == (12))) as i32))
            != 0
    };
    {
        temporary!(__tmp_13: BidirectionalIterator<(Key, i32)> = ZeroInitialization::zero_init());
        {
            let mut __v: BidirectionalIterator<(Key, i32)> = ZeroInitialization::zero_init();
            (&raw mut __v).write(
                (m).erase(
                    &*(temporary!(__tmp_13, (&raw mut __tmp_13).write((m).find(&(a)))))
                        .bind_parameter_object()
                        .as_ptr(),
                ),
            );
        }
    };
    ok = ((ok as i32) & ((((m).erase_key(&(b))) == (1_usize)) as i32)) != 0;
    ok = ((ok as i32) & ((((m).erase_key(&(b))) == (0_usize)) as i32)) != 0;
    {
        temporary!(__tmp_15: BidirectionalIterator<(Key, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: *mut (Key, i32) = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & ((((m).erase_key(
                &((*(*temporary!(
                    __tmp_14,
                    (&raw mut __tmp_14).write(
                        Indirection::indirection(
                            (temporary!(__tmp_15, (&raw mut __tmp_15).write((m).begin())))
                                .bind_lvalue_const()
                        )
                        .as_ptr()
                    )
                )))
                .0),
            )) == (1_usize)) as i32))
            != 0
    };
    ok = ((ok as i32)
        & ((((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (7))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (3)))
            as i32))
        != 0;
    {
        temporary!(__tmp_16: usize = ZeroInitialization::zero_init());
        temporary!(__tmp_17: usize = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & ((((*temporary!(__tmp_16, (&raw mut __tmp_16).write((m).len()))) == (2_usize))
                && ((*temporary!(__tmp_17, (&raw mut __tmp_17).write((n).len()))) == (5_usize)))
                as i32))
            != 0
    };
    let mut sum: i32 = 0;
    {
        object!(__begin1, (BidirectionalIterator<(Key, i32)>), |__begin1| {
            (__begin1).write((m).begin())
        });
        object!(__end1, (BidirectionalIterator<(Key, i32)>), |__end1| {
            (__end1).write((m).end())
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let entry: *const (Key, i32) =
                &(*Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr());
            sum += (((*entry).0.k) * ((*entry).1));
        }
    }
    ok = ((ok as i32) & (((sum) == (((3) * (31)) + ((4) * (41)))) as i32)) != 0;
    ok = ((ok as i32)
        & ((((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (7))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (3)))
            as i32))
        != 0;
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_2)),
    );
    return if ok { 0 } else { 1 };
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
    std::cell::LazyCell::force(&*&raw const moves_1);
    std::cell::LazyCell::force(&*&raw const made_2);
}

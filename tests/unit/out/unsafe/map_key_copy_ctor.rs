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
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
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
    let mut m: Map<Key, (Key, i32)> = Map::new();
    let _dtor_m = std::mem::DropGuard::new(&raw mut m, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    object!(a, Key::constructor_1(1));
    object!(b, Key::constructor_1(2));
    object!(c, Key::constructor_1(3));
    (*(((m).subscript(&(a), || 0_i32)).as_ptr() as *mut i32)) = 10;
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (1)) as i32))
        != 0;
    (*(((m).subscript(&(b), || 0_i32)).as_ptr() as *mut i32)) = 20;
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (2)) as i32))
        != 0;
    (*(((m).subscript(&(a), || 0_i32)).as_ptr() as *mut i32)) = 11;
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (2)) as i32))
        != 0;
    {
        temporary!(__tmp_0: BidirectionalIterator<(Key, i32)> = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & (((*(((&raw const (*(Indirection::indirection(
                (temporary!(__tmp_0, (&raw mut __tmp_0).write((m).find(&(a))))).bind_lvalue_const(),
            )
            .as_ptr() as *const (Key, i32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (11)) as i32))
            != 0
    };
    ok = ((ok as i32)
        & ((((&raw mut (*(m).get(&(b)).expect("out of range!")).1)
            .bind_lvalue()
            .read())
            == (20)) as i32))
        != 0;
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (2)) as i32))
        != 0;
    {
        temporary!(__tmp_1: Key = ZeroInitialization::zero_init());
        (*(((m).subscript_move(
            (temporary!(__tmp_1, make_key_3(&raw mut __tmp_1, 4,))),
            || 0_i32,
        ))
        .as_ptr() as *mut i32)) = 40
    };
    {
        temporary!(__tmp_2: Key = ZeroInitialization::zero_init());
        (*(((m).subscript_move(
            (temporary!(__tmp_2, make_key_3(&raw mut __tmp_2, 4,))),
            || 0_i32,
        ))
        .as_ptr() as *mut i32)) = 41
    };
    ok = ((ok as i32)
        & (((((*std::cell::LazyCell::force_mut(&mut *&raw mut made_2)) == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (2)))
            as i32))
        != 0;
    (*(((m).subscript_move((&mut c), || 0_i32)).as_ptr() as *mut i32)) = 30;
    (*(((m).subscript_move((&mut c), || 0_i32)).as_ptr() as *mut i32)) = 31;
    ok = ((ok as i32)
        & (((((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (2)))
            && ((c.k) == (3))) as i32))
        != 0;
    ok = ((ok as i32) & ((((m).len()) == (4_usize)) as i32)) != 0;
    {
        temporary!(__tmp_3: BidirectionalIterator<(Key, i32)> = ZeroInitialization::zero_init());
        (*(((m).subscript(
            &(*(((&raw const (*(Indirection::indirection(
                (temporary!(__tmp_3, (&raw mut __tmp_3).write((m).begin()))).bind_lvalue_const(),
            )
            .as_ptr() as *const (Key, i32)))
                .0)
                .bind_lvalue_const())
            .as_ptr() as *const Key)),
            || 0_i32,
        ))
        .as_ptr() as *mut i32)) += 1
    };
    ok = ((ok as i32)
        & ((((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (2))
            && (((m).subscript(&(a), || 0_i32).read()) == (12))) as i32))
        != 0;
    let mut first: *const Key = {
        temporary!(__tmp_4: BidirectionalIterator<(Key, i32)> = ZeroInitialization::zero_init());
        (&(*(((&raw const (*(Indirection::indirection(
            (temporary!(__tmp_4, (&raw mut __tmp_4).write((m).begin()))).bind_lvalue_const(),
        )
        .as_ptr() as *const (Key, i32)))
            .0)
            .bind_lvalue_const())
        .as_ptr() as *const Key)) as *const Key)
    };
    {
        temporary!(__tmp_5: Key = ZeroInitialization::zero_init());
        (*(((m).subscript_move(
            (temporary!(__tmp_5, Key::constructor_1(&raw mut __tmp_5, 0))),
            || 0_i32,
        ))
        .as_ptr() as *mut i32)) = 0
    };
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (3)) as i32))
        != 0;
    {
        temporary!(__tmp_6: BidirectionalIterator<(Key, i32)> = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & (((&(*(((&raw const (*(Indirection::indirection(
                (temporary!(__tmp_6, (&raw mut __tmp_6).write((m).find(&(a))))).bind_lvalue_const(),
            )
            .as_ptr() as *const (Key, i32)))
                .0)
                .bind_lvalue_const())
            .as_ptr() as *const Key)) as *const Key)
                == (first)) as i32))
            != 0
    };
    object!(n, (Map<Key, (Key, i32)>), |n| Constructor::construct(
        (n),
        ((&raw const *(&mut m)).bind_lvalue_const(),)
    ));
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((2) + (5))) as i32))
        != 0;
    ok = ((ok as i32)
        & (((((n).len()) == (5_usize)) && (((n).subscript(&(a), || 0_i32).read()) == (12)))
            as i32))
        != 0;
    {
        temporary!(__tmp_7: BidirectionalIterator<(Key, i32)> = ZeroInitialization::zero_init());
        {
            let mut __v: BidirectionalIterator<(Key, i32)> = ZeroInitialization::zero_init();
            (&raw mut __v).write(
                (m).erase(
                    &*(temporary!(__tmp_7, (&raw mut __tmp_7).write((m).find(&(a)))))
                        .bind_parameter_object()
                        .as_ptr(),
                ),
            );
        }
    };
    ok = ((ok as i32) & ((((m).erase_key(&(b))) == (1_usize)) as i32)) != 0;
    ok = ((ok as i32) & ((((m).erase_key(&(b))) == (0_usize)) as i32)) != 0;
    {
        temporary!(__tmp_8: BidirectionalIterator<(Key, i32)> = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & ((((m).erase_key(
                &(*(((&raw const (*(Indirection::indirection(
                    (temporary!(__tmp_8, (&raw mut __tmp_8).write((m).begin())))
                        .bind_lvalue_const(),
                )
                .as_ptr() as *const (Key, i32)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr() as *const Key)),
            )) == (1_usize)) as i32))
            != 0
    };
    ok = ((ok as i32)
        & ((((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (7))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (3)))
            as i32))
        != 0;
    ok = ((ok as i32) & (((((m).len()) == (2_usize)) && (((n).len()) == (5_usize))) as i32)) != 0;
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
                &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut (Key, i32)));
            sum += (((*(((&raw const (*(entry as *const (Key, i32))).0).bind_lvalue_const())
                .as_ptr() as *const Key))
                .k)
                * (*(((&raw const (*(entry as *const (Key, i32))).1).bind_lvalue_const()).as_ptr()
                    as *const i32)));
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
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Key {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_lt(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Key {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        Key::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Key {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Key::constructor_3(__return, RvalueRef::bind(args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
    std::cell::LazyCell::force(&*&raw const moves_1);
    std::cell::LazyCell::force(&*&raw const made_2);
}

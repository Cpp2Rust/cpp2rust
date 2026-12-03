extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut copies_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moves_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default)]
pub struct Elem {
    pub v: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for Elem {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).v).write(v);
    }
}
impl ConvertibleToUnsafe<Elem> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for Elem {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <Elem as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Elem> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for Elem {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <Elem as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Elem> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for Elem {
    unsafe fn constructor(this: *mut Self, (other,): (LvalueRefUnsafe<Const<Elem>>,)) {
        let other = (other.as_ptr() as *const Elem);
        (&raw mut (*this).v).write((((*other).v) + (100)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
impl CopyConstructibleUnsafe for Elem {}
impl ConvertibleToUnsafe<Elem> for LvalueRefUnsafe<Const<Elem>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for Elem {
    unsafe fn constructor(this: *mut Self, (other,): (RvalueRefUnsafe<Elem>,)) {
        let other = (other.as_ptr() as *mut Elem);
        (&raw mut (*this).v).write((((*other).v) + (1000)));
        (*other).v = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)).prefix_inc();
    }
}
impl MoveConstructibleUnsafe for Elem {}
impl ConvertibleToUnsafe<Elem> for RvalueRefUnsafe<Elem> {}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, MemberwiseUnsafe, Default,
)]
#[memberwise(copy_constructor, move_constructor)]
pub struct Two {
    pub a: Elem,
    pub b: Elem,
}
pub unsafe fn make_two_2(__return: *mut Two) {
    __return.write(Two {
        a: {
            let mut __v: Elem = <Elem>::zero_init();
            <Elem as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (1,));
            __v
        },
        b: {
            let mut __v: Elem = <Elem>::zero_init();
            <Elem as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (2,));
            __v
        },
    });
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut t: Two = Two {
        a: {
            let mut __v: Elem = <Elem>::zero_init();
            <Elem as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (1,));
            __v
        },
        b: {
            let mut __v: Elem = <Elem>::zero_init();
            <Elem as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (2,));
            __v
        },
    };
    let mut base_copies: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0));
    let mut base_moves: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1));
    let mut __decomp_3: Two = {
        let mut __v: Two = <Two>::zero_init();
        ConvertibleToUnsafe::convert(<LvalueRefUnsafe<Const<Two>>>::bind(&t), &raw mut __v);
        __v
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((base_copies) + (2))));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (base_moves)));
    assert!(((__decomp_3.a.v) == (101)));
    assert!(((__decomp_3.b.v) == (102)));
    let __decomp_4: *mut Two = &mut t;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((base_copies) + (2))));
    assert!((((*__decomp_4).a.v) == (1)));
    (*__decomp_4).a.v = 50;
    assert!(((t.a.v) == (50)));
    let mut __decomp_5: Two = {
        let mut __v: Two = <Two>::zero_init();
        ConvertibleToUnsafe::convert(<RvalueRefUnsafe<Two>>::bind(&mut t), &raw mut __v);
        __v
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == ((base_moves) + (2))));
    assert!(((__decomp_5.a.v) == (1050)));
    assert!(((__decomp_5.b.v) == (1002)));
    assert!(((t.a.v) == (-1_i32)));
    let mut before_copies: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0));
    let mut before_moves: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1));
    let mut __decomp_6: Two = {
        let mut __v: Two = <Two>::zero_init();
        (unsafe { make_two_2(&raw mut __v) });
        __v
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (before_copies)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (before_moves)));
    assert!(((__decomp_6.a.v) == (1)));
    let mut p: (Elem, Elem) = (
        {
            let mut __tmp_0: Elem = <Elem>::zero_init();
            <Elem as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __tmp_0, (7,));
            {
                let mut __v: Elem = <Elem>::zero_init();
                <Elem as ConstructibleFromUnsafe<(RvalueRefUnsafe<Elem>,)>>::constructor(
                    &raw mut __v,
                    (RvalueRefUnsafe::bind(&mut __tmp_0),),
                );
                __v
            }
        },
        {
            let mut __tmp_1: Elem = <Elem>::zero_init();
            <Elem as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __tmp_1, (8,));
            {
                let mut __v: Elem = <Elem>::zero_init();
                <Elem as ConstructibleFromUnsafe<(RvalueRefUnsafe<Elem>,)>>::constructor(
                    &raw mut __v,
                    (RvalueRefUnsafe::bind(&mut __tmp_1),),
                );
                __v
            }
        },
    );
    before_copies = (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0));
    let mut __decomp_7: (Elem, Elem) = (
        copy_constructed_unsafe(&raw const (*&mut p).0),
        copy_constructed_unsafe(&raw const (*&mut p).1),
    );
    let x: *mut Elem = &mut *__decomp_7.get_mut::<0>();
    let y: *mut Elem = &mut *__decomp_7.get_mut::<1>();
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((before_copies) + (2)))
    );
    assert!((((*x).v) == ((p.0.v) + (100))));
    assert!((((*y).v) == ((p.1.v) + (100))));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
    std::cell::LazyCell::force(&*&raw const moves_1);
}

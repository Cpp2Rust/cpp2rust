extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
)]
#[byte_size(8)]
pub struct S {
    #[offset(0)]
    pub n: i32,
    #[offset(4)]
    #[byte_size(1)]
    #[array_len(1)]
    pub name: Box<[i8]>,
}
impl Default for S {
    fn default() -> Self {
        {
            S {
                n: 0_i32,
                name: (0..1).map(|_| 0_i8).collect::<Box<[i8]>>(),
            }
        }
    }
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(8)]
pub struct E {
    #[offset(0)]
    pub id: i32,
    #[offset(4)]
    pub w: i32,
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
)]
#[byte_size(16)]
pub struct T {
    #[offset(0)]
    pub n: i32,
    #[offset(4)]
    pub cap: i32,
    #[offset(8)]
    #[byte_size(8)]
    #[array_len(1)]
    pub a: Box<[E]>,
}
impl Default for T {
    fn default() -> Self {
        {
            T {
                n: 0_i32,
                cap: 0_i32,
                a: (0..1).map(|_| <E>::default()).collect::<Box<[E]>>(),
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut s: Ptr<S> = libcc2rs::calloc_refcount(1_usize, (8usize as usize).wrapping_add(8_usize))
        .reinterpret_cast::<S>();
    assert!((!((s).is_null())));
    {
        let mut __tmp_0 = { (array_field_ptr!(s, name)).to_any() };
        __tmp_0.memcpy(
            &(Ptr::<i8>::from_string_literal(b"abcdefg")).to_any(),
            8_usize,
        );
        (__tmp_0).clone()
    };
    field!(s, n).write(5);
    assert!((s.with(|__s| __s.n) == 5));
    assert!(
        ({
            let mut __it1 = array_field_ptr!(s, name).to_c_string_iterator();
            let mut __it2 = Ptr::<i8>::from_string_literal(b"abcdefg").to_c_string_iterator();
            loop {
                let __c1 = __it1.next();
                let __c2 = __it2.next();
                if __c1 != __c2 {
                    break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
                }
                if __c1.is_none() {
                    break 0;
                }
            }
        } == 0)
    );
    libcc2rs::free_refcount((s).to_any());
    let mut t: Ptr<T> =
        libcc2rs::malloc_refcount((16usize as usize).wrapping_add((8usize as usize)))
            .reinterpret_cast::<T>();
    assert!((!((t).is_null())));
    field!(t, n).write(2);
    field!(t, cap).write(2);
    field!(array_elem!(t, a, 0), id).write(10);
    field!(array_elem!(t, a, 1), w).write(20);
    field!(t, n).write(3);
    assert!(
        ((array_elem!(t, a, 0).with(|__s| __s.id) == 10)
            && (array_elem!(t, a, 1).with(|__s| __s.w) == 20))
    );
    let mut tail: Ptr<E> = (t.offset((1) as isize)).reinterpret_cast::<E>();
    assert!(({ (tail).clone() } == { (array_field_ptr!(t, a).offset((1) as isize)) }));
    field!(elem!(tail, 0), id).write(30);
    field!(t, cap).write(4);
    assert!(
        ((array_elem!(t, a, 1).with(|__s| __s.id) == 30)
            && (array_elem!(t, a, 1).with(|__s| __s.w) == 20))
    );
    assert!(((t.with(|__s| __s.n) == 3) && (t.with(|__s| __s.cap) == 4)));
    libcc2rs::free_refcount((t).to_any());
    return 0;
}
pub fn __cpp2rust_init_globals() {}

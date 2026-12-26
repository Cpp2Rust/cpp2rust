extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct S {
    #[offset(0)]
    pub before: i32,
    #[offset(4)]
    #[byte_size(4)]
    #[array_len(4)]
    pub mask: Box<[u8]>,
    #[offset(8)]
    pub after: i32,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct Inner {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(2)]
    pub a: Box<[i32]>,
    #[offset(8)]
    pub b: i32,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(12)]
    pub inner: Inner,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let o: Value<Outer> = Rc::new(RefCell::new(Outer {
        inner: Inner {
            a: Box::<[_]>::from([0_i32; 2]),
            b: 0_i32,
        },
    }));
    let mut p: Ptr<Inner> = (field_ptr!(o.as_pointer(), inner));
    assert!(
        ((({ array_field_ptr!(p, a).offset((2) as isize) } == { (field_ptr!(p, b)) }) as i32)
            == ((({ array_field_ptr!(p, a).offset((2) as isize) } <= { (field_ptr!(p, b)) })
                && ({ array_field_ptr!(p, a).offset((2) as isize) } >= { (field_ptr!(p, b)) }))
                as i32))
    );
    let mut s: Ptr<S> = libcc2rs::c_malloc((12usize)).reinterpret_cast::<S>();
    assert!((!((s).is_null())));
    field!(s, before).write(1);
    {
        let mut __tmp_0 = { (array_field_ptr!(s, mask)).to_any() };
        (__tmp_0).memset((5) as u8, (::std::mem::size_of::<[u8; 4]>()));
        ((__tmp_0).clone())
    };
    field!(s, after).write(2);
    (array_field_ptr!(s, mask)).write(7_u8);
    let out: Value<Box<[u8]>> = Rc::new(RefCell::new((0..4).map(|_| 0_u8).collect::<Box<[u8]>>()));
    {
        let mut __tmp_1 = { (out.decay()).to_any() };
        (__tmp_1).memcpy(
            &((array_field_ptr!(s, mask)).to_any()),
            (::std::mem::size_of::<[u8; 4]>()),
        );
        ((__tmp_1).clone())
    };
    assert!(
        ({
            ((((*out.borrow())[(0) as usize] as i32) == 7)
                && (((*out.borrow())[(3) as usize] as i32) == 5))
        })
    );
    assert!(((s.with(|__s| __s.before) == 1) && (s.with(|__s| __s.after) == 2)));
    libcc2rs::c_free(((s).to_any()));
    return 0;
}
pub fn __cpp2rust_init_globals() {}

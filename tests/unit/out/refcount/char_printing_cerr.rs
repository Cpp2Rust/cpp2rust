extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(vec_, (CxxVector<u8>), |vec_| Constructor::constructor(
        (vec_.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([195_u8, 167_u8,])))).decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let mut i: i32 = 27;
    let str: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"bar.")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_str = std::mem::DropGuard::new(str.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    write!((libcc2rs::cerr().bind_lvalue()).as_pointer(), "{:} a", i,);
    (libcc2rs::cerr().bind_lvalue()).as_pointer().write_all(
        &([
            (&[
                ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                    .as_pointer()
                    .read()) as u8,
            ] as &[u8]),
            (&[
                ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                    .as_pointer()
                    .read()) as u8,
            ] as &[u8]),
            (&[('o' as i8) as u8] as &[u8]),
            (&(*str.borrow())
                .split_last()
                .unwrap()
                .1
                .iter()
                .map(|&c| c as u8)
                .collect::<Vec<u8>>() as &[u8]),
            (b"\n" as &[u8]),
        ]
        .concat()),
    );
    write!((libcc2rs::cerr().bind_lvalue()).as_pointer(), "0x{:x}", 27,);
    (libcc2rs::cerr().bind_lvalue()).as_pointer().write_all(
        &([
            (b" a\xc3\xa7ordas?" as &[u8]),
            (&[('\n' as i8) as u8] as &[u8]),
            (b"Sim, 0x" as &[u8]),
        ]
        .concat()),
    );
    write!((libcc2rs::cerr().bind_lvalue()).as_pointer(), "{:x}.\n", i,);
    write!(
        (libcc2rs::cerr().bind_lvalue()).as_pointer(),
        "Hello, World!\n",
    );
    (libcc2rs::cerr().bind_lvalue()).as_pointer().write_all(
        &([
            (&[
                ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                    .as_pointer()
                    .read()) as u8,
            ] as &[u8]),
            (&[('\n' as i8) as u8] as &[u8]),
            (&[
                ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                    .as_pointer()
                    .read()) as u8,
            ] as &[u8]),
            (&[('\n' as i8) as u8] as &[u8]),
        ]
        .concat()),
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}

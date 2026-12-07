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
    let vec_: Value<CxxVector<u8, CxxStdAllocator<u8>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<u8 , CxxStdAllocator<u8 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 195_u8 , 167_u8 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<u8 >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    let mut i: i32 = 27;
    let str: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"bar.").to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    write!(libcc2rs::cerr(), "{:} a", i,);
    libcc2rs::cerr().write_all(
        &([
            (&[(CxxVector::element(
                (vec_.as_pointer()).bind::<LvalueRef<CxxVector<u8, CxxStdAllocator<u8>>>>(),
                0_usize,
            )
            .read()) as u8] as &[u8]),
            (&[(CxxVector::element(
                (vec_.as_pointer()).bind::<LvalueRef<CxxVector<u8, CxxStdAllocator<u8>>>>(),
                1_usize,
            )
            .read()) as u8] as &[u8]),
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
    write!(libcc2rs::cerr(), "0x{:x}", 27,);
    libcc2rs::cerr().write_all(
        &([
            (b" a\xc3\xa7ordas?" as &[u8]),
            (&[('\n' as i8) as u8] as &[u8]),
            (b"Sim, 0x" as &[u8]),
        ]
        .concat()),
    );
    write!(libcc2rs::cerr(), "{:x}.\n", i,);
    write!(libcc2rs::cerr(), "Hello, World!\n",);
    libcc2rs::cerr().write_all(
        &([
            (&[(CxxVector::element(
                (vec_.as_pointer()).bind::<LvalueRef<CxxVector<u8, CxxStdAllocator<u8>>>>(),
                0_usize,
            )
            .read()) as u8] as &[u8]),
            (&[('\n' as i8) as u8] as &[u8]),
            (&[(CxxVector::element(
                (vec_.as_pointer()).bind::<LvalueRef<CxxVector<u8, CxxStdAllocator<u8>>>>(),
                1_usize,
            )
            .read()) as u8] as &[u8]),
            (&[('\n' as i8) as u8] as &[u8]),
        ]
        .concat()),
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}

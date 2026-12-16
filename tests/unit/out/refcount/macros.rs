extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn base_name_0(mut path: Ptr<i8>) -> Ptr<i8> {
    let mut slash: Ptr<i8> = {
        let __t = (('/' as i8) as i32) as i8;
        match path
            .to_c_string_iterator()
            .enumerate()
            .filter(|__e| __e.1 == __t)
            .last()
        {
            Some((__i, _)) => path.offset(__i),
            None => {
                if __t == 0 {
                    path.offset(path.to_c_string_iterator().count())
                } else {
                    Ptr::null()
                }
            }
        }
    };
    return if !(slash).is_null() {
        slash.offset((1) as isize)
    } else {
        path
    };
}
pub fn log_1(mut file: Ptr<i8>, mut line: i32, mut func: Ptr<i8>) {
    printf!(b"%s %d %s\n", (file).clone(), line, (func).clone());
}
pub fn line_2() -> i32 {
    return (line!() as u32 as i32);
}
pub fn function_3() -> Ptr<i8> {
    return Ptr::<i8>::from_string_literal(b"function")
        .decay()
        .cast_mut();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(
        b"%s %d %s\n",
        Ptr::<i8>::from_string_literal(b"macros.cpp")
            .decay()
            .cast_mut(),
        19,
        Ptr::<i8>::from_string_literal(b"main").decay().cast_mut()
    );
    ({
        log_1(
            Ptr::<i8>::from_string_literal(b"macros.cpp")
                .decay()
                .cast_mut(),
            20,
            Ptr::<i8>::from_string_literal(b"main").decay().cast_mut(),
        )
    });
    assert!((line!() as u32 > 0_u32));
    assert!(
        (((elem!(
            ({
                base_name_0(
                    Ptr::<i8>::from_string_literal(file!().as_bytes())
                        .decay()
                        .cast_mut(),
                )
            }),
            0
        )
        .read()) as i32)
            != (('\0' as i8) as i32))
    );
    assert!((({ line_2() }) > 0));
    printf!(b"%s\n", ({ function_3() }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}

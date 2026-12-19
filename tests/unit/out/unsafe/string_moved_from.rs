#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn print_moved_from_0(
    mut label: *const libc::c_char,
    from: LvalueRef<Const<Vec<libc::c_char>>>,
    to: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let from = (from.as_ptr() as *const Vec<libc::c_char>);
    let to = (to.as_ptr() as *const Vec<libc::c_char>);
    let mut sub: Vec<libc::c_char> = {
        let __range = (0_usize)
            ..::std::cmp::min(
                (0_usize) + (0_usize),
                (*(from as *const Vec<libc::c_char>)).len() - 1,
            );
        let mut __tmp1 = (&*(from as *const Vec<libc::c_char>))[__range].to_vec();
        __tmp1.push(0);
        __tmp1
    };
    let _dtor_sub = std::mem::DropGuard::new(&raw mut sub, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    libc::printf(
        c"%s: %zu %zu %d %zu %d [%s]\n".as_ptr() as *const libc::c_char,
        (label),
        ((*from).len() - 1),
        ((sub).len() - 1),
        ((*(*from).as_ptr().offset((0) as isize)) as i32),
        ((*to).len() - 1),
        ((*(sub).as_ptr().offset((0) as isize)) as i32),
        ((*to).as_ptr()),
    );
}
pub unsafe fn return_local_1(__return: *mut Vec<libc::c_char>) {
    let mut word: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"returned local".as_ptr()),
        (0..)
            .take_while(|&i| *(c"returned local".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_word = std::mem::DropGuard::new(&raw mut word, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    (__return).write(std::mem::replace(&mut (word), vec![0]));
    return;
}
pub unsafe fn return_parameter_2(
    __return: *mut Vec<libc::c_char>,
    word: ParameterObject<Vec<libc::c_char>>,
) {
    let word = (word.as_ptr() as *mut Vec<libc::c_char>);
    (__return).write(std::mem::replace(&mut (*word), vec![0]));
    return;
}
pub unsafe fn return_reference_3(
    __return: *mut Vec<libc::c_char>,
    word: LvalueRef<Vec<libc::c_char>>,
) {
    let word = (word.as_ptr() as *mut Vec<libc::c_char>);
    (__return).write(std::mem::replace(&mut (*word), vec![0]));
    return;
}
pub unsafe fn return_rvalue_reference_4(
    __return: *mut Vec<libc::c_char>,
    word: RvalueRef<Vec<libc::c_char>>,
) {
    let word = (word.as_ptr() as *mut Vec<libc::c_char>);
    (__return).write(std::mem::replace(&mut (*word), vec![0]));
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut empty: Vec<libc::c_char> = vec![0];
    let _dtor_empty = std::mem::DropGuard::new(&raw mut empty, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    object!(from_empty, (Vec<libc::c_char>), |from_empty| (from_empty)
        .write(std::mem::replace(&mut (empty), vec![0])));
    print_moved_from_0(
        c"construct empty".as_ptr(),
        LvalueRef::bind(&empty),
        LvalueRef::bind(&from_empty),
    );
    let mut word: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"hello".as_ptr()),
        (0..)
            .take_while(|&i| *(c"hello".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_word = std::mem::DropGuard::new(&raw mut word, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    object!(from_word, (Vec<libc::c_char>), |from_word| (from_word)
        .write(std::mem::replace(&mut (word), vec![0])));
    print_moved_from_0(
        c"construct word".as_ptr(),
        LvalueRef::bind(&word),
        LvalueRef::bind(&from_word),
    );
    let mut long_word: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"a string that does not fit in place".as_ptr()),
        (0..)
            .take_while(|&i| *(c"a string that does not fit in place".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_long_word = std::mem::DropGuard::new(&raw mut long_word, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut assigned: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"x".as_ptr()),
        (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_assigned = std::mem::DropGuard::new(&raw mut assigned, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    {
        (assigned) = (std::mem::replace(&mut long_word, vec![0]));
        (&raw mut (assigned)).bind_lvalue()
    };
    print_moved_from_0(
        c"assign long".as_ptr(),
        LvalueRef::bind(&long_word),
        LvalueRef::bind(&assigned),
    );
    let mut short_word: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"ab".as_ptr()),
        (0..).take_while(|&i| *(c"ab".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_short_word = std::mem::DropGuard::new(&raw mut short_word, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut assigned_short: Vec<libc::c_char> = vec![0];
    let _dtor_assigned_short = std::mem::DropGuard::new(&raw mut assigned_short, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    {
        (assigned_short) = (std::mem::replace(&mut short_word, vec![0]));
        (&raw mut (assigned_short)).bind_lvalue()
    };
    print_moved_from_0(
        c"assign short".as_ptr(),
        LvalueRef::bind(&short_word),
        LvalueRef::bind(&assigned_short),
    );
    {
        (word).splice((word).len().saturating_sub(1)..(word).len(), {
            let mut v = ::std::slice::from_raw_parts((c"again".as_ptr()), (5_usize)).to_vec();
            v.push(0);
            v
        });
        (&raw mut (word)).bind_lvalue()
    };
    libc::printf(
        c"reuse: %zu %s\n".as_ptr() as *const libc::c_char,
        ((word).len() - 1),
        ((word).as_ptr()),
    );
    object!(local, (Vec<libc::c_char>), |local| return_local_1(local,));
    object!(parameter, (Vec<libc::c_char>), |parameter| {
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_0 = std::slice::from_raw_parts(
                    (c"returned parameter".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"returned parameter".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            return_parameter_2(parameter, ParameterObject::bind(&mut __tmp_0))
        })
    });
    libc::printf(
        c"returns: %s %s\n".as_ptr() as *const libc::c_char,
        ((local).as_ptr()),
        ((parameter).as_ptr()),
    );
    let mut source: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"returned reference".as_ptr()),
        (0..)
            .take_while(|&i| *(c"returned reference".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_source = std::mem::DropGuard::new(&raw mut source, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    object!(reference, (Vec<libc::c_char>), |reference| {
        return_reference_3(reference, LvalueRef::bind(&mut source))
    });
    print_moved_from_0(
        c"return reference".as_ptr(),
        LvalueRef::bind(&source),
        LvalueRef::bind(&reference),
    );
    {
        (source).splice((source).len().saturating_sub(1)..(source).len(), {
            let mut v =
                ::std::slice::from_raw_parts((c"rvalue reference".as_ptr()), (16_usize)).to_vec();
            v.push(0);
            v
        });
        (&raw mut (source)).bind_lvalue()
    };
    object!(rvalue_reference, (Vec<libc::c_char>), |rvalue_reference| {
        return_rvalue_reference_4(rvalue_reference, RvalueRef::bind(&mut source))
    });
    print_moved_from_0(
        c"return rvalue reference".as_ptr(),
        LvalueRef::bind(&source),
        LvalueRef::bind(&rvalue_reference),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

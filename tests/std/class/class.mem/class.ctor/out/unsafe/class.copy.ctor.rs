extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(FnPtrArg, MoveCtorUnsafe, CppFromUnsafe, Default)]
#[cpp_from(i32, new, value)]
pub struct p11_defaulted_move_constructor_is_trivial_MoveOnly {
    pub value: i32,
}
impl p11_defaulted_move_constructor_is_trivial_MoveOnly {
    pub unsafe fn new(&mut self, mut value: i32) {
        (self as *mut Self)
            .write(p11_defaulted_move_constructor_is_trivial_MoveOnly { value: value });
    }
    pub unsafe fn move_from(
        &mut self,
        _a0: *mut p11_defaulted_move_constructor_is_trivial_MoveOnly,
    ) {
        (self as *mut Self).write(p11_defaulted_move_constructor_is_trivial_MoveOnly {
            value: (*_a0).value,
        });
    }
}
pub unsafe fn pass_0(
    mut object: p11_defaulted_move_constructor_is_trivial_MoveOnly,
) -> p11_defaulted_move_constructor_is_trivial_MoveOnly {
    return {
        let mut __v =
            ::std::mem::MaybeUninit::<p11_defaulted_move_constructor_is_trivial_MoveOnly>::uninit();
        p11_defaulted_move_constructor_is_trivial_MoveOnly::move_from(&mut *__v.as_mut_ptr(), {
            &mut object
        });
        __v.assume_init()
    };
}
pub unsafe fn test_1() {
    let mut result: p11_defaulted_move_constructor_is_trivial_MoveOnly = (unsafe {
        pass_0({
            let mut __v = ::std::mem::MaybeUninit::<
                p11_defaulted_move_constructor_is_trivial_MoveOnly,
            >::uninit();
            p11_defaulted_move_constructor_is_trivial_MoveOnly::new(&mut *__v.as_mut_ptr(), { 7 });
            __v.assume_init()
        })
    });
    assert!(((result.value) == (7)));
}
pub unsafe fn read_by_value_2(mut it: UnsafeRandomAccessIterator<i32>) -> i32 {
    return (*it.iter_deref());
}
pub unsafe fn test_3() {
    let mut source: Vec<i32> = Vec::from([1, 2, 3]);
    let mut moved: Vec<i32> = source.clone();
    assert!(((moved.len()) == (3_usize)));
    assert!(((source.len()) == (3_usize)));
    let mut values: Vec<i32> = Vec::from([7, 8]);
    let mut it: UnsafeRandomAccessIterator<i32> = values.begin();
    assert!(((unsafe { read_by_value_2(it.clone(),) }) == (7)));
    assert!(((*it.iter_deref()) == (7)));
    let mut moved_it: UnsafeRandomAccessIterator<i32> = it.clone();
    assert!(((*moved_it.iter_deref()) == (7)));
    assert!(((*it.iter_deref()) == (7)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_1() });
    (unsafe { test_3() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

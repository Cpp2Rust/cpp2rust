#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let N: i32 = 10000;
    let sentinel: i32 = ((N) / (2));
    let mut m: Map<i32, (i32, i32)> = Map::new();
    let _dtor_m = std::mem::DropGuard::new(&raw mut m, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    (*(((m).subscript(&(sentinel), || 0_i32).bind_lvalue()).as_ptr() as *mut i32)) = sentinel;
    object!(it, (BidirectionalIterator<(i32, i32)>), |it| (it)
        .write((m).find(&(sentinel))));
    let mut p: *mut i32 =
        (&mut (*(((&raw const (*(Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()
            as *const (i32, i32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut i32)) as *mut i32);
    assert!(
        (((*(((&raw const (*(Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()
            as *const (i32, i32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut i32))
            == (sentinel))
            && (!(c"iterator does not have correct value before insert".as_ptr()).is_null()))
    );
    assert!(
        (((*p) == (sentinel))
            && (!(c"pointer does not have correct value before insert".as_ptr()).is_null()))
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (sentinel)) {
            'for_body: {
                (*(((m).subscript(&(i), || 0_i32).bind_lvalue()).as_ptr() as *mut i32)) = i;
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = ((sentinel) + (1));
        'loop_: while ((i) <= (N)) {
            'for_body: {
                (*(((m).subscript(&(i), || 0_i32).bind_lvalue()).as_ptr() as *mut i32)) = i;
            }
            i.prefix_inc();
        }
    }
    assert!(
        (((*(((&raw const (*(Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()
            as *const (i32, i32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut i32))
            != (0))
            && (!(c"in refcount, iterator points to index 0 instead of sentinel".as_ptr())
                .is_null()))
    );
    assert!(
        (((*(((&raw const (*(Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()
            as *const (i32, i32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut i32))
            == (sentinel))
            && (!(c"iterator does not have correct value after insert".as_ptr()).is_null()))
    );
    assert!(
        (((*p) == (sentinel))
            && (!(c"pointer does not have correct value after insert".as_ptr()).is_null()))
    );
    (*(((&raw const (*(Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()
        as *const (i32, i32)))
        .1)
        .bind_lvalue_const())
    .as_ptr() as *mut i32)) = 57005;
    assert!(
        ((*(((m).subscript(&(sentinel), || 0_i32).bind_lvalue()).as_ptr() as *mut i32)) == (57005))
    );
    assert!(((*p) == (57005)));
    assert!((((m).len()) == ((((N) + (1)) as u32) as usize)));
    let mut prev: i32 = -1_i32;
    {
        object!(__begin1, (BidirectionalIterator<(i32, i32)>), |__begin1| {
            (__begin1).write((m).begin())
        });
        object!(__end1, (BidirectionalIterator<(i32, i32)>), |__end1| {
            (__end1).write((m).end())
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let pair: *mut (i32, i32) =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut (i32, i32)));
            assert!(
                ((*(((&raw const (*(pair as *const (i32, i32))).0).bind_lvalue_const()).as_ptr()
                    as *const i32))
                    > (prev))
            );
            prev = (*(((&raw const (*(pair as *const (i32, i32))).0).bind_lvalue_const()).as_ptr()
                as *const i32));
        }
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

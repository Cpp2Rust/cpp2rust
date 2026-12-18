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
    object!(m, (Map<i32, (i32, i32)>), |m| (m).write(Map::new()));
    (*(m).subscript(&(sentinel), || 0_i32)) = sentinel;
    object!(it, (BidirectionalIterator<(i32, i32)>), |it| (it)
        .write((m).find(&(sentinel))));
    let mut p: *mut i32 = {
        temporary!(__tmp_0: *mut (i32, i32) = ZeroInitialization::zero_init());
        (&mut (*(*temporary!(
            __tmp_0,
            (&raw mut __tmp_0)
                .write(Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr())
        )))
        .1 as *mut i32)
    };
    {
        temporary!(__tmp_1: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            ((((*(*temporary!(
                __tmp_1,
                (&raw mut __tmp_1)
                    .write(Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr())
            )))
            .1) == (sentinel))
                && (!(c"iterator does not have correct value before insert".as_ptr()).is_null()))
        )
    };
    assert!(
        (((*p) == (sentinel))
            && (!(c"pointer does not have correct value before insert".as_ptr()).is_null()))
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (sentinel)) {
            'for_body: {
                (*(m).subscript(&(i), || 0_i32)) = i;
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = ((sentinel) + (1));
        'loop_: while ((i) <= (N)) {
            'for_body: {
                (*(m).subscript(&(i), || 0_i32)) = i;
            }
            i.prefix_inc();
        }
    }
    {
        temporary!(__tmp_2: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            ((((*(*temporary!(
                __tmp_2,
                (&raw mut __tmp_2)
                    .write(Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr())
            )))
            .1) != (0))
                && (!(c"in refcount, iterator points to index 0 instead of sentinel".as_ptr())
                    .is_null()))
        )
    };
    {
        temporary!(__tmp_3: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            ((((*(*temporary!(
                __tmp_3,
                (&raw mut __tmp_3)
                    .write(Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr())
            )))
            .1) == (sentinel))
                && (!(c"iterator does not have correct value after insert".as_ptr()).is_null()))
        )
    };
    assert!(
        (((*p) == (sentinel))
            && (!(c"pointer does not have correct value after insert".as_ptr()).is_null()))
    );
    {
        temporary!(__tmp_4: *mut (i32, i32) = ZeroInitialization::zero_init());
        (*(*temporary!(
            __tmp_4,
            (&raw mut __tmp_4)
                .write(Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr())
        )))
        .1 = 57005
    };
    assert!(((*(m).subscript(&(sentinel), || 0_i32)) == (57005)));
    assert!(((*p) == (57005)));
    {
        temporary!(__tmp_5: usize = ZeroInitialization::zero_init());
        assert!(
            ((*temporary!(__tmp_5, (&raw mut __tmp_5).write((m).len())))
                == ((((N) + (1)) as u32) as usize))
        )
    };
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
                &mut (*Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr());
            assert!((((*pair).0) > (prev)));
            prev = (*pair).0;
        }
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

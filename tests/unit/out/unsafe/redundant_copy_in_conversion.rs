#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn sink_0(mut it: BidirectionalIterator<(i32, i32)>) -> i32 {
    object!(cit, BidirectionalIterator<(i32, i32)>, |cit| {
        CopyConstructible::copy_constructor((cit), (&mut it).bind_lvalue_const())
    });
    return if {
        let mut __tmp_0: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init();
        Cpp17EqualityComparable::is_equal(
            (&mut cit).bind_lvalue_const(),
            ({
                CopyConstructible::copy_constructor(
                    (&raw mut __tmp_0),
                    (&mut it).bind_lvalue_const(),
                );
                &mut __tmp_0
            })
            .bind_lvalue_const(),
        )
    } {
        (*Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()).1
    } else {
        0
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut m: Map<i32, (i32, i32)> = Map::new();
    {
        let mut __tmp_1: i32;
        (*m.subscript_move(
            {
                __tmp_1 = 0;
                &mut __tmp_1
            },
            || 0_i32,
        )) = 1
    };
    let mut end: BidirectionalIterator<(i32, i32)> = m.end();
    let mut it0: BidirectionalIterator<(i32, i32)> = {
        let mut __tmp_2: i32;
        m.find(
            &(*{
                __tmp_2 = 0;
                &mut __tmp_2
            }),
        )
    };
    object!(const_it, BidirectionalIterator<(i32, i32)>, |const_it| {
        CopyConstructible::copy_constructor((const_it), (&mut it0).bind_lvalue_const())
    });
    let mut r: i32 = if {
        let mut __tmp_3: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init();
        Cpp17EqualityComparable::is_equal(
            (&mut const_it).bind_lvalue_const(),
            ({
                CopyConstructible::copy_constructor(
                    (&raw mut __tmp_3),
                    (&mut end).bind_lvalue_const(),
                );
                &mut __tmp_3
            })
            .bind_lvalue_const(),
        )
    } {
        0
    } else {
        1
    };
    r += sink_0({
        let mut __v: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init();
        CopyConstructible::copy_constructor((&raw mut __v), (&mut it0).bind_lvalue_const());
        __v
    });
    r += if Cpp17EqualityComparable::is_equal(
        (&mut end).bind_lvalue_const(),
        (&mut end).bind_lvalue_const(),
    ) {
        0
    } else {
        1
    };
    assert!(((r) == (2)));
    object!(values, CxxVector<u32>, |values| {
        let mut __tmp_5: [u32; 3];
        let mut __tmp_4: CxxInitializerList<u32>;
        Constructor::constructor(
            (values),
            (({
                __tmp_4 = CxxInitializerList::new(
                    ({
                        __tmp_5 = [7_u32, 8_u32, 9_u32];
                        &mut __tmp_5
                    } as *const u32),
                    3,
                );
                &mut __tmp_4
            })
            .bind_parameter_object(),),
        )
    });
    object!(middle, RandomAccessIterator<u32>, |middle| {
        let mut __tmp_6: RandomAccessIterator<u32>;
        Addition::addition(
            (middle),
            ({
                __tmp_6 = CxxVector::begin((&mut values).bind_lvalue());
                &mut __tmp_6
            })
            .bind_lvalue_const(),
            (&1_isize).bind_lvalue_const(),
        )
    });
    object!(const_middle, RandomAccessIterator<u32>, |const_middle| {
        CopyConstructible::copy_constructor((const_middle), (&mut middle).bind_lvalue_const())
    });
    assert!(
        ((*Indirection::indirection((&mut const_middle).bind_lvalue_const()).as_ptr()) == (8_u32))
    );
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut const_middle).bind_lvalue_const(),
        (&mut middle).bind_lvalue_const()
    ));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

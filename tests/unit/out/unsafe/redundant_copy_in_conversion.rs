#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn sink_0(it: ParameterObject<BidirectionalIterator<(i32, i32)>>) -> i32 {
    let it = (it.as_ptr() as *mut BidirectionalIterator<(i32, i32)>);
    object!(cit, BidirectionalIterator<(i32, i32)>, |cit| {
        CopyConstructible::copy_constructor((cit), (it).bind_lvalue_const())
    });
    return if Cpp17EqualityComparable::is_equal(
        (&mut cit).bind_lvalue_const(),
        (temporary!(BidirectionalIterator<(i32, i32)>, |__this| {
            CopyConstructible::copy_constructor((__this), (it).bind_lvalue_const())
        }))
        .bind_lvalue_const(),
    ) {
        (*Indirection::indirection((it).bind_lvalue_const()).as_ptr()).1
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
        (*{
            __tmp_1 = 0;
            &raw mut (*m.subscript_move(&mut __tmp_1, || 0_i32))
        }) = 1
    };
    object!(end, BidirectionalIterator<(i32, i32)>, |end| (end)
        .write(m.end()));
    object!(it0, BidirectionalIterator<(i32, i32)>, |it0| (it0)
        .write(m.find(&0)));
    object!(const_it, BidirectionalIterator<(i32, i32)>, |const_it| {
        CopyConstructible::copy_constructor((const_it), (&mut it0).bind_lvalue_const())
    });
    let mut r: i32 = if Cpp17EqualityComparable::is_equal(
        (&mut const_it).bind_lvalue_const(),
        (temporary!(BidirectionalIterator<(i32, i32)>, |__this| {
            CopyConstructible::copy_constructor((__this), (&mut end).bind_lvalue_const())
        }))
        .bind_lvalue_const(),
    ) {
        0
    } else {
        1
    };
    r += ({
        let mut _it: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init();
        CopyConstructible::copy_constructor((&raw mut _it), (&mut it0).bind_lvalue_const());
        sink_0(ParameterObject::bind(&mut _it))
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
        let mut __tmp_3: CxxInitializerList<u32>;
        Constructor::constructor(
            (values),
            (({
                __tmp_3 = CxxInitializerList::new([7_u32, 8_u32, 9_u32]);
                &mut __tmp_3
            })
            .bind_parameter_object(),),
        )
    });
    object!(middle, RandomAccessIterator<u32>, |middle| {
        let mut __tmp_4: RandomAccessIterator<u32> = ZeroInitialization::zero_init();
        Addition::addition(
            (middle),
            ({
                (&raw mut __tmp_4).write(CxxVector::begin((&mut values).bind_lvalue()));
                &mut __tmp_4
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

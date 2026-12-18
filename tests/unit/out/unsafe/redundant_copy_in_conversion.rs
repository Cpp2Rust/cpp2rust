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
    object!(cit, (BidirectionalIterator<(i32, i32)>), |cit| {
        CopyConstructible::copy_constructor((cit), (it).bind_lvalue_const())
    });
    return {
        temporary!(__tmp_1: *mut (i32, i32) = ZeroInitialization::zero_init());
        if {
            temporary!(__tmp_0: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
            Cpp17EqualityComparable::is_equal(
                (&mut cit).bind_lvalue_const(),
                (temporary!(
                    __tmp_0,
                    CopyConstructible::copy_constructor(
                        (&raw mut __tmp_0),
                        (it).bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const(),
            )
        } {
            (*(*temporary!(
                __tmp_1,
                (&raw mut __tmp_1)
                    .write(Indirection::indirection((it).bind_lvalue_const()).as_ptr())
            )))
            .1
        } else {
            0
        }
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(m, (Map<i32, (i32, i32)>), |m| (m).write(Map::new()));
    (*(m).subscript_move((&mut (0)), || 0_i32)) = 1;
    object!(end, (BidirectionalIterator<(i32, i32)>), |end| (end)
        .write((m).end()));
    object!(it0, (BidirectionalIterator<(i32, i32)>), |it0| (it0)
        .write((m).find(&(0))));
    object!(const_it, (BidirectionalIterator<(i32, i32)>), |const_it| {
        CopyConstructible::copy_constructor((const_it), (&mut it0).bind_lvalue_const())
    });
    let mut r: i32 = if {
        temporary!(__tmp_2: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal(
            (&mut const_it).bind_lvalue_const(),
            (temporary!(
                __tmp_2,
                CopyConstructible::copy_constructor(
                    (&raw mut __tmp_2),
                    (&mut end).bind_lvalue_const()
                )
            ))
            .bind_lvalue_const(),
        )
    } {
        0
    } else {
        1
    };
    {
        temporary!(__tmp_3: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        r += ({
            temporary!(
                __tmp_3,
                CopyConstructible::copy_constructor(
                    (&raw mut __tmp_3),
                    (&mut it0).bind_lvalue_const()
                )
            );
            sink_0(ParameterObject::bind(&mut __tmp_3))
        })
    };
    r += if Cpp17EqualityComparable::is_equal(
        (&mut end).bind_lvalue_const(),
        (&mut end).bind_lvalue_const(),
    ) {
        0
    } else {
        1
    };
    assert!(((r) == (2)));
    object!(values, (CxxVector<u32>), |values| Constructor::constructor(
        (values),
        (
            (&mut (CxxInitializerList::new((&mut ([7_u32, 8_u32, 9_u32,]) as *const u32), 3)))
                .bind_parameter_object(),
        )
    ));
    object!(middle, (RandomAccessIterator<u32>), |middle| {
        temporary!(__tmp_4: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
        Addition::addition(
            (middle),
            (temporary!(
                __tmp_4,
                (&raw mut __tmp_4).write(CxxVector::begin((&mut values).bind_lvalue()))
            ))
            .bind_lvalue_const(),
            (&(1_isize)).bind_lvalue_const(),
        )
    });
    object!(const_middle, (RandomAccessIterator<u32>), |const_middle| {
        CopyConstructible::copy_constructor((const_middle), (&mut middle).bind_lvalue_const())
    });
    assert!(
        ((*Indirection::indirection((&mut const_middle).bind_lvalue_const()).as_ptr()) == (8_u32))
    );
    {
        temporary!(__tmp_5: bool = ZeroInitialization::zero_init());
        assert!(
            (*temporary!(
                __tmp_5,
                (&raw mut __tmp_5).write(Cpp17EqualityComparable::is_equal(
                    (&mut const_middle).bind_lvalue_const(),
                    (&mut middle).bind_lvalue_const()
                ))
            ))
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

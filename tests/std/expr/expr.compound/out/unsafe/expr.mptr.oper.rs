#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p3_arrow_star_HasTwoInts {
    pub first: i32,
    pub second: i32,
}
pub unsafe fn test_0() {
    let mut pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p3_arrow_star_HasTwoInts,
        second
    ) as isize);
    let mut obj: p3_arrow_star_HasTwoInts = p3_arrow_star_HasTwoInts {
        first: 3,
        second: 4,
    };
    let mut p: *mut p3_arrow_star_HasTwoInts = (&mut obj as *mut p3_arrow_star_HasTwoInts);
    assert!(((*(p).wrapping_byte_offset((pm).offset()).cast::<i32>()) == (4)));
    (*(p).wrapping_byte_offset((pm).offset()).cast::<i32>()) = 5;
    assert!(((obj.second) == (5)));
    assert!(((obj.first) == (3)));
    assert!(
        ((&mut (*(p).wrapping_byte_offset((pm).offset()).cast::<i32>()) as *mut i32)
            == (&mut (*(&mut (*p) as *mut p3_arrow_star_HasTwoInts)
                .wrapping_byte_offset((pm).offset())
                .cast::<i32>()) as *mut i32))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_object_expression_sequenced_first_HasValue {
    pub value: i32,
}
pub static mut sequence_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut sequence_1))
        });
        __static
    }
});
pub static mut object_stamp_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(
                &mut *&raw mut object_stamp_2,
            ))
        });
        __static
    }
});
pub static mut member_stamp_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(
                &mut *&raw mut member_stamp_3,
            ))
        });
        __static
    }
});
pub static mut object_4: std::cell::LazyCell<p4_object_expression_sequenced_first_HasValue> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: p4_object_expression_sequenced_first_HasValue =
                p4_object_expression_sequenced_first_HasValue { value: 7 };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut object_4))
            });
            __static
        }
    });
pub unsafe fn select_object_5() -> *mut p4_object_expression_sequenced_first_HasValue {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut object_stamp_2)) =
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut sequence_1)).prefix_inc());
    return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut object_4));
}
pub unsafe fn select_member_6() -> DataMemberPointer {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut member_stamp_3)) =
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut sequence_1)).prefix_inc());
    return DataMemberPointer::from_offset(::std::mem::offset_of!(
        p4_object_expression_sequenced_first_HasValue,
        value
    ) as isize);
}
pub unsafe fn test_7() {
    assert!(
        ((*(select_object_5())
            .wrapping_byte_offset((select_member_6()).offset())
            .cast::<i32>())
            == (7))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut object_stamp_2)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut member_stamp_3)) == (2)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p6_data_member_of_lvalue_is_lvalue_HasTwoInts {
    pub first: i32,
    pub second: i32,
}
pub unsafe fn test_8() {
    let mut pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p6_data_member_of_lvalue_is_lvalue_HasTwoInts,
        second
    ) as isize);
    let mut obj: p6_data_member_of_lvalue_is_lvalue_HasTwoInts =
        p6_data_member_of_lvalue_is_lvalue_HasTwoInts {
            first: 3,
            second: 4,
        };
    assert!(
        ((&mut (*(&mut obj as *mut p6_data_member_of_lvalue_is_lvalue_HasTwoInts)
            .wrapping_byte_offset((pm).offset())
            .cast::<i32>()) as *mut i32)
            == (&mut obj.second as *mut i32))
    );
    let ref_: *mut i32 = &mut (*(&mut obj as *mut p6_data_member_of_lvalue_is_lvalue_HasTwoInts)
        .wrapping_byte_offset((pm).offset())
        .cast::<i32>());
    (*ref_) = 5;
    assert!(((obj.second) == (5)));
    assert!(((obj.first) == (3)));
}
pub static mut copyCount_9: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_9))
        });
        __static
    }
});
pub static mut moveCount_10: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut moveCount_10))
        });
        __static
    }
});
#[repr(C)]
#[derive(
    TypeTraits,
    CppRecord,
    TriviallyDefaultConstructible,
    Destructible,
    TriviallyDestructible,
    Constructors,
)]
#[constructor(constructor_2, LvalueRef<Const<p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves >>)]
#[constructor(constructor_3, RvalueRef<p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves >)]
pub struct p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves {}
impl p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_9)).prefix_inc();
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moveCount_10)).prefix_inc();
    }
}
#[repr(C)]
#[derive(
    TypeTraits,
    CppRecord,
    TriviallyDefaultConstructible,
    Destructible,
    TriviallyDestructible,
    Memberwise,
)]
#[memberwise(copy_constructor, move_constructor)]
pub struct p6_data_member_of_rvalue_is_xvalue_HoldsCounted {
    pub member: p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves,
}
impl p6_data_member_of_rvalue_is_xvalue_HoldsCounted {}
pub unsafe fn test_11() {
    let mut pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p6_data_member_of_rvalue_is_xvalue_HoldsCounted,
        member
    ) as isize);
    let mut holder: p6_data_member_of_rvalue_is_xvalue_HoldsCounted =
        <p6_data_member_of_rvalue_is_xvalue_HoldsCounted>::default();
    object!(
        from_lvalue,
        p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves::constructor_2(LvalueRef::bind(
            &(*(&mut holder as *mut p6_data_member_of_rvalue_is_xvalue_HoldsCounted)
                .wrapping_byte_offset((pm).offset())
                .cast::<p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves>())
        ))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_9)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut moveCount_10)) == (0)));
    object!(
        from_xvalue,
        p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves::constructor_3(RvalueRef::bind(
            &mut (*(&mut holder as *mut p6_data_member_of_rvalue_is_xvalue_HoldsCounted)
                .wrapping_byte_offset((pm).offset())
                .cast::<p6_data_member_of_rvalue_is_xvalue_CountsCopiesAndMoves>())
        ))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_9)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut moveCount_10)) == (1)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_7();
    test_8();
    test_11();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const sequence_1);
    std::cell::LazyCell::force(&*&raw const object_stamp_2);
    std::cell::LazyCell::force(&*&raw const member_stamp_3);
    std::cell::LazyCell::force(&*&raw const object_4);
    std::cell::LazyCell::force(&*&raw const copyCount_9);
    std::cell::LazyCell::force(&*&raw const moveCount_10);
}

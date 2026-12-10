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
#[derive(CppRecord, DefaultInitializable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<p2_push_back_nothrow_move_Element >>)]
#[constructor(constructor_3, RvalueRef<p2_push_back_nothrow_move_Element >)]
pub struct p2_push_back_nothrow_move_Element {
    pub value: i32,
    pub moves: i32,
    pub copies: i32,
}
impl p2_push_back_nothrow_move_Element {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
        (&raw mut (*this).moves).write(0);
        (&raw mut (*this).copies).write(0);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<p2_push_back_nothrow_move_Element>>,
    ) {
        let other = (other.as_ptr() as *const p2_push_back_nothrow_move_Element);
        (&raw mut (*this).value).write((*other).value);
        (&raw mut (*this).moves).write((*other).moves);
        (&raw mut (*this).copies).write((((*other).copies) + (1)));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<p2_push_back_nothrow_move_Element>,
    ) {
        let other = (other.as_ptr() as *mut p2_push_back_nothrow_move_Element);
        (&raw mut (*this).value).write((*other).value);
        (&raw mut (*this).moves).write((((*other).moves) + (1)));
        (&raw mut (*this).copies).write((*other).copies);
    }
}
pub unsafe fn test_0() {
    object!(v, CxxVector<p2_push_back_nothrow_move_Element>, |v| {
        DefaultConstructible::default_constructor((v))
    });
    {
        temporary!(__tmp_0: p2_push_back_nothrow_move_Element  = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                temporary!(
                    __tmp_0,
                    p2_push_back_nothrow_move_Element::constructor_1(&raw mut __tmp_0, 1)
                );
                &mut __tmp_0
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_1: p2_push_back_nothrow_move_Element  = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                temporary!(
                    __tmp_1,
                    p2_push_back_nothrow_move_Element::constructor_1(&raw mut __tmp_1, 2)
                );
                &mut __tmp_1
            })
            .bind_rvalue(),
        )
    };
    assert!(
        ((((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)).value) == (1))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)).moves) == (2)))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)).copies) == (0))
    );
    assert!(
        ((((*CxxVector::element((&mut v).bind_lvalue(), 1_usize)).value) == (2))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 1_usize)).moves) == (1)))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 1_usize)).copies) == (0))
    );
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, DefaultInitializable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<p2_push_back_throwing_move_copyable_Element >>)]
#[constructor(constructor_3, RvalueRef<p2_push_back_throwing_move_copyable_Element >)]
pub struct p2_push_back_throwing_move_copyable_Element {
    pub value: i32,
    pub moves: i32,
    pub copies: i32,
}
impl p2_push_back_throwing_move_copyable_Element {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
        (&raw mut (*this).moves).write(0);
        (&raw mut (*this).copies).write(0);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<p2_push_back_throwing_move_copyable_Element>>,
    ) {
        let other = (other.as_ptr() as *const p2_push_back_throwing_move_copyable_Element);
        (&raw mut (*this).value).write((*other).value);
        (&raw mut (*this).moves).write((*other).moves);
        (&raw mut (*this).copies).write((((*other).copies) + (1)));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<p2_push_back_throwing_move_copyable_Element>,
    ) {
        let other = (other.as_ptr() as *mut p2_push_back_throwing_move_copyable_Element);
        (&raw mut (*this).value).write((*other).value);
        (&raw mut (*this).moves).write((((*other).moves) + (1)));
        (&raw mut (*this).copies).write((*other).copies);
    }
}
pub unsafe fn test_1() {
    object!(
        v,
        CxxVector<p2_push_back_throwing_move_copyable_Element>,
        |v| DefaultConstructible::default_constructor((v))
    );
    {
        temporary!(__tmp_2: p2_push_back_throwing_move_copyable_Element  = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                temporary!(
                    __tmp_2,
                    p2_push_back_throwing_move_copyable_Element::constructor_1(&raw mut __tmp_2, 1)
                );
                &mut __tmp_2
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_3: p2_push_back_throwing_move_copyable_Element  = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                temporary!(
                    __tmp_3,
                    p2_push_back_throwing_move_copyable_Element::constructor_1(&raw mut __tmp_3, 2)
                );
                &mut __tmp_3
            })
            .bind_rvalue(),
        )
    };
    assert!(
        ((((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)).value) == (1))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)).moves) == (1)))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)).copies) == (1))
    );
    assert!(
        ((((*CxxVector::element((&mut v).bind_lvalue(), 1_usize)).value) == (2))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 1_usize)).moves) == (1)))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 1_usize)).copies) == (0))
    );
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, DefaultInitializable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_3, RvalueRef<p2_push_back_throwing_move_not_copyable_Element >)]
pub struct p2_push_back_throwing_move_not_copyable_Element {
    pub value: i32,
    pub moves: i32,
}
impl p2_push_back_throwing_move_not_copyable_Element {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
        (&raw mut (*this).moves).write(0);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<p2_push_back_throwing_move_not_copyable_Element>,
    ) {
        let other = (other.as_ptr() as *mut p2_push_back_throwing_move_not_copyable_Element);
        (&raw mut (*this).value).write((*other).value);
        (&raw mut (*this).moves).write((((*other).moves) + (1)));
    }
}
pub unsafe fn test_2() {
    object!(
        v,
        CxxVector<p2_push_back_throwing_move_not_copyable_Element>,
        |v| DefaultConstructible::default_constructor((v))
    );
    {
        temporary!(__tmp_4: p2_push_back_throwing_move_not_copyable_Element  = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                temporary!(
                    __tmp_4,
                    p2_push_back_throwing_move_not_copyable_Element::constructor_1(
                        &raw mut __tmp_4,
                        1
                    )
                );
                &mut __tmp_4
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_5: p2_push_back_throwing_move_not_copyable_Element  = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                temporary!(
                    __tmp_5,
                    p2_push_back_throwing_move_not_copyable_Element::constructor_1(
                        &raw mut __tmp_5,
                        2
                    )
                );
                &mut __tmp_5
            })
            .bind_rvalue(),
        )
    };
    assert!(
        (((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)).value) == (1))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)).moves) == (2))
    );
    assert!(
        (((*CxxVector::element((&mut v).bind_lvalue(), 1_usize)).value) == (2))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 1_usize)).moves) == (1))
    );
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<Const<p2_push_back_vector_of_vectors_Element >>)]
#[constructor(constructor_3, RvalueRef<p2_push_back_vector_of_vectors_Element >)]
pub struct p2_push_back_vector_of_vectors_Element {
    pub copies: i32,
}
impl p2_push_back_vector_of_vectors_Element {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<p2_push_back_vector_of_vectors_Element>>,
    ) {
        let other = (other.as_ptr() as *const p2_push_back_vector_of_vectors_Element);
        (&raw mut (*this).copies).write((((*other).copies) + (1)));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<p2_push_back_vector_of_vectors_Element>,
    ) {
        let other = (other.as_ptr() as *mut p2_push_back_vector_of_vectors_Element);
        (&raw mut (*this).copies).write((*other).copies);
    }
}
impl Default for p2_push_back_vector_of_vectors_Element {
    fn default() -> Self {
        unsafe { p2_push_back_vector_of_vectors_Element { copies: 0 } }
    }
}
pub unsafe fn test_3() {
    object!(
        inner,
        CxxVector<p2_push_back_vector_of_vectors_Element>,
        |inner| Constructor::constructor((inner), (1_usize,))
    );
    object!(
        v,
        CxxVector<CxxVector<p2_push_back_vector_of_vectors_Element>>,
        |v| DefaultConstructible::default_constructor((v))
    );
    CxxVector::push_back((&mut v).bind_lvalue(), (&mut inner).bind_lvalue_const());
    CxxVector::push_back((&mut v).bind_lvalue(), (&mut inner).bind_lvalue_const());
    assert!(
        (((*CxxVector::element(
            (&mut *CxxVector::element((&mut v).bind_lvalue(), 0_usize)).bind_lvalue(),
            0_usize
        ))
        .copies)
            == (1))
    );
    assert!(
        (((*CxxVector::element(
            (&mut *CxxVector::element((&mut v).bind_lvalue(), 1_usize)).bind_lvalue(),
            0_usize
        ))
        .copies)
            == (1))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_1();
    test_2();
    test_3();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

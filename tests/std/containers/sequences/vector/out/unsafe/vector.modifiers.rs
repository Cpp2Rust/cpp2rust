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
    object!(v, (CxxVector<p2_push_back_nothrow_move_Element>), |v| {
        DefaultConstructible::default_constructor((v))
    });
    CxxVector::push_back_rvalue(
        (&mut v).bind_lvalue(),
        (temporary!(p2_push_back_nothrow_move_Element::constructor_1(1))).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (&mut v).bind_lvalue(),
        (temporary!(p2_push_back_nothrow_move_Element::constructor_1(2))).bind_rvalue(),
    );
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
        (CxxVector<p2_push_back_throwing_move_copyable_Element>),
        |v| DefaultConstructible::default_constructor((v))
    );
    CxxVector::push_back_rvalue(
        (&mut v).bind_lvalue(),
        (temporary!(p2_push_back_throwing_move_copyable_Element::constructor_1(
            1
        )))
        .bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (&mut v).bind_lvalue(),
        (temporary!(p2_push_back_throwing_move_copyable_Element::constructor_1(
            2
        )))
        .bind_rvalue(),
    );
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
        (CxxVector<p2_push_back_throwing_move_not_copyable_Element>),
        |v| DefaultConstructible::default_constructor((v))
    );
    CxxVector::push_back_rvalue(
        (&mut v).bind_lvalue(),
        (temporary!(p2_push_back_throwing_move_not_copyable_Element::constructor_1(1)))
            .bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (&mut v).bind_lvalue(),
        (temporary!(p2_push_back_throwing_move_not_copyable_Element::constructor_1(2)))
            .bind_rvalue(),
    );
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
        (CxxVector<p2_push_back_vector_of_vectors_Element>),
        |inner| Constructor::constructor((inner), (1_usize,))
    );
    object!(
        v,
        (CxxVector<CxxVector<p2_push_back_vector_of_vectors_Element>>),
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
pub static mut destructions_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut assignments_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    TypeTraits,
    CppRecord,
    DefaultConstructible,
    MoveConstructible,
    MoveAssignable,
    Swappable,
    Constructors,
)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<p5_erase_range_counts_Element >>)]
pub struct p5_erase_range_counts_Element {
    pub value: i32,
}
impl p5_erase_range_counts_Element {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<p5_erase_range_counts_Element>>,
    ) {
        let other = (other.as_ptr() as *const p5_erase_range_counts_Element);
        (&raw mut (*this).value).write((*other).value);
    }
}
impl CopyAssignable for p5_erase_range_counts_Element {
    unsafe fn copy_assign(
        this: *mut Self,
        other: LvalueRef<Const<p5_erase_range_counts_Element>>,
    ) -> *mut p5_erase_range_counts_Element {
        let other = (other.as_ptr() as *const p5_erase_range_counts_Element);
        (*this).value = (*other).value;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut assignments_5)).prefix_inc();
        return &mut (*this);
    }
}
impl Destructible for p5_erase_range_counts_Element {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destructions_4)).prefix_inc();
    }
}
pub unsafe fn test_6() {
    object!(v, (CxxVector<p5_erase_range_counts_Element>), |v| {
        DefaultConstructible::default_constructor((v))
    });
    CxxVector::reserve((&mut v).bind_lvalue(), 5_usize);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (5)) {
            'for_body: {
                CxxVector::push_back_rvalue(
                    (&mut v).bind_lvalue(),
                    (temporary!(p5_erase_range_counts_Element::constructor_1(i))).bind_rvalue(),
                );
            }
            i.prefix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destructions_4)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut assignments_5)) = 0;
    {
        let mut __tmp_7: RandomAccessIterator<p5_erase_range_counts_Element> =
            ZeroInitialization::zero_init();
        let mut __tmp_8: RandomAccessIterator<p5_erase_range_counts_Element> =
            ZeroInitialization::zero_init();
        CxxVector::erase_range(
            (&mut v).bind_lvalue(),
            {
                let mut __v: RandomAccessIterator<p5_erase_range_counts_Element> =
                    ZeroInitialization::zero_init();
                CopyConstructible::copy_constructor(
                    (&raw mut __v),
                    ({
                        Addition::addition(
                            (&raw mut __tmp_7),
                            (&mut { CxxVector::begin((&mut v).bind_lvalue()) }).bind_lvalue_const(),
                            (&1_isize).bind_lvalue_const(),
                        );
                        &mut __tmp_7
                    })
                    .bind_lvalue_const(),
                );
                __v
            },
            {
                let mut __v: RandomAccessIterator<p5_erase_range_counts_Element> =
                    ZeroInitialization::zero_init();
                CopyConstructible::copy_constructor(
                    (&raw mut __v),
                    ({
                        Addition::addition(
                            (&raw mut __tmp_8),
                            (&mut { CxxVector::begin((&mut v).bind_lvalue()) }).bind_lvalue_const(),
                            (&3_isize).bind_lvalue_const(),
                        );
                        &mut __tmp_8
                    })
                    .bind_lvalue_const(),
                );
                __v
            },
        )
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut destructions_4)) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assignments_5)) == (2)));
    assert!(
        ((((CxxVector::size((&mut v).bind_lvalue_const())) == (3_usize))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)).value) == (0)))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 1_usize)).value) == (3)))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 2_usize)).value) == (4))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_insert_input_iterators_linear_Input {
    pub p: *mut i32,
}
impl p1_insert_input_iterators_linear_Input {
    pub unsafe fn operator_deref(this: *const Self) -> *mut i32 {
        return &mut (*(*this).p);
    }
    pub unsafe fn operator_inc_2(this: *mut Self) -> *mut p1_insert_input_iterators_linear_Input {
        (*this).p.prefix_inc();
        return &mut (*this);
    }
    pub unsafe fn operator_post_inc_3(
        this: *mut Self,
        mut _a0: i32,
    ) -> p1_insert_input_iterators_linear_Input {
        let mut old: p1_insert_input_iterators_linear_Input = (*this);
        (*this).p.prefix_inc();
        return old;
    }
    pub unsafe fn operator_eq(
        this: *const Self,
        other: *const p1_insert_input_iterators_linear_Input,
    ) -> bool {
        return (((*this).p) == ((*other).p));
    }
    pub unsafe fn operator_ne(
        this: *const Self,
        other: *const p1_insert_input_iterators_linear_Input,
    ) -> bool {
        return (((*this).p) != ((*other).p));
    }
}
operators!(
    p1_insert_input_iterators_linear_Input,
    is_equal = |__lhs, __rhs| {
        p1_insert_input_iterators_linear_Input::operator_eq(&raw const (*__lhs), __rhs)
    },
    is_not_equal = |__lhs, __rhs| {
        p1_insert_input_iterators_linear_Input::operator_ne(&raw const (*__lhs), __rhs)
    },
    indirection = |__lhs| -> LvalueRef<i32> {
        (LvalueRef::bind(
            &mut (*p1_insert_input_iterators_linear_Input::operator_deref(&raw const (*__lhs))),
        ))
    },
    prefix_increment = |__lhs| -> LvalueRef<p1_insert_input_iterators_linear_Input> {
        (LvalueRef::bind(
            &mut (*p1_insert_input_iterators_linear_Input::operator_inc_2(&raw mut (*__lhs))),
        ))
    },
    postfix_increment = |__return, __lhs| -> p1_insert_input_iterators_linear_Input {
        __return.write(p1_insert_input_iterators_linear_Input::operator_post_inc_3(
            &raw mut (*__lhs),
            0,
        ));
    },
);
impl IteratorTraits for p1_insert_input_iterators_linear_Input {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = *mut i32;
    type IteratorCategory = InputIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, DefaultInitializable, Swappable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<p1_insert_input_iterators_linear_Element >>)]
#[constructor(constructor_3, RvalueRef<p1_insert_input_iterators_linear_Element >)]
pub struct p1_insert_input_iterators_linear_Element {
    pub value: i32,
    pub moves: i32,
}
impl p1_insert_input_iterators_linear_Element {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
        (&raw mut (*this).moves).write(0);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<p1_insert_input_iterators_linear_Element>>,
    ) {
        let other = (other.as_ptr() as *const p1_insert_input_iterators_linear_Element);
        (&raw mut (*this).value).write((*other).value);
        (&raw mut (*this).moves).write((*other).moves);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<p1_insert_input_iterators_linear_Element>,
    ) {
        let other = (other.as_ptr() as *mut p1_insert_input_iterators_linear_Element);
        (&raw mut (*this).value).write((*other).value);
        (&raw mut (*this).moves).write((((*other).moves) + (1)));
    }
}
impl CopyAssignable for p1_insert_input_iterators_linear_Element {
    unsafe fn copy_assign(
        this: *mut Self,
        other: LvalueRef<Const<p1_insert_input_iterators_linear_Element>>,
    ) -> *mut p1_insert_input_iterators_linear_Element {
        let other = (other.as_ptr() as *const p1_insert_input_iterators_linear_Element);
        (*this).value = (*other).value;
        (*this).moves = (*other).moves;
        return &mut (*this);
    }
}
impl MoveAssignable for p1_insert_input_iterators_linear_Element {
    unsafe fn move_assign(
        this: *mut Self,
        other: RvalueRef<p1_insert_input_iterators_linear_Element>,
    ) -> *mut p1_insert_input_iterators_linear_Element {
        let other = (other.as_ptr() as *mut p1_insert_input_iterators_linear_Element);
        (*this).value = (*other).value;
        (*this).moves = (((*other).moves) + (1));
        return &mut (*this);
    }
}
pub unsafe fn max_tail_moves_7(mut first: *mut i32, mut last: *mut i32) -> i32 {
    object!(
        v,
        (CxxVector<p1_insert_input_iterators_linear_Element>),
        |v| DefaultConstructible::default_constructor((v))
    );
    CxxVector::reserve((&mut v).bind_lvalue(), 32_usize);
    CxxVector::push_back_rvalue(
        (&mut v).bind_lvalue(),
        (temporary!(p1_insert_input_iterators_linear_Element::constructor_1(0))).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (&mut v).bind_lvalue(),
        (temporary!(p1_insert_input_iterators_linear_Element::constructor_1(1))).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (&mut v).bind_lvalue(),
        (temporary!(p1_insert_input_iterators_linear_Element::constructor_1(2))).bind_rvalue(),
    );
    (*CxxVector::element((&mut v).bind_lvalue(), 1_usize)).moves = 0;
    (*CxxVector::element((&mut v).bind_lvalue(), 2_usize)).moves = 0;
    {
        let mut __tmp_12: RandomAccessIterator<p1_insert_input_iterators_linear_Element> =
            ZeroInitialization::zero_init();
        CxxVector::insert_iterators(
            (&mut v).bind_lvalue(),
            {
                let mut __v: RandomAccessIterator<p1_insert_input_iterators_linear_Element> =
                    ZeroInitialization::zero_init();
                CopyConstructible::copy_constructor(
                    (&raw mut __v),
                    ({
                        Addition::addition(
                            (&raw mut __tmp_12),
                            (&mut { CxxVector::begin((&mut v).bind_lvalue()) }).bind_lvalue_const(),
                            (&1_isize).bind_lvalue_const(),
                        );
                        &mut __tmp_12
                    })
                    .bind_lvalue_const(),
                );
                __v
            },
            (p1_insert_input_iterators_linear_Input { p: first }),
            (p1_insert_input_iterators_linear_Input { p: last }),
            |__dst, __src| {
                let (__return, (__arg0,)) = (__dst, (__src,));
                p1_insert_input_iterators_linear_Element::constructor_1(__return, (*__arg0));
            },
        )
    };
    let mut n: usize =
        ((((last as usize - first as usize) / ::std::mem::size_of::<i32>()) as i64) as usize);
    assert!(((CxxVector::size((&mut v).bind_lvalue_const())) == ((n).wrapping_add(3_usize))));
    assert!(
        ((((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)).value) == (0))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 1_usize)).value) == (*first)))
            && (((*CxxVector::element((&mut v).bind_lvalue(), n)).value)
                == (*(last.offset(-((1) as isize)))))
    );
    assert!(
        (((*CxxVector::element((&mut v).bind_lvalue(), (n).wrapping_add(1_usize))).value) == (1))
            && (((*CxxVector::element((&mut v).bind_lvalue(), (n).wrapping_add(2_usize))).value)
                == (2))
    );
    return if (((*CxxVector::element((&mut v).bind_lvalue(), (n).wrapping_add(1_usize))).moves)
        > ((*CxxVector::element((&mut v).bind_lvalue(), (n).wrapping_add(2_usize))).moves))
    {
        (*CxxVector::element((&mut v).bind_lvalue(), (n).wrapping_add(1_usize))).moves
    } else {
        (*CxxVector::element((&mut v).bind_lvalue(), (n).wrapping_add(2_usize))).moves
    };
}
pub unsafe fn test_8() {
    let mut src: [i32; 16] = [0_i32; 16];
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                src[(i) as usize] = ((10) + (i));
            }
            i.prefix_inc();
        }
    }
    assert!(
        (({
            let _first: *mut i32 = src.as_mut_ptr();
            let _last: *mut i32 = src.as_mut_ptr().offset((4) as isize);
            max_tail_moves_7(_first, _last)
        }) == ({
            let _first: *mut i32 = src.as_mut_ptr();
            let _last: *mut i32 = src.as_mut_ptr().offset((16) as isize);
            max_tail_moves_7(_first, _last)
        }))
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
    test_6();
    test_8();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const destructions_4);
    std::cell::LazyCell::force(&*&raw const assignments_5);
}

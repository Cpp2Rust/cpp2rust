#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut log_0: std::cell::LazyCell<[i32; 4]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 4] });
pub static mut next_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, DefaultConstructible, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
pub struct p5_cv_semantics_not_applied_under_destruction_Recorder {
    pub value: i32,
}
impl p5_cv_semantics_not_applied_under_destruction_Recorder {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
    }
    pub unsafe fn record(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p5_cv_semantics_not_applied_under_destruction_Recorder);
        (*this).value += 10;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut log_0))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut next_1)).postfix_inc()) as usize] =
            (*this).value;
    }
}
impl Destructible for p5_cv_semantics_not_applied_under_destruction_Recorder {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p5_cv_semantics_not_applied_under_destruction_Recorder);
        p5_cv_semantics_not_applied_under_destruction_Recorder::record(LvalueRef::bind(this));
    }
}
pub unsafe fn test_2() {
    {
        object!(
            c,
            p5_cv_semantics_not_applied_under_destruction_Recorder::constructor_1(1)
        );
        object!(
            v,
            p5_cv_semantics_not_applied_under_destruction_Recorder::constructor_1(2)
        );
        object!(
            cv,
            p5_cv_semantics_not_applied_under_destruction_Recorder::constructor_1(3)
        );
        object!(
            plain,
            p5_cv_semantics_not_applied_under_destruction_Recorder::constructor_1(4)
        );
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut next_1)) == (0)));
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut next_1)) == (4)));
    assert!(
        ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut log_0))[(0) as usize]) == (14))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut log_0))[(1) as usize]) == (13)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut log_0))[(2) as usize]) == (12)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut log_0))[(3) as usize]) == (11)))
    );
}
pub static mut order_3: std::cell::LazyCell<[i32; 8]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 8] });
pub static mut next_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, DefaultConstructible, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
pub struct p13_array_elements_in_reverse_order_Tracked {
    pub id: i32,
}
impl p13_array_elements_in_reverse_order_Tracked {
    pub unsafe fn constructor_1(this: *mut Self, mut id: i32) {
        (&raw mut (*this).id).write(id);
    }
}
impl Destructible for p13_array_elements_in_reverse_order_Tracked {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p13_array_elements_in_reverse_order_Tracked);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut order_3))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut next_4)).postfix_inc()) as usize] =
            (*this).id;
    }
}
pub unsafe fn id_of_5(
    elems: *const [p13_array_elements_in_reverse_order_Tracked; 2],
    mut i: i32,
) -> i32 {
    return (*elems)[(i) as usize].id;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    Memberwise,
    CopyConstructible,
    MoveConstructible,
    Swappable,
)]
#[memberwise(move_assign, copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct p13_array_elements_in_reverse_order_Holder {
    pub elems: [p13_array_elements_in_reverse_order_Tracked; 2],
}
impl p13_array_elements_in_reverse_order_Holder {
    pub unsafe fn constructor_1(this: *mut Self) {
        {
            p13_array_elements_in_reverse_order_Tracked::constructor_1(
                &raw mut (*&raw mut (*this).elems)[0],
                1,
            );
            p13_array_elements_in_reverse_order_Tracked::constructor_1(
                &raw mut (*&raw mut (*this).elems)[1],
                2,
            );
        };
    }
}
pub unsafe fn reset_6() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut next_4)) = 0;
}
pub unsafe fn local_array_7() {
    reset_6();
    {
        let mut elems: [p13_array_elements_in_reverse_order_Tracked; 3] =
            ZeroInitialization::zero_init();
        {
            p13_array_elements_in_reverse_order_Tracked::constructor_1(
                &raw mut (*&raw mut elems)[0],
                1,
            );
            p13_array_elements_in_reverse_order_Tracked::constructor_1(
                &raw mut (*&raw mut elems)[1],
                2,
            );
            p13_array_elements_in_reverse_order_Tracked::constructor_1(
                &raw mut (*&raw mut elems)[2],
                3,
            );
        };
        let _dtor_elems = std::mem::DropGuard::new(&raw mut elems, |__p| unsafe {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        });
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut next_4)) == (0)));
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut next_4)) == (3)));
    assert!(
        (((((*std::cell::LazyCell::force_mut(&mut *&raw mut order_3))[(0) as usize]) == (3))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_3))[(1) as usize]) == (2)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_3))[(2) as usize]) == (1)))
    );
}
pub unsafe fn nested_local_array_8() {
    reset_6();
    {
        let mut elems: [[p13_array_elements_in_reverse_order_Tracked; 2]; 2] =
            ZeroInitialization::zero_init();
        {
            {
                p13_array_elements_in_reverse_order_Tracked::constructor_1(
                    &raw mut (*&raw mut (*&raw mut elems)[0])[0],
                    1,
                );
                p13_array_elements_in_reverse_order_Tracked::constructor_1(
                    &raw mut (*&raw mut (*&raw mut elems)[0])[1],
                    2,
                );
            };
            {
                p13_array_elements_in_reverse_order_Tracked::constructor_1(
                    &raw mut (*&raw mut (*&raw mut elems)[1])[0],
                    3,
                );
                p13_array_elements_in_reverse_order_Tracked::constructor_1(
                    &raw mut (*&raw mut (*&raw mut elems)[1])[1],
                    4,
                );
            };
        };
        let _dtor_elems = std::mem::DropGuard::new(&raw mut elems, |__p| unsafe {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        });
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut next_4)) == (0)));
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut next_4)) == (4)));
    assert!(
        ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut order_3))[(0) as usize]) == (4))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_3))[(1) as usize])
                == (3)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_3))[(2) as usize]) == (2)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_3))[(3) as usize]) == (1)))
    );
}
pub unsafe fn member_array_9() {
    reset_6();
    {
        object!(
            holder,
            p13_array_elements_in_reverse_order_Holder::constructor_1()
        );
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut next_4)) == (0)));
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut next_4)) == (2)));
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut order_3))[(0) as usize]) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_3))[(1) as usize]) == (1)))
    );
}
pub unsafe fn array_temporary_10() {
    reset_6();
    {
        temporary!(__tmp_0: [ p13_array_elements_in_reverse_order_Tracked ; 2] = ZeroInitialization::zero_init());
        assert!(
            ((({
                temporary!(__tmp_0, {
                    p13_array_elements_in_reverse_order_Tracked::constructor_1(
                        &raw mut (*&raw mut __tmp_0)[0],
                        1,
                    );
                    p13_array_elements_in_reverse_order_Tracked::constructor_1(
                        &raw mut (*&raw mut __tmp_0)[1],
                        2,
                    );
                });
                id_of_5(&mut __tmp_0, 1)
            }) == (2))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut next_4)) == (0)))
        )
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut next_4)) == (2)));
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut order_3))[(0) as usize]) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_3))[(1) as usize]) == (1)))
    );
}
pub unsafe fn test_11() {
    local_array_7();
    nested_local_array_8();
    member_array_9();
    array_temporary_10();
}
pub static mut order_12: std::cell::LazyCell<[i32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 3] });
pub static mut next_13: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, CopyConstructible, Movable,
)]
#[memberwise(copy_assign)]
pub struct p14_1_static_array_Checker {}
impl Destructible for p14_1_static_array_Checker {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p14_1_static_array_Checker);
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut next_13)) == (3)));
        assert!(
            (((((*std::cell::LazyCell::force_mut(&mut *&raw mut order_12))[(0) as usize]) == (3))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_12))[(1) as usize])
                    == (2)))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_12))[(2) as usize])
                    == (1)))
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, DefaultConstructible, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
pub struct p14_1_static_array_Tracked {
    pub id: i32,
}
impl p14_1_static_array_Tracked {
    pub unsafe fn constructor_1(this: *mut Self, mut id: i32) {
        (&raw mut (*this).id).write(id);
    }
}
impl Destructible for p14_1_static_array_Tracked {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p14_1_static_array_Tracked);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut order_12))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut next_13)).postfix_inc()) as usize] =
            (*this).id;
    }
}
pub static mut checker_14: std::cell::LazyCell<p14_1_static_array_Checker> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: p14_1_static_array_Checker = <p14_1_static_array_Checker>::default();
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut checker_14),
                ))
            });
            __static
        }
    });
pub static mut elems_15: std::cell::LazyCell<[p14_1_static_array_Tracked; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: [p14_1_static_array_Tracked; 3] = {
                let mut __v: [p14_1_static_array_Tracked; 3] = ZeroInitialization::zero_init();
                {
                    p14_1_static_array_Tracked::constructor_1(&raw mut (*&raw mut __v)[0], 1);
                    p14_1_static_array_Tracked::constructor_1(&raw mut (*&raw mut __v)[1], 2);
                    p14_1_static_array_Tracked::constructor_1(&raw mut (*&raw mut __v)[2], 3);
                };
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut elems_15),
                ))
            });
            __static
        }
    });
pub unsafe fn test_16() {
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut elems_15))[(2) as usize].id) == (3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut next_13)) == (0)))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_2();
    test_11();
    test_16();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const log_0);
    std::cell::LazyCell::force(&*&raw const next_1);
    std::cell::LazyCell::force(&*&raw const order_3);
    std::cell::LazyCell::force(&*&raw const next_4);
    std::cell::LazyCell::force(&*&raw const order_12);
    std::cell::LazyCell::force(&*&raw const next_13);
    std::cell::LazyCell::force(&*&raw const checker_14);
    std::cell::LazyCell::force(&*&raw const elems_15);
}

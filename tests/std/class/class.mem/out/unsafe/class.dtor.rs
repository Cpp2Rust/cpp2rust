#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut order_0: std::cell::LazyCell<[i32; 8]> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: [i32; 8] = [0_i32; 8];
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut order_0))
        });
        __static
    }
});
pub static mut next_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut next_1))
        });
        __static
    }
});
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
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut order_0))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut next_1)).postfix_inc()) as usize] =
            (*this).id;
    }
}
pub unsafe fn id_of_2(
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
pub unsafe fn reset_3() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut next_1)) = 0;
}
pub unsafe fn local_array_4() {
    reset_3();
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
        let _dtor_elems =
            std::mem::DropGuard::new(&raw mut elems, |__p| unsafe { Destructible::destroy(__p) });
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut next_1)) == (0)));
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut next_1)) == (3)));
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut order_0))[(0) as usize]) == (3))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_0))[(1) as usize]) == (2)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_0))[(2) as usize]) == (1))
    );
}
pub unsafe fn nested_local_array_5() {
    reset_3();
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
        let _dtor_elems =
            std::mem::DropGuard::new(&raw mut elems, |__p| unsafe { Destructible::destroy(__p) });
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut next_1)) == (0)));
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut next_1)) == (4)));
    assert!(
        (((((*std::cell::LazyCell::force_mut(&mut *&raw mut order_0))[(0) as usize]) == (4))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_0))[(1) as usize]) == (3)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_0))[(2) as usize]) == (2)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_0))[(3) as usize]) == (1))
    );
}
pub unsafe fn member_array_6() {
    reset_3();
    {
        object!(
            holder,
            p13_array_elements_in_reverse_order_Holder::constructor_1()
        );
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut next_1)) == (0)));
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut next_1)) == (2)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_0))[(0) as usize]) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_0))[(1) as usize]) == (1))
    );
}
pub unsafe fn array_temporary_7() {
    reset_3();
    {
        temporary!(__tmp_0: [ p13_array_elements_in_reverse_order_Tracked ; 2]  = ZeroInitialization::zero_init());
        assert!(
            (({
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
                id_of_2(&mut __tmp_0, 1)
            }) == (2))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut next_1)) == (0))
        )
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut next_1)) == (2)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_0))[(0) as usize]) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_0))[(1) as usize]) == (1))
    );
}
pub unsafe fn test_8() {
    local_array_4();
    nested_local_array_5();
    member_array_6();
    array_temporary_7();
}
pub static mut order_9: std::cell::LazyCell<[i32; 3]> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: [i32; 3] = [0_i32; 3];
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut order_9))
        });
        __static
    }
});
pub static mut next_10: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut next_10))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, CopyConstructible, Movable,
)]
#[memberwise(copy_assign)]
pub struct p14_1_static_array_Checker {}
impl Destructible for p14_1_static_array_Checker {
    unsafe fn destroy(this: *mut Self) {
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut next_10)) == (3)));
        assert!(
            ((((*std::cell::LazyCell::force_mut(&mut *&raw mut order_9))[(0) as usize]) == (3))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_9))[(1) as usize])
                    == (2)))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut order_9))[(2) as usize])
                    == (1))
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
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut order_9))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut next_10)).postfix_inc()) as usize] =
            (*this).id;
    }
}
pub static mut checker_11: std::cell::LazyCell<p14_1_static_array_Checker> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: p14_1_static_array_Checker = <p14_1_static_array_Checker>::default();
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut checker_11))
            });
            __static
        }
    });
pub static mut elems_12: std::cell::LazyCell<[p14_1_static_array_Tracked; 3]> =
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
                Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut elems_12))
            });
            __static
        }
    });
pub unsafe fn test_13() {
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut elems_12))[(2) as usize].id) == (3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut next_10)) == (0))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_8();
    test_13();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const order_0);
    std::cell::LazyCell::force(&*&raw const next_1);
    std::cell::LazyCell::force(&*&raw const order_9);
    std::cell::LazyCell::force(&*&raw const next_10);
    std::cell::LazyCell::force(&*&raw const checker_11);
    std::cell::LazyCell::force(&*&raw const elems_12);
}
